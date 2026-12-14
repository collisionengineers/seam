//! The journal submission contract must work with a Send handle without Sync.

use seam_proto::Error;
use seam_proto::mutation::{Commit, Committed, Mutation};
use std::cell::Cell;

struct Handle(Cell<u64>);

impl Commit for Handle {
    type Change = ();

    // Same ownership boundary as Proposer::submit. No borrow of the sender
    // escapes into the future.
    fn commit(
        &self,
        mutation: Mutation<()>,
    ) -> impl Future<Output = Result<Committed, Error>> + Send + use<> {
        let sequence = self.0.get();
        async move {
            Ok(Committed {
                sequence,
                result: mutation.result,
            })
        }
    }
}

#[test]
fn a_generic_caller_can_await_a_send_only_proposer() {
    async fn submit<C: Commit + Send>(
        store: C,
        mutation: Mutation<C::Change>,
    ) -> Result<Committed, Error> {
        store.commit(mutation).await
    }
    fn check<C: Commit + Send>(store: C, mutation: Mutation<C::Change>)
    where
        C::Change: Send,
    {
        fn is_send(_: impl Send) {}
        is_send(submit(store, mutation));
    }
    check(
        Handle(Cell::new(1)),
        Mutation {
            call: None,
            expects: [("one".into(), 0)].into(),
            changes: vec![()],
            result: seam_proto::RawJson::encode(&()).unwrap(),
        },
    );
}
