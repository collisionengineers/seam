//! Extra rules on top of a mode, and what they match.

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// One extra rule: `{ effect, match, reason }` from "Rules and modes" in `plans/areas/17-safety.md`.
///
/// The plan's `scope` on a rule is deferred to 17/F2, which defines matching; until then a rule
/// applies everywhere. Matching rules against a tool call is F2's; the capability set only carries
/// them. A restriction this build does not understand is refused, not dropped: unknown fields are
/// an error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// What a match decides.
    pub effect: Effect,
    /// What it applies to.
    #[serde(rename = "match")]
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
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Matcher {
    /// A tool by name: `read`, `write`, `shell`...
    Tool(String),
    /// A command by its parsed form: the program, then literal arguments. Never a raw string, and
    /// anything the parser cannot read that way is `ask`. The program is never empty: an empty
    /// prefix would match every command.
    CommandPrefix {
        /// The program, as the parser names it.
        #[serde(deserialize_with = "nonempty_program")]
        #[schemars(length(min = 1))]
        program: String,
        /// The literal arguments that follow it.
        args: Vec<String>,
    },
    /// A glob over paths.
    PathGlob(String),
    /// A host name.
    Host(String),
    /// An MCP server, or one tool of one.
    Mcp(McpTarget),
}

/// An MCP server, or one tool of one: two explicit forms, with no default from one to the other.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum McpTarget {
    /// The whole server: every tool it serves.
    Server(String),
    /// One tool of one server.
    Tool {
        /// The server's name as the agent's configuration lists it.
        server: String,
        /// The tool's name.
        tool: String,
    },
}

impl McpTarget {
    /// The part of `self` that is also `other`: a server with one of its tools is the tool; a
    /// tool with its server is the tool; two servers or two tools are themselves when equal;
    /// anything else is nothing.
    pub fn intersection(&self, other: &McpTarget) -> Option<McpTarget> {
        match (self, other) {
            (McpTarget::Server(a), McpTarget::Server(b)) => (a == b).then(|| self.clone()),
            (McpTarget::Server(a), McpTarget::Tool { server, .. }) => {
                (a == server).then(|| other.clone())
            }
            (McpTarget::Tool { server, .. }, McpTarget::Server(a)) => {
                (a == server).then(|| self.clone())
            }
            (McpTarget::Tool { server: a, tool: t }, McpTarget::Tool { server: b, tool: u }) => {
                (a == b && t == u).then(|| self.clone())
            }
        }
    }

    /// Whether `self` covers `target` entirely: a server covers its tools; a tool covers itself.
    pub fn includes(&self, target: &McpTarget) -> bool {
        self.intersection(target).as_ref() == Some(target)
    }
}

fn nonempty_program<'de, D: Deserializer<'de>>(program: D) -> Result<String, D::Error> {
    let program = String::deserialize(program)?;
    if program.is_empty() {
        Err(serde::de::Error::custom(
            "a command prefix needs a program: an empty one would match every command",
        ))
    } else {
        Ok(program)
    }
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
            matcher: Matcher::CommandPrefix {
                program: "rm".to_owned(),
                args: vec!["-rf".to_owned()],
            },
            reason: "never without a person".to_owned(),
        };
        let json = serde_json::to_string(&rule).unwrap();
        assert_eq!(
            json,
            "{\"effect\":\"deny\",\"match\":{\"command_prefix\":{\"program\":\"rm\",\"args\":[\"-rf\"]}},\
             \"reason\":\"never without a person\"}"
        );
        assert_eq!(serde_json::from_str::<Rule>(&json).unwrap(), rule);

        let whole = Matcher::Mcp(McpTarget::Server("docs".to_owned()));
        assert_eq!(
            serde_json::to_string(&whole).unwrap(),
            "{\"mcp\":{\"server\":\"docs\"}}"
        );
        let one = Matcher::Mcp(McpTarget::Tool {
            server: "docs".to_owned(),
            tool: "search".to_owned(),
        });
        assert_eq!(
            serde_json::to_string(&one).unwrap(),
            "{\"mcp\":{\"tool\":{\"server\":\"docs\",\"tool\":\"search\"}}}"
        );
        assert_eq!(
            serde_json::from_str::<Matcher>(&serde_json::to_string(&one).unwrap()).unwrap(),
            one
        );
    }

    #[test]
    fn nothing_on_a_rule_is_assumed() {
        // An MCP match is one of two explicit forms: a missing tool is an error, not the server.
        assert!(serde_json::from_str::<Matcher>("{\"mcp\":{\"server\":\"docs\"}}").is_ok());
        assert!(
            serde_json::from_str::<Matcher>("{\"mcp\":{\"tool\":{\"server\":\"docs\"}}}").is_err()
        );
        // A misspelt key is an error, never ignored.
        assert!(
            serde_json::from_str::<Matcher>(
                "{\"mcp\":{\"tool\":{\"server\":\"docs\",\"tol\":\"x\"}}}"
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<Matcher>("{\"mcp\":{\"server\":\"docs\",\"tools\":\"x\"}}")
                .is_err()
        );
        // The whole server and one tool are different forms: neither reads as the other.
        assert_ne!(whole("docs"), one("docs", "search"));
        // A command prefix needs a program; an empty one matches everything and is refused.
        assert!(
            serde_json::from_str::<Matcher>("{\"command_prefix\":{\"program\":\"\",\"args\":[]}}")
                .is_err()
        );
        assert!(serde_json::from_str::<Matcher>("{\"command_prefix\":{\"args\":[]}}").is_err());
        assert!(
            serde_json::from_str::<Matcher>("{\"command_prefix\":{\"program\":\"git\"}}").is_err()
        );
        assert!(
            serde_json::from_str::<Matcher>(
                "{\"command_prefix\":{\"program\":\"git\",\"args\":[],\"cwd\":\"/x\"}}"
            )
            .is_err()
        );
        // Unknown fields on a rule are refused.
        let with_scope =
            "{\"effect\":\"allow\",\"match\":{\"tool\":\"read\"},\"reason\":\"\",\"scope\":\"x\"}";
        assert!(serde_json::from_str::<Rule>(with_scope).is_err());
        assert!(
            serde_json::from_str::<Rule>("{\"effect\":\"allow\",\"match\":{\"tool\":\"read\"}}")
                .is_err()
        );
        assert!(
            serde_json::from_str::<Rule>(
                "{\"effect\":\"maybe\",\"match\":{\"tool\":\"read\"},\"reason\":\"\"}"
            )
            .is_err()
        );
    }

    fn whole(server: &str) -> Matcher {
        Matcher::Mcp(McpTarget::Server(server.to_owned()))
    }

    fn one(server: &str, tool: &str) -> Matcher {
        Matcher::Mcp(McpTarget::Tool {
            server: server.to_owned(),
            tool: tool.to_owned(),
        })
    }
}
