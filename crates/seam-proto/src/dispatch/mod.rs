//! A symmetric client and server for one connection. No executor or socket.
//!
//! Supply the limits and features agreed at hello. Feed [mux events](crate::mux::Event)
//! from [receive](Connection::receive) to the application, passing whole control
//! messages to [dispatch](Connection::dispatch). Stop feeding calls when
//! [reply slots](Connection::has_room) run out. Drive [write](Connection::write)
//! independently of handlers and arm a timer at [deadline](Connection::deadline).
//!
//! A [Method] defines a route. The host's enum `T` collects the different
//! methods' typed parameters and results with `From`. Run handlers after
//! dispatch, answer with [reply](Connection::reply) or [fail](Connection::fail),
//! and pass the [Call] along to any [publication](Connection::publish) it causes.

mod write;

use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

use crate::hello::{Capability, Limits, Permission};
use crate::message::{Failure, Notification, Request, Success};
use crate::mux::{Side, over};
use crate::{Error, LimitKind, RawJson, UnsupportedData};

pub use write::DEFAULT_TIMEOUT;
use write::{Control, Writer};

/// Bound on each of outstanding requests, reserved replies (including
/// accepted calls), and ordinary queued control messages per connection.
pub const QUEUE: usize = 64;

/// One method definition. A notification uses `()` for its result.
pub trait Method {
    /// Canonical wire name.
    const NAME: &'static str;
    /// Required permission, checked for this principal and these parameters.
    const PERMISSION: Permission;
    /// Arguments, decoded only after checking `requires`.
    type Params: Serialize + DeserializeOwned;
    /// Successful response.
    type Result: Serialize + DeserializeOwned + 'static;
}

type Decode<T> = fn(&RawValue) -> Result<T, Error>;

fn decode<P: DeserializeOwned, T: From<P>>(raw: &RawValue) -> Result<T, Error> {
    serde_json::from_str::<P>(raw.get())
        .map(T::from)
        .map_err(|_| Error::invalid_params("invalid message body"))
}

struct Route<T> {
    permission: Permission,
    decode: Decode<T>,
    result: Option<TypeId>,
}

/// The set of requests and notifications accepted from a peer.
pub struct Routes<T>(BTreeMap<&'static str, Route<T>>);

impl<T> Default for Routes<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<T> Routes<T> {
    /// Register a request. A notification cannot invoke it.
    ///
    /// # Errors
    ///
    /// A repeated name or an unknown permission.
    pub fn request<M: Method>(&mut self) -> Result<(), Error>
    where
        T: From<M::Params>,
    {
        self.register::<M>(Some(TypeId::of::<M::Result>()))
    }

    /// Register a one-way notification.
    ///
    /// # Errors
    ///
    /// A repeated name or an unknown permission.
    pub fn notification<M: Method<Result = ()>>(&mut self) -> Result<(), Error>
    where
        T: From<M::Params>,
    {
        self.register::<M>(None)
    }

    fn register<M: Method>(&mut self, result: Option<TypeId>) -> Result<(), Error>
    where
        T: From<M::Params>,
    {
        if self.0.contains_key(M::NAME) || matches!(M::PERMISSION, Permission::Unknown(_)) {
            return Err(Error::invalid_params(
                "duplicate route or unknown permission",
            ));
        }
        self.0.insert(
            M::NAME,
            Route {
                permission: M::PERMISSION,
                decode: decode::<M::Params, T>,
                result,
            },
        );
        Ok(())
    }
}

/// A local handle for one incoming request. A reused ID, or the same ID
/// coming from another connection, cannot unlock this call's events.
#[derive(Debug, Clone)]
pub struct Call {
    id: u64,
    method: &'static str,
    result: TypeId,
    identity: Arc<()>,
}

impl Call {
    /// The peer's request ID.
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Canonical name from the dispatch table.
    #[must_use]
    pub fn method(&self) -> &'static str {
        self.method
    }

    fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.identity, &other.identity)
    }
}

/// A message for the application. An automatically answered request or a
/// late response to a cancelled call produces no delivery.
#[derive(Debug)]
pub enum Delivery<T> {
    /// Authorised request awaiting an answer.
    Request {
        /// Keep this to answer the call and order its events.
        call: Call,
        /// Typed arguments.
        params: T,
        /// Parameters as sent, including fields an older type may ignore.
        original: RawJson,
    },
    /// Answer to our own request.
    Response {
        /// Local request ID.
        id: u64,
        /// Typed result or protocol error.
        result: Result<T, Error>,
    },
    /// One-way message.
    Notification(T),
}

