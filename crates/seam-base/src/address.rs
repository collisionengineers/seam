//! The paths people type: `@node/session:window.pane`, `team/agent`, `#task`
//! (`plans/areas/10-protocol.md`, "Addresses"). The node's `resolve` turns one
//! into an ID.

use std::fmt;
use std::str::FromStr;

use crate::Error;
use crate::wire::string_wire;

/// One name inside an [`Address`]: not empty, and without white space, control
/// characters or any of `@ / : . #`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(String);

impl Name {
    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Name {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let forbidden = |c: char| c.is_whitespace() || c.is_control() || "@/:.#".contains(c);
        if text.is_empty() || text.contains(forbidden) {
            return Err(Error::Name {
                text: text.to_owned(),
            });
        }
        Ok(Self(text.to_owned()))
    }
}

string_wire!(
    Name,
    "A name inside an address: not empty, without white space, control characters or any of `@ / : . #`."
);

/// What an [`Address`] points at.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Target {
    /// `session:window.pane`.
    Pane {
        /// The session's name.
        session: Name,
        /// The window within the session.
        window: Name,
        /// The pane within the window.
        pane: Name,
    },
    /// `team/agent`.
    Agent {
        /// The team's name.
        team: Name,
        /// The agent within the team.
        agent: Name,
    },
    /// `#task`.
    Task {
        /// The task's name.
        task: Name,
    },
}

/// A path a person types.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Address {
    /// The node, written `@node/` in front; `None` is the node that is asked.
    pub node: Option<Name>,
    /// The object on that node.
    pub target: Target,
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(node) = &self.node {
            write!(f, "@{node}/")?;
        }
        match &self.target {
            Target::Pane {
                session,
                window,
                pane,
            } => write!(f, "{session}:{window}.{pane}"),
            Target::Agent { team, agent } => write!(f, "{team}/{agent}"),
            Target::Task { task } => write!(f, "#{task}"),
        }
    }
}

impl FromStr for Address {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let invalid = || Error::Address {
            text: text.to_owned(),
        };
        let (node, path) = match text.strip_prefix('@') {
            Some(rest) => {
                let (node, path) = rest.split_once('/').ok_or_else(invalid)?;
                (Some(node.parse()?), path)
            }
            None => (None, text),
        };
        // The separators are not allowed in names, so any second one is rejected
        // by the name it would end up in.
        let target = if let Some(task) = path.strip_prefix('#') {
            Target::Task {
                task: task.parse()?,
            }
        } else if let Some((session, rest)) = path.split_once(':') {
            let (window, pane) = rest.split_once('.').ok_or_else(invalid)?;
            Target::Pane {
                session: session.parse()?,
                window: window.parse()?,
                pane: pane.parse()?,
            }
        } else {
            let (team, agent) = path.split_once('/').ok_or_else(invalid)?;
            Target::Agent {
                team: team.parse()?,
                agent: agent.parse()?,
            }
        };
        Ok(Self { node, target })
    }
}

string_wire!(
    Address,
    "A path a person types: `session:window.pane`, `team/agent` or `#task`, each optionally after `@node/`."
);
