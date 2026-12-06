//! Files: the roots an agent may read and write, as the node spells them.

use std::collections::BTreeSet;
use std::fmt::{self, Display};
use std::iter::FromIterator;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// A directory root on a node, in one defined spelling.
///
/// The spelling is ours, not the operating system's, so that equal roots are equal on every
/// machine and a client never has to guess what a path means. A client treats it as opaque: a
/// node's path means something only on that node.
///
/// A root is anchored and lexically clean. It is one of:
///
/// - `/a/b`: rooted at `/`, segments separated by `/`;
/// - `C:\a\b`: a drive letter (upper case), a separator, segments separated by `\`;
/// - `\\server\share\a\b`: a share, segments separated by `\`.
///
/// On input, `/` and `\` both separate segments of a drive or share root, and only `/` those of a
/// `/` root (there `\` is a character of a name); `.` segments and empty segments are dropped, so
/// `/a/./b//` is `/a/b`, and `c:/a` is `C:\a`; a trailing separator is dropped. Refused: empty;
/// not anchored (`a`, `C:a`, `\a`: these depend on where the process is); any `..` segment (what
/// it names depends on links: resolve it first); and device paths (`\\?\`, `\\.\`).
///
/// A spelling is never a grant. Whether a root may be opened is decided by the broker, which
/// holds a directory handle for each root of the parent and derives a child's root handles from
/// the parent's held handles, never by resolving the child's spelling on its own (17/F3); a
/// symlink inside the parent's root is the parent's to give, a link out of it is not a path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct Root(String);

impl Root {
    /// The root at `spelling`, normalised.
    ///
    /// # Errors
    ///
    /// [`InvalidRoot`] when the spelling is not a root: empty, not anchored, with a `..` segment,
    /// or a device path.
    pub fn new(spelling: &str) -> Result<Root, InvalidRoot> {
        let (anchor, segments) = parse(spelling)?;
        Ok(Root(render(&anchor, &segments)))
    }

    /// The spelling, normalised.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `path` is under this root by spelling: the same anchor, then these segments first.
    /// Lexical only: it resolves nothing, and a spelling is never a grant (see the type).
    pub fn lexically_contains(&self, path: &Root) -> bool {
        let (anchor, above) = split(&self.0);
        let (base, below) = split(&path.0);
        anchor == base && below.starts_with(&above[..])
    }
}

/// What is wrong with a root's spelling, as [`Root::new`] refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidRoot {
    /// Empty.
    Empty,
    /// Not `/…`, `X:\…` or `\\server\share\…`.
    NotAnchored,
    /// A `..` segment.
    ParentDir,
    /// `\\?\` or `\\.\`.
    Verbatim,
}

impl Display for InvalidRoot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidRoot::Empty => write!(f, "a root is never empty"),
            InvalidRoot::NotAnchored => write!(
                f,
                "a root is anchored: `/…`, a drive and a separator (`C:\\…`), or a share (`\\\\server\\share\\…`)"
            ),
            InvalidRoot::ParentDir => write!(f, "a root has no `..` in it: resolve it first"),
            InvalidRoot::Verbatim => {
                write!(f, "`\\\\?\\` and `\\\\.\\` are device paths, not roots")
            }
        }
    }
}

impl std::error::Error for InvalidRoot {}

impl std::str::FromStr for Root {
    type Err = InvalidRoot;

    fn from_str(spelling: &str) -> Result<Self, InvalidRoot> {
        Root::new(spelling)
    }
}

impl<'de> Deserialize<'de> for Root {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let spelling = String::deserialize(deserializer)?;
        Root::new(&spelling).map_err(serde::de::Error::custom)
    }
}

/// The anchor of a root: what makes it mean the same thing wherever the process is.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Anchor {
    Unix,
    Drive(char),
    Share { server: String, share: String },
}

fn either(c: char) -> bool {
    c == '/' || c == '\\'
}

/// A spelling into its anchor and its clean segments, or why it is not a root.
fn parse(spelling: &str) -> Result<(Anchor, Vec<&str>), InvalidRoot> {
    if spelling.is_empty() {
        return Err(InvalidRoot::Empty);
    }
    let bytes = spelling.as_bytes();
    if let Some(after) = spelling.strip_prefix("\\\\") {
        if after.starts_with("?\\") || after.starts_with(".\\") {
            return Err(InvalidRoot::Verbatim);
        }
        let mut parts = after.split(either);
        let server = non_empty(parts.next())?;
        let share = non_empty(parts.next())?;
        return clean(
            Anchor::Share {
                server: server.to_owned(),
                share: share.to_owned(),
            },
            parts,
        );
    }
    let (anchor, rest, unix): (Anchor, &str, bool) = if bytes[0] == b'/' {
        (Anchor::Unix, &spelling[1..], true)
    } else if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && either(bytes[2] as char)
    {
        (
            Anchor::Drive(char::from(bytes[0]).to_ascii_uppercase()),
            &spelling[3..],
            false,
        )
    } else {
        return Err(InvalidRoot::NotAnchored);
    };
    if unix {
        clean(anchor, rest.split('/'))
    } else {
        clean(anchor, rest.split(either))
    }
}

