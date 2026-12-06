//! What an agent may spend.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::capabilities::spawn::Limit;

/// The ceilings on what an agent and its subtree may use ("Budgets" in `plans/areas/17-safety.md`).
///
/// Every limit is cut to the smaller of the two. Nothing is assumed: each is stated, a number or
/// `"unlimited"`, and a missing one is a decode error. Keeping the ledger and refusing a request
/// that does not fit is package 17/F9; this is only the ceiling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    /// Tokens, counted.
    pub tokens: Limit,
    /// Money, in millionths of the account's currency unit, so that prices per million convert
    /// exactly.
    pub cost: Limit,
    /// Wall-clock time, in seconds.
    pub wall_time: Limit,
    /// Processes at once.
    pub processes: Limit,
    /// Memory, in bytes.
    pub memory: Limit,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_limit_is_stated() {
        let full = "{\"tokens\":5,\"cost\":0,\"wall_time\":\"unlimited\",\"processes\":1,\"memory\":18446744073709551615}";
        assert_eq!(
            serde_json::from_str::<Budget>(full).unwrap(),
            Budget {
                tokens: Limit::Finite(5),
                cost: Limit::Finite(0),
                wall_time: Limit::Unlimited,
                processes: Limit::Finite(1),
                memory: Limit::Finite(u64::MAX),
            }
        );
        // Omission removes nothing: `{}` is not unlimited, it is an error.
        assert!(serde_json::from_str::<Budget>("{}").is_err());
        // A misspelt key is not a limit either.
        assert!(
            serde_json::from_str::<Budget>(
                "{\"token\":5,\"cost\":0,\"wall_time\":1,\"processes\":1,\"memory\":1}"
            )
            .is_err()
        );
        // Explicit unlimited is stated; null is not it.
        assert!(
            serde_json::from_str::<Budget>(
                "{\"tokens\":null,\"cost\":0,\"wall_time\":1,\"processes\":1,\"memory\":1}"
            )
            .is_err()
        );
        // An unknown field is refused.
        assert!(
            serde_json::from_str::<Budget>(&format!("{},\"disk\":1}}", &full[..full.len() - 1]))
                .is_err()
        );
    }
}
