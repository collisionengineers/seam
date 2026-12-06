//! The paths people type: `@node/session:window.pane`, `team/agent`, `#task`
//! (`plans/areas/10-protocol.md`, "Addresses"). The node's `resolve` turns one
//! into an ID.

use std::fmt;
use std::str::FromStr;

use crate::Error;
use crate::wire::string_wire;

/// The regular expression of one [`Name`], for the schemas.
macro_rules! name_pattern {
    () => {
        r"[^@/:.#\p{White_Space}\p{Cc}\p{Cf}]+"
    };
}

/// One name inside an [`Address`], a node's name included: not empty, and
/// without white space, control characters, format characters (bidirectional
/// overrides, zero-width characters, the byte order mark) or any of `@ / : . #`.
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
        let forbidden =
            |c: char| c.is_whitespace() || c.is_control() || is_format(c) || "@/:.#".contains(c);
        if text.is_empty() || text.contains(forbidden) {
            return Err(Error::Name {
                text: text.to_owned(),
            });
        }
        Ok(Self(text.to_owned()))
    }
}

/// Unicode's general category `Cf`, which the standard library does not expose.
/// `tests/addresses.rs` compares every character with the tables of `regex`.
const fn is_format(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{890}'..='\u{891}'
            | '\u{8e2}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{110bd}'
            | '\u{110cd}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0001}'
            | '\u{e0020}'..='\u{e007f}'
    )
}

string_wire!(
    Name,
    concat!("^", name_pattern!(), "$"),
    "A name inside an address, a node's name included: not empty, without white space, \
     control or format characters or any of `@ / : . #`."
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
    concat!(
        "^(@",
        name_pattern!(),
        "/)?(",
        name_pattern!(),
        ":",
        name_pattern!(),
        r"\.",
        name_pattern!(),
        "|",
        name_pattern!(),
        "/",
        name_pattern!(),
        "|#",
        name_pattern!(),
        ")$"
    ),
    "A path a person types: `session:window.pane`, `team/agent` or `#task`, each optionally after `@node/`."
);
