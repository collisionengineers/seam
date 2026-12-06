//! The named rule sets.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::cut::Cut;

/// A named rule set that sets an agent's defaults ("Rules and modes" in `plans/areas/17-safety.md`).
///
/// Ordered from the strictest to the most permissive, `plan < ask < edit < auto < bypass`, so the
/// cut of two modes is the smaller. The rule sets themselves are package 17/F4; `bypass` is only
/// ever set by a person, per agent, and is recorded.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Read only; read-only commands run, others are denied; no network; never asks.
    Plan,
    /// Reads; writes ask; read-only commands run, others ask; network asks.
    Ask,
    /// Like `Ask`, and writes inside its own folders are allowed.
    Edit,
    /// Reads and writes inside its folders; all commands run inside the sandbox, risky ones ask;
    /// the network allow-list applies.
    Auto,
    /// Everything, with no sandbox and no asks. A different and weaker guarantee.
    Bypass,
}

impl Mode {
    /// Every mode, from the strictest to the most permissive.
    pub const ALL: [Mode; 5] = [Mode::Plan, Mode::Ask, Mode::Edit, Mode::Auto, Mode::Bypass];
}

impl Cut for Mode {
    /// The stricter of the two.
    fn cut_from(&self, parent: &Self) -> Self {
        *self.min(parent)
    }

    fn is_within(&self, parent: &Self) -> bool {
        self <= parent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_is_plan_ask_edit_auto_bypass() {
        let ordered: Vec<Mode> = Mode::ALL.into_iter().collect();
        assert_eq!(
            ordered,
            [Mode::Plan, Mode::Ask, Mode::Edit, Mode::Auto, Mode::Bypass]
        );
        for pair in Mode::ALL.windows(2) {
            assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
        }
    }

    #[test]
    fn the_cut_is_the_stricter_of_the_two_whichever_side_it_is_on() {
        assert_eq!(Mode::Bypass.cut_from(&Mode::Edit), Mode::Edit);
        assert_eq!(Mode::Edit.cut_from(&Mode::Bypass), Mode::Edit);
        assert_eq!(Mode::Ask.cut_from(&Mode::Ask), Mode::Ask);
        assert!(Mode::Plan.is_within(&Mode::Auto));
        assert!(!Mode::Auto.is_within(&Mode::Plan));
        assert!(Mode::Auto.is_within(&Mode::Auto));
    }

    #[test]
    fn the_names_on_the_wire() {
        for mode in Mode::ALL {
            let json = serde_json::to_string(&mode).unwrap();
            let expected = match mode {
                Mode::Plan => "\"plan\"",
                Mode::Ask => "\"ask\"",
                Mode::Edit => "\"edit\"",
                Mode::Auto => "\"auto\"",
                Mode::Bypass => "\"bypass\"",
            };
            assert_eq!(json, expected);
            assert_eq!(serde_json::from_str::<Mode>(&json).unwrap(), mode);
        }
    }
}
