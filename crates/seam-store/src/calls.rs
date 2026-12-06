use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, binary_heap::PeekMut},
    time::Duration,
};

use seam_proto::hello::DEFAULT_KEY_RETENTION_SECONDS;

use crate::{CallKey, CommitResult, Error, KeyedCall};

const RETENTION_MS: u64 = DEFAULT_KEY_RETENTION_SECONDS * 1000;

/// The time an ordinary RPC key is retained from its first commit.
///
/// After this interval the key is forgotten and a submission with it is a new call.
pub const KEY_RETENTION: Duration = Duration::from_millis(RETENTION_MS);

pub(crate) struct RetainedCall {
    fingerprint: String,
    reply: CommitResult,
    expires: u64,
}

impl RetainedCall {
    pub(crate) fn new(call: &KeyedCall, reply: CommitResult, time: u64) -> Self {
        Self {
            fingerprint: call.fingerprint.clone(),
            reply,
            expires: time.saturating_add(RETENTION_MS),
        }
    }

    pub(crate) fn retry(&self, fingerprint: &str) -> Result<CommitResult, Error> {
        if self.fingerprint == fingerprint {
            Ok(self.reply.clone())
        } else {
            Err(Error::KeyReused)
        }
    }
}

#[derive(Default)]
pub(crate) struct CallTable {
    entries: HashMap<CallKey, RetainedCall>,
    deadlines: BinaryHeap<Reverse<(u64, CallKey)>>,
}

impl CallTable {
    pub(crate) fn get(&self, key: &CallKey) -> Option<&RetainedCall> {
        self.entries.get(key)
    }

    pub(crate) fn insert(&mut self, key: CallKey, call: RetainedCall) {
        self.deadlines.push(Reverse((call.expires, key.clone())));
        self.entries.insert(key, call);
    }

    pub(crate) fn replay(&mut self, call: KeyedCall, seq: u64, time: u64, now: u64) {
        let expires = time.saturating_add(RETENTION_MS);
        if expires > now {
            self.insert(
                call.scope,
                RetainedCall {
                    fingerprint: call.fingerprint,
                    reply: CommitResult {
                        seq,
                        result: Some(call.result),
                    },
                    expires,
                },
            );
        } else {
            // The most recent journal record for a scope is authoritative.
            self.entries.remove(&call.scope);
        }
    }

    pub(crate) fn expire(&mut self, now: u64) {
        while let Some(next) = self.deadlines.peek_mut() {
            let Reverse((deadline, _)) = &*next;
            if *deadline > now {
                break;
            }
            let Reverse((expires, key)) = PeekMut::pop(next);
            if self
                .entries
                .get(&key)
                .is_some_and(|call| call.expires == expires)
            {
                self.entries.remove(&key);
            }
        }
    }
}