fn non_empty(part: Option<&str>) -> Result<&str, InvalidRoot> {
    part.filter(|part| !part.is_empty())
        .ok_or(InvalidRoot::NotAnchored)
}

fn clean<'a>(
    anchor: Anchor,
    segments: impl Iterator<Item = &'a str>,
) -> Result<(Anchor, Vec<&'a str>), InvalidRoot> {
    let mut kept = Vec::new();
    for segment in segments {
        match segment {
            "" | "." => {}
            ".." => return Err(InvalidRoot::ParentDir),
            name => kept.push(name),
        }
    }
    Ok((anchor, kept))
}

fn render(anchor: &Anchor, segments: &[&str]) -> String {
    match anchor {
        Anchor::Unix if segments.is_empty() => "/".to_owned(),
        Anchor::Unix => format!("/{}", segments.join("/")),
        Anchor::Drive(drive) => format!("{drive}:\\{}", segments.join("\\")),
        Anchor::Share { server, share } => {
            format!("\\\\{server}\\{share}\\{}", segments.join("\\"))
        }
    }
}

/// A normalised spelling back into its anchor and segments.
fn split(spelling: &str) -> (Anchor, Vec<&str>) {
    if let Some(after) = spelling.strip_prefix("\\\\") {
        let mut parts = after.split('\\');
        let server = parts.next().unwrap_or_default();
        let share = parts.next().unwrap_or_default();
        return (
            Anchor::Share {
                server: server.to_owned(),
                share: share.to_owned(),
            },
            parts.filter(|part| !part.is_empty()).collect(),
        );
    }
    let bytes = spelling.as_bytes();
    if bytes[0] == b'/' {
        return (
            Anchor::Unix,
            spelling[1..]
                .split('/')
                .filter(|part| !part.is_empty())
                .collect(),
        );
    }
    (
        Anchor::Drive(char::from(bytes[0])),
        spelling[3..]
            .split('\\')
            .filter(|part| !part.is_empty())
            .collect(),
    )
}

/// A set of directory roots. A path is allowed when it is under one of them.
///
/// Every root is comparable, since a [`Root`] is anchored and clean; so a cut of two sets keeps,
/// for every pair of roots with one under the other, the deeper one: a path is allowed only if
/// both allow it. A symlink is not resolved here; see [`Root`] for who opens what.
#[derive(
    Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
#[schemars(transparent)]
pub struct Roots {
    roots: BTreeSet<Root>,
}

impl Roots {
    /// No roots: nothing is allowed.
    pub fn new() -> Self {
        Self::default()
    }

    /// The roots, sorted.
    pub fn iter(&self) -> impl Iterator<Item = &Root> {
        self.roots.iter()
    }

    /// Whether there are no roots: nothing is allowed.
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Whether `path` is under one of the roots, by spelling. Lexical only: this resolves nothing
    /// and grants nothing; the broker confines a tool by directory handle (see [`Root`]).
    pub fn lexical_allows(&self, path: &Root) -> bool {
        self.roots.iter().any(|root| root.lexically_contains(path))
    }
}

impl FromIterator<Root> for Roots {
    fn from_iter<I: IntoIterator<Item = Root>>(roots: I) -> Self {
        Self {
            roots: roots.into_iter().collect(),
        }
    }
}

impl From<BTreeSet<Root>> for Roots {
    fn from(roots: BTreeSet<Root>) -> Self {
        Self { roots }
    }
}

impl<const N: usize> From<[Root; N]> for Roots {
    fn from(roots: [Root; N]) -> Self {
        Self {
            roots: BTreeSet::from(roots),
        }
    }
}