/// Distinguish omission from a present null, including in `requires`.
fn present<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(d).map(Some)
}

// Each field is read exactly once. No untagged buffering, flatten or Value.
#[derive(Deserialize)]
struct Envelope<'a> {
    #[serde(default, deserialize_with = "present")]
    id: Option<u64>,
    #[serde(default, deserialize_with = "present")]
    method: Option<String>,
    #[serde(default, borrow, deserialize_with = "present")]
    requires: Option<&'a RawValue>,
    #[serde(default, borrow, deserialize_with = "present")]
    params: Option<&'a RawValue>,
    #[serde(default, borrow, deserialize_with = "present")]
    result: Option<&'a RawValue>,
    #[serde(default, borrow, deserialize_with = "present")]
    error: Option<&'a RawValue>,
}

/// One connection, used identically at both ends.
pub struct Connection<T> {
    writer: Writer,
    limits: Limits,
    capabilities: BTreeSet<Capability>,
    incoming: BTreeMap<u64, Call>,
    pending: BTreeMap<u64, Decode<T>>,
    last: u64,
    subscriptions: BTreeMap<u64, Arc<str>>,
    last_subscription: u64,
}

impl<T> Connection<T> {
    /// Start with the limits from hello and a monotonic clock. Only features
    /// advertised by both parties count.
    ///
    /// # Errors
    ///
    /// If the limits cannot carry frames.
    pub fn new(
        side: Side,
        limits: Limits,
        local: &[Capability],
        peer: &[Capability],
        clock: impl Fn() -> Duration + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        let known: BTreeSet<_> = local.iter().collect();
        Ok(Self {
            writer: Writer::new(side, &limits, clock)?,
            limits,
            capabilities: peer.iter().filter(|c| known.contains(c)).cloned().collect(),
            incoming: BTreeMap::new(),
            pending: BTreeMap::new(),
            last: 0,
            subscriptions: BTreeMap::new(),
            last_subscription: 0,
        })
    }

    /// Whether another peer request can reserve its answer.
    #[must_use]
    pub fn has_room(&self) -> bool {
        self.incoming.len() + self.writer.reply_count() < QUEUE
    }

    /// Queue a request and remember how to decode its reply.
    ///
    /// # Errors
    ///
    /// A closed connection, exhausted IDs, full queue or encoding/limit error.
    pub fn request<M: Method>(
        &mut self,
        params: &M::Params,
        requires: &[Capability],
    ) -> Result<u64, Error>
    where
        T: From<M::Result>,
    {
        self.check()?;
        if self.pending.len() >= QUEUE {
            return Err(Error::internal("too many outstanding requests"));
        }
        let id = self
            .last
            .checked_add(1)
            .ok_or_else(|| Error::internal("request IDs exhausted"))?;
        let bytes = self.encode(&Request {
            id,
            method: M::NAME.into(),
            params,
            requires: requires.to_vec(),
        })?;
        self.writer.queue(Control {
            request: Some(id),
            object: None,
            after: None,
            bytes,
        })?;
        self.last = id;
        self.pending.insert(id, decode::<M::Result, T>);
        Ok(id)
    }

    /// Stop waiting. Withdraw a request if no byte has gone out. Otherwise
    /// finish its framing and ignore the late response. No ID is reused and
    /// cancellation makes no claim about whether a mutation committed.
    pub fn cancel(&mut self, id: u64) -> bool {
        if self.check().is_ok() && self.pending.remove(&id).is_some() {
            self.writer.cancel(id);
            true
        } else {
            false
        }
    }

    /// Queue an independent notification. Use [publish](Self::publish) for
    /// committed events so that request and object order are respected.
    ///
    /// # Errors
    ///
    /// A closed connection, full queue or encoding/limit error.
    pub fn notify<M: Method<Result = ()>>(&mut self, params: &M::Params) -> Result<(), Error> {
        self.enqueue::<M>(params, None, None)
    }

