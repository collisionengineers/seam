//! Outward actions.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An outward action an agent may take. Each is opt-in, exactly as in today's skills: not listed
/// means no, in every mode.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Outward {
    /// `git push`.
    Push,
    /// Merge a pull request or a branch.
    Merge,
    /// Open a pull request.
    PullRequest,
    /// Publish a release or a package.
    Publish,
    /// Install software.
    Install,
    /// Start a hosted job.
    Cloud,
    /// Act on another node of the mesh.
    OtherNode,
}

impl Outward {
    /// Every outward action.
    pub const ALL: [Outward; 7] = [
        Outward::Push,
        Outward::Merge,
        Outward::PullRequest,
        Outward::Publish,
        Outward::Install,
        Outward::Cloud,
        Outward::OtherNode,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_on_the_wire() {
        let names: Vec<String> = Outward::ALL
            .iter()
            .map(|outward| serde_json::to_string(outward).unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "\"push\"",
                "\"merge\"",
                "\"pull_request\"",
                "\"publish\"",
                "\"install\"",
                "\"cloud\"",
                "\"other_node\"",
            ]
        );
        for outward in Outward::ALL {
            let json = serde_json::to_string(&outward).unwrap();
            assert_eq!(serde_json::from_str::<Outward>(&json).unwrap(), outward);
        }
        assert!(serde_json::from_str::<Outward>("\"PullRequest\"").is_err());
        assert!(serde_json::from_str::<Outward>("\"force_push\"").is_err());
    }
}