/// Files: the roots an agent may read and the roots it may write (`fs` in the capability set).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fs {
    /// The roots it may read.
    pub read: Roots,
    /// The roots it may write.
    pub write: Roots,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(spelling: &str) -> Root {
        Root::new(spelling).unwrap()
    }

    fn roots(spellings: &[&str]) -> Roots {
        spellings.iter().map(|s| root(s)).collect()
    }

    #[test]
    fn one_spelling_per_root() {
        for (given, canonical) in [
            ("/", "/"),
            ("/a", "/a"),
            ("/a/./b", "/a/b"),
            ("/a/b/", "/a/b"),
            ("//a//b", "/a/b"),
            ("/a/.../b", "/a/.../b"),
            ("/a\\b", "/a\\b"),
            ("C:\\", "C:\\"),
            ("C:\\a\\b", "C:\\a\\b"),
            ("c:/a/./b/", "C:\\a\\b"),
            ("C:/a//b\\c", "C:\\a\\b\\c"),
            ("\\\\server\\share", "\\\\server\\share\\"),
            ("\\\\server\\share\\a/b", "\\\\server\\share\\a\\b"),
            ("//server/share/a", "/server/share/a"),
            ("\\\\Server\\Share\\a", "\\\\Server\\Share\\a"),
        ] {
            assert_eq!(root(given).as_str(), canonical, "{given}");
        }
        // Equal roots are equal, whatever the input spelling; different ones are not.
        assert_eq!(root("/a/./b/"), root("/a//b"));
        assert_eq!(root("c:/a"), root("C:\\a"));
        assert_ne!(root("/a\\b"), root("/a/b"));
        assert_ne!(root("/A"), root("/a"));
        assert_ne!(root("/a"), root("C:\\a"));
        assert_ne!(root("\\\\s\\share"), root("\\\\s\\other"));
    }

    #[test]
    fn what_is_not_a_root_is_refused() {
        for bad in [
            "",
            "a",
            "a/b",
            "./a",
            "C:a",
            "C:",
            "\\a",
            "/a/../b",
            "/..",
            "..",
            "C:\\a\\..\\b",
            "\\?\\C:\\a",
            "\\.\\a",
            "\\server",
            "\\server\\share\\..\\x",
        ] {
            assert!(Root::new(bad).is_err(), "{bad}");
            assert!(
                serde_json::from_str::<Root>(format!("\"{bad}\"").as_str()).is_err(),
                "{bad}"
            );
        }
        // `..` is refused as a whole segment only.
        for fine in ["/", "/a/..b", "/a/b...", "/..."] {
            assert!(Root::new(fine).is_ok(), "{fine}");
        }
        assert_eq!(Root::new("a").unwrap_err(), InvalidRoot::NotAnchored);
        assert_eq!(Root::new("/a/../b").unwrap_err(), InvalidRoot::ParentDir);
        assert_eq!(
            Root::new("\\\\?\\\\C:\\\\").unwrap_err(),
            InvalidRoot::Verbatim
        );
        assert_eq!(Root::new("").unwrap_err(), InvalidRoot::Empty);
        assert_eq!(
            Root::new("\\\\server\\share\\..\\x").unwrap_err(),
            InvalidRoot::ParentDir
        );
        // A root is a string: there is no way in with bytes that are not UTF-8.
        assert!(serde_json::from_str::<Root>("5").is_err());
        assert!(serde_json::from_str::<Root>("{}").is_err());
    }

    #[test]
    fn containment_is_by_spelling() {
        assert!(root("/work").lexically_contains(&root("/work/src/main.rs")));
        assert!(!root("/work").lexically_contains(&root("/workspace")));
        assert!(root("/work").lexically_contains(&root("/work")));
        assert!(root("/").lexically_contains(&root("/")));
        assert!(root("/").lexically_contains(&root("/a")));
        assert!(!root("/").lexically_contains(&root("C:\\a")));
        // In a `/` root, `\` is a character of a name, not a separator.
        assert!(!root("/a\\b").lexically_contains(&root("/a\\b\\c")));
        assert!(root("/a\\b").lexically_contains(&root("/a\\b/c")));
        assert!(!root("/a").lexically_contains(&root("/a\\b")));
        assert!(root("C:\\work").lexically_contains(&root("C:\\work\\src")));
        assert!(!root("C:\\work").lexically_contains(&root("D:\\work")));
        assert!(root("C:\\").lexically_contains(&root("C:\\a")));
        assert!(root("\\\\s\\share").lexically_contains(&root("\\\\s\\share\\a")));
        assert!(!root("\\\\s\\share").lexically_contains(&root("\\\\s\\other\\a")));
        // Traversal and the empty root cannot be spelled at all.
        assert!(Root::new("/work/../etc/passwd").is_err());
        assert!(Root::new("").is_err());
        assert!(!roots(&["/work"]).lexical_allows(&root("/etc/passwd")));
        assert!(!Roots::new().lexical_allows(&root("/")));
    }

    #[test]
    fn the_names_on_the_wire() {
        let fs = Fs {
            read: roots(&["/work", "/tmp"]),
            write: Roots::new(),
        };
        assert_eq!(
            serde_json::to_string(&fs).unwrap(),
            "{\"read\":[\"/tmp\",\"/work\"],\"write\":[]}"
        );
        assert_eq!(
            serde_json::from_str::<Fs>("{\"read\":[\"/a/./b\"],\"write\":[]}").unwrap(),
            Fs {
                read: roots(&["/a/b"]),
                write: Roots::new(),
            }
        );
        // Deserialising normalises, so equal sets compare equal whatever came in.
        let a: Fs = serde_json::from_str("{\"read\":[\"/a\",\"/a/./b\"],\"write\":[]}").unwrap();
        let b: Fs = serde_json::from_str("{\"read\":[\"/a/b\",\"/a/\"],\"write\":[]}").unwrap();
        assert_eq!(a, b);
        assert_eq!(
            serde_json::to_value(&a).unwrap()["read"],
            serde_json::json!(["/a", "/a/b"])
        );
        // Nothing on files is assumed: a missing field or an unknown one is an error.
        assert!(serde_json::from_str::<Fs>("{\"read\":[]}").is_err());
        assert!(serde_json::from_str::<Fs>("{\"read\":[],\"write\":[],\"execute\":[]}").is_err());
        assert!(serde_json::from_str::<Roots>("[\"a\"]").is_err());
        assert!(serde_json::from_str::<Roots>("\"/a\"").is_err());
    }
}