    /// Reserve one subscription slot for an object. Multiple subscriptions
    /// to the same object share ordering.
    ///
    /// # Errors
    ///
    /// Closed connection, subscription limit or exhausted IDs.
    pub fn subscribe(&mut self, object: &str) -> Result<u64, Error> {
        self.check()?;
        if self.subscriptions.len() as u64 >= self.limits.max_subscriptions {
            return Err(over(
                LimitKind::Subscriptions,
                self.limits.max_subscriptions,
            ));
        }
        self.last_subscription = self
            .last_subscription
            .checked_add(1)
            .ok_or_else(|| Error::internal("subscription IDs exhausted"))?;
        self.subscriptions
            .insert(self.last_subscription, object.into());
        Ok(self.last_subscription)
    }

    /// Free a subscription slot. Already admitted events keep their place.
    pub fn unsubscribe(&mut self, subscription: u64) -> bool {
        self.subscriptions.remove(&subscription).is_some()
    }

    /// Offer events from the publisher in commit order. Pass the originating
    /// call, even when broadcasting it to other connections. Only its own
    /// connection holds the event until the answer is queued.
    ///
    /// # Errors
    ///
    /// A closed connection, unknown subscription, full queue or encoding/limit
    /// error. On backpressure the publisher must retry in order or resync.
    pub fn publish<M: Method<Result = ()>>(
        &mut self,
        subscription: u64,
        cause: Option<&Call>,
        params: &M::Params,
    ) -> Result<(), Error> {
        let object = self
            .subscriptions
            .get(&subscription)
            .ok_or_else(|| Error::not_found("unknown subscription"))?
            .clone();
        let after = cause.filter(|call| self.owns(call)).cloned();
        self.enqueue::<M>(params, Some(object), after)
    }

    fn enqueue<M: Method>(
        &mut self,
        params: &M::Params,
        object: Option<Arc<str>>,
        after: Option<Call>,
    ) -> Result<(), Error> {
        self.check()?;
        let bytes = self.encode(&Notification {
            method: M::NAME.into(),
            params,
        })?;
        self.writer.queue(Control {
            request: None,
            object,
            after,
            bytes,
        })
    }

    fn owns(&self, call: &Call) -> bool {
        self.incoming
            .get(&call.id)
            .is_some_and(|active| active.same(call))
    }

