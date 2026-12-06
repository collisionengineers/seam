//! What an agent may spend.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::cut::Cut;

/// The ceilings on what an agent and its subtree may use ("Budgets" in `plans/areas/17-safety.md`).
///
/// Every number is cut to the smaller of the two; `None` is no limit. Keeping the ledger and
/// refusing a request that does not fit is package 17/F9; this is only the ceiling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Budget {
    /// Tokens, counted.
    pub tokens: Option<u64>,
    /// Money, in millionths of the account's currency unit, so that prices per million convert
    /// exactly.
    pub cost: Option<u64>,
    /// Wall-clock time, in seconds.
    pub wall_time: Option<u64>,
    /// Processes at once.
    pub processes: Option<u64>,
    /// Memory, in bytes.
    pub memory: Option<u64>,
}

impl Cut for Budget {
    /// Every number, the smaller of the two.
    fn cut_from(&self, parent: &Self) -> Self {
        Budget {
            tokens: self.tokens.cut_from(&parent.tokens),
            cost: self.cost.cut_from(&parent.cost),
            wall_time: self.wall_time.cut_from(&parent.wall_time),
            processes: self.processes.cut_from(&parent.processes),
            memory: self.memory.cut_from(&parent.memory),
        }
    }

    fn is_within(&self, parent: &Self) -> bool {
        self.tokens.is_within(&parent.tokens)
            && self.cost.is_within(&parent.cost)
            && self.wall_time.is_within(&parent.wall_time)
            && self.processes.is_within(&parent.processes)
            && self.memory.is_within(&parent.memory)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_number_the_smaller_of_the_two() {
        let asked = Budget {
            tokens: Some(1_000),
            cost: Some(500),
            wall_time: None,
            processes: Some(8),
            memory: Some(1 << 30),
        };
        let parent = Budget {
            tokens: Some(2_000),
            cost: None,
            wall_time: Some(600),
            processes: Some(4),
            memory: None,
        };
        assert_eq!(
            asked.cut_from(&parent),
            Budget {
                tokens: Some(1_000),
                cost: Some(500),
                wall_time: Some(600),
                processes: Some(4),
                memory: Some(1 << 30),
            }
        );
        assert!(asked.cut_from(&parent).is_within(&parent));
        // No wall-time limit is not within a parent's time limit.
        assert!(!asked.is_within(&parent));
    }
}
