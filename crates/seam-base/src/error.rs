/// What can go wrong in this crate.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The text is not an ID of the expected kind.
    #[error("not a {kind} id: {text:?}")]
    Id {
        /// The prefix of the kind that was expected, such as `pane`.
        kind: &'static str,
        /// The rejected text.
        text: String,
    },
    /// The text cannot be a name inside an address.
    #[error(
        "not a name: {text:?} (a name is not empty and has no white space, \
         control or format character or any of @ / : . #)"
    )]
    Name {
        /// The rejected text.
        text: String,
    },
    /// The text is not an address.
    #[error("not an address: {text:?} (expected session:window.pane, team/agent or #task)")]
    Address {
        /// The rejected text.
        text: String,
    },
}