    /// Queue a successful response. An encoding failure leaves its reservation
    /// intact so the handler can [fail](Self::fail) the request.
    ///
    /// # Errors
    ///
    /// Closed connection, stale or foreign call, wrong result type or encoding/limit error.
    pub fn reply<R: Serialize + 'static>(&mut self, call: &Call, result: &R) -> Result<(), Error> {
        self.check()?;
        if call.result != TypeId::of::<R>() {
            return Err(Error::invalid_params("wrong result type"));
        }
        let bytes = self.encode(&Success {
            id: call.id,
            result,
        })?;
        self.finish(call, bytes)
    }

    /// Queue an error response.
    ///
    /// # Errors
    ///
    /// Closed connection, stale or foreign call or encoding/limit error.
    pub fn fail(&mut self, call: &Call, error: Error) -> Result<(), Error> {
        self.check()?;
        let bytes = self.encode(&Failure { id: call.id, error })?;
        self.finish(call, bytes)
    }

    fn finish(&mut self, call: &Call, bytes: Vec<u8>) -> Result<(), Error> {
        if !self.owns(call) {
            return Err(Error::invalid_params("not an active request"));
        }
        self.incoming.remove(&call.id);
        self.writer.answer(call.id, bytes, Some(call));
        Ok(())
    }

    /// Route one complete control message. `allow` checks the authenticated
    /// principal's permission on the target object using the original params.
    /// A rejected request gets an error response. A notification gets no reply.
    ///
    /// # Errors
    ///
    /// Closed connection, malformed envelope, rejected notification, duplicate
    /// live ID, no reply slot (retry after writing), or unencodable error.
    /// Message errors leave framing intact.
    pub fn dispatch(
        &mut self,
        bytes: &[u8],
        routes: &Routes<T>,
        allow: impl FnOnce(&Permission, &str, &RawValue) -> bool,
    ) -> Result<Option<Delivery<T>>, Error> {
        self.check()?;
        if bytes.len() as u64 > self.limits.max_message_bytes {
            return Err(over(LimitKind::MessageBytes, self.limits.max_message_bytes));
        }
        if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
            return Err(Error::invalid_params("expected a message object"));
        }
        let env: Envelope<'_> = serde_json::from_slice(bytes)
            .map_err(|_| Error::invalid_params("invalid message envelope"))?;
        let depth = self.depth(bytes);
        if let Some(name) = env.method {
            if env.result.is_some() || env.error.is_some() {
                return Err(Error::invalid_params("ambiguous message"));
            }
            if let Some(id) = env.id {
                if self.incoming.contains_key(&id) || self.writer.answering(id) {
                    return Err(Error::invalid_params("duplicate request ID"));
                }
                if !self.has_room() {
                    return Err(Error::internal("no reply slot"));
                }
            }
            let routed = depth.and_then(|()| {
                self.requires(env.requires)?;
                let (method, route) = routes
                    .0
                    .get_key_value(name.as_str())
                    .filter(|(_, route)| route.result.is_some() == env.id.is_some())
                    .ok_or_else(|| Error::method_not_found("unknown method"))?;
                let raw = env
                    .params
                    .ok_or_else(|| Error::invalid_params("missing params"))?;
                if !allow(&route.permission, method, raw) {
                    return Err(Error::permission_denied("permission denied"));
                }
                let params = (route.decode)(raw)?;
                if let (Some(id), Some(result)) = (env.id, route.result) {
                    let call = Call {
                        id,
                        method,
                        result,
                        identity: Arc::new(()),
                    };
                    self.incoming.insert(id, call.clone());
                    Ok(Delivery::Request {
                        call,
                        params,
                        original: RawJson::from_raw(raw.to_owned()),
                    })
                } else {
                    Ok(Delivery::Notification(params))
                }
            });
            return match (env.id, routed) {
                (Some(id), Err(error)) => {
                    let bytes = self.encode(&Failure { id, error })?;
                    self.writer.answer(id, bytes, None);
                    Ok(None)
                }
                (_, other) => other.map(Some),
            };
        }
        let Some(id) = env.id else {
            return Err(Error::invalid_params("missing response ID"));
        };
        if env.params.is_some()
            || env.requires.is_some()
            || env.result.is_some() == env.error.is_some()
        {
            return Err(Error::invalid_params("invalid response"));
        }
        if self.writer.unsent(id) {
            return Err(Error::invalid_params("response before request was sent"));
        }
        let Some(decode) = self.pending.remove(&id) else {
            return Ok(None);
        };
        let result = depth.and_then(|()| match (env.result, env.error) {
            (Some(raw), _) => decode(raw),
            (_, Some(raw)) => Err(serde_json::from_str(raw.get())
                .map_err(|_| Error::invalid_params("invalid error body"))?),
            _ => Err(Error::invalid_params("missing response body")),
        });
        Ok(Some(Delivery::Response { id, result }))
    }

    fn requires(&self, raw: Option<&RawValue>) -> Result<(), Error> {
        let Some(raw) = raw else { return Ok(()) };
        let mut requires: Vec<Capability> = serde_json::from_str(raw.get())
            .map_err(|_| Error::invalid_params("invalid requires"))?;
        requires.retain(|c| !self.capabilities.contains(c));
        if requires.is_empty() {
            return Ok(());
        }
        Err(Error::with_data(
            "unsupported features",
            &UnsupportedData { requires },
        )?)
    }

    fn encode(&self, message: &impl Serialize) -> Result<Vec<u8>, Error> {
        let bytes =
            serde_json::to_vec(message).map_err(|_| Error::internal("cannot encode message"))?;
        if bytes.len() as u64 > self.limits.max_message_bytes {
            return Err(over(LimitKind::MessageBytes, self.limits.max_message_bytes));
        }
        self.depth(&bytes)?;
        Ok(bytes)
    }

    // Count containers iteratively, including ignored fields and raw bodies.
    // The envelope itself counts as one. Serde checks JSON syntax.
    fn depth(&self, bytes: &[u8]) -> Result<(), Error> {
        let mut depth = 0u64;
        let mut quoted = false;
        let mut iter = bytes.iter();
        while let Some(&b) = iter.next() {
            match b {
                b'"' => quoted = !quoted,
                b'\\' if quoted => {
                    iter.next();
                }
                b'[' | b'{' if !quoted => {
                    depth += 1;
                    if depth > self.limits.max_json_depth {
                        return Err(over(LimitKind::JsonDepth, self.limits.max_json_depth));
                    }
                }
                b']' | b'}' if !quoted => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        Ok(())
    }
}
