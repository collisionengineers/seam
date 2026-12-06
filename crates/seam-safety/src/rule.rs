//! Extra rules on top of a mode.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One extra rule: `{ effect, match, reason }` from "Rules and modes" in `plans/areas/17-safety.md`.
///
/// Matching rules against a tool call is package 17/F2; the capability set only carries them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Rule {
    /// What a match decides.
    pub effect: Effect,
    /// What it applies to.
    pub matcher: Matcher,
    /// Why, shown to the person who is asked and to the agent who is refused.
    pub reason: String,
}

/// What a match decides: allow, ask or deny. Ordered: deny beats ask beats allow.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    /// The call runs.
    Allow,
    /// A person is asked first.
    Ask,
    /// The call is refused.
    Deny,
}

/// What a rule matches: a tool, a command prefix, a path glob, a host, or an MCP server or tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Matcher {
    /// A tool by name: `read`, `write`, `shell`...
    Tool(String),
    /// A command by its parsed form: the program, then literal arguments. Never a raw string, and
    /// anything the parser cannot read that way is `ask`.
    CommandPrefix(Vec<String>),
    /// A glob over paths.
    PathGlob(String),
    /// A host name.
    Host(String),
    /// An MCP server, or one tool of it (`tool` is `None` for the whole server).
    Mcp {
        /// The server's name as the agent's configuration lists it.
        server: String,
        /// The tool, if the rule is about one tool only.
        tool: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_on_the_wire() {
        assert_eq!(serde_json::to_string(&Effect::Allow).unwrap(), "\"allow\"");
        assert_eq!(serde_json::to_string(&Effect::Ask).unwrap(), "\"ask\"");
        assert_eq!(serde_json::to_string(&Effect::Deny).unwrap(), "\"deny\"");

        let rule = Rule {
            effect: Effect::Deny,
            matcher: Matcher::CommandPrefix(vec!["rm".to_owned(), "-rf".to_owned()]),
            reason: "never without a person".to_owned(),
        };
        let json = serde_json::to_string(&rule).unwrap();
        assert_eq!(
            json,
            "{\"effect\":\"deny\",\"matcher\":{\"command_prefix\":[\"rm\",\"-rf\"]},\
             \"reason\":\"never without a person\"}"
        );
        assert_eq!(serde_json::from_str::<Rule>(&json).unwrap(), rule);

        let whole = Matcher::Mcp {
            server: "docs".to_owned(),
            tool: None,
        };
        assert_eq!(
            serde_json::to_string(&whole).unwrap(),
            "{\"mcp\":{\"server\":\"docs\",\"tool\":null}}"
        );
    }
}
