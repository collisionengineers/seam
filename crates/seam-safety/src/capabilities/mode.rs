//! The named rule sets.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A named rule set that sets an agent's defaults ("Rules and modes" in `plans/areas/17-safety.md`).
///
/// Ordered from the strictest to the most permissive, `plan < ask < edit < auto < bypass`, so the
/// cut of two modes is the smaller.
///
/// A mode never widens beyond the lists. Whatever the mode, `net.hosts` is a hard ceiling, and so
/// are `fs`, `tools`, `mcp` and `outward`: a mode's "ask" only turns something the set lists into a
/// question, it never makes an unlisted thing reachable. The rule sets themselves are package
/// 17/F4; `bypass` is only ever set by a person, per agent, and is recorded.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Read only; read-only commands run, others are denied; no network; never asks.
    Plan,
    /// Reads; writes ask; read-only commands run, others ask; listed hosts ask.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_order_is_plan_ask_edit_auto_bypass() {
        for pair in Mode::ALL.windows(2) {
            assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
        }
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
        assert!(serde_json::from_str::<Mode>("\"manual\"").is_err());
    }
}
