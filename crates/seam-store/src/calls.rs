use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, binary_heap::PeekMut},
    time::Duration,
};

use seam_proto::hello::DEFAULT_KEY_RETENTION_SECONDS;

use crate::{CallKey, CommitResult, Error, KeyedCall};

/// The default time an ordinary RPC key is retained from its first commit.
///
/// After this interval the key is forgotten and a submission with it is a new call.
pub const KEY_RETENTION: Duration = Duration::from_secs(DEFAULT_KEY_RETENTION_SECONDS);

pub(crate) struct RetainedCall {
    fingerprint: String,
    reply: CommitResult,
    expires: u128,
}

impl RetainedCall {
    pub(crate) fn retry(&self, fingerprint: &str) -> Result<CommitResult, Error> {
        if self.fingerprint == fingerprint {
            Ok(self.reply.clone())
        } else {
            Err(Error::KeyReused)
        }
    }
}

pub(crate) struct CallTable {
    retention_ms: u128,
    entries: HashMap<CallKey, RetainedCall>,
    deadlines: BinaryHeap<Reverse<(u128, CallKey)>>,
}

impl CallTable {
    pub(crate) fn new(retention_seconds: u64) -> Self {
        Self {
            retention_ms: Duration::from_secs(retention_seconds).as_millis(),
            entries: HashMap::new(),
            deadlines: BinaryHeap::new(),
        }
    }

    fn deadline(&self, time: u64) -> u128 {
        u128::from(time) + self.retention_ms
    }

    pub(crate) fn retained(
        &self,
        call: &KeyedCall,
        reply: CommitResult,
        time: u64,
    ) -> RetainedCall {
        RetainedCall {
            fingerprint: call.fingerprint.clone(),
            reply,
            expires: self.deadline(time),
        }
    }

    pub(crate) fn get(&self, key: &CallKey) -> Option<&RetainedCall> {
        self.entries.get(key)
    }

    pub(crate) fn insert(&mut self, key: CallKey, call: RetainedCall) {
        self.deadlines.push(Reverse((call.expires, key.clone())));
        self.entries.insert(key, call);
    }

    pub(crate) fn replay(&mut self, call: KeyedCall, seq: u64, time: u64, now: u64) {
        let expires = self.deadline(time);
        // Commits have nondecreasing times. If this call has expired, the
        // expiry pass before replay has already evicted earlier calls with this key.
        if expires > u128::from(now) {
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
        }
    }

    pub(crate) fn expire(&mut self, now: u64) {
        while let Some(next) = self.deadlines.peek_mut() {
            let Reverse((deadline, _)) = &*next;
            if *deadline > u128::from(now) {
                break;
            }
            let Reverse((expires, key)) = PeekMut::pop(next);
            // A longer retention window on reopen can preserve more than one
            // deadline for a key reused after expiry under the previous window.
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
