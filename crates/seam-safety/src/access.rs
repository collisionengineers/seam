//! What an agent may reach: files and the network.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::cut::Cut;

/// Files: the roots an agent may read and the roots it may write (`fs` in the capability set).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Fs {
    /// The roots it may read.
    pub read: Roots,
    /// The roots it may write.
    pub write: Roots,
}

impl Cut for Fs {
    /// A path is allowed only if both allow it: read with read, write with write.
    fn cut_from(&self, parent: &Self) -> Self {
        Fs {
            read: self.read.cut_from(&parent.read),
            write: self.write.cut_from(&parent.write),
        }
    }

    fn is_within(&self, parent: &Self) -> bool {
        self.read.is_within(&parent.read) && self.write.is_within(&parent.write)
    }
}

/// A set of directory roots. A path is allowed when it is under one of them.
///
/// Roots are compared as written, component by component, so two spellings of one folder are two
/// roots. A root that cannot be compared that way, because it is relative or has `..` in it, is
/// never part of a cut and is never within anything: resolve roots to absolute paths before a
/// spawn, as `plans/areas/18-orchestration.md` says profiles are resolved before the comparison.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(transparent)]
pub struct Roots {
    roots: BTreeSet<PathBuf>,
}

impl Roots {
    /// No roots: nothing is allowed.
    pub fn new() -> Self {
        Self::default()
    }

    /// The roots, sorted.
    pub fn iter(&self) -> impl Iterator<Item = &Path> {
        self.roots.iter().map(PathBuf::as_path)
    }

    /// Whether there are no roots: nothing is allowed.
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Whether `path` is under one of the roots, as written. This is a comparison of spellings for
    /// sets and tests; the broker confines a tool by directory handle, not by this.
    pub fn allows(&self, path: &Path) -> bool {
        self.roots.iter().any(|root| path.starts_with(root))
    }

    /// The roots that a cut can compare: absolute and without `..`.
    fn comparable(&self) -> impl Iterator<Item = &Path> {
        self.iter().filter(|root| is_comparable(root))
    }
}

impl<const N: usize> From<[&str; N]> for Roots {
    fn from(roots: [&str; N]) -> Self {
        roots.into_iter().map(PathBuf::from).collect()
    }
}

impl<const N: usize> From<[PathBuf; N]> for Roots {
    fn from(roots: [PathBuf; N]) -> Self {
        Self {
            roots: BTreeSet::from(roots),
        }
    }
}

impl From<BTreeSet<PathBuf>> for Roots {
    fn from(roots: BTreeSet<PathBuf>) -> Self {
        Self { roots }
    }
}

impl FromIterator<PathBuf> for Roots {
    fn from_iter<I: IntoIterator<Item = PathBuf>>(roots: I) -> Self {
        Self {
            roots: roots.into_iter().collect(),
        }
    }
}

/// Whether a root can be compared by spelling: absolute, and no `..` in it.
fn is_comparable(path: &Path) -> bool {
    path.is_absolute() && !path.components().any(|c| c == Component::ParentDir)
}

impl Cut for Roots {
    /// The roots of the one under roots of the other, each taken as deep as the deeper of the pair.
    ///
    /// Under a root `r` and under a root `p` at once means under whichever of the two is deeper,
    /// when one is under the other; a pair that is unrelated allows nothing together.
    fn cut_from(&self, parent: &Self) -> Self {
        let mut roots = BTreeSet::new();
        for asked in self.comparable() {
            for ceiling in parent.comparable() {
                if asked.starts_with(ceiling) {
                    roots.insert(asked.to_path_buf());
                } else if ceiling.starts_with(asked) {
                    roots.insert(ceiling.to_path_buf());
                }
            }
        }
        Roots { roots }
    }

    /// Whether every root of this set is under a root of the parent's.
    fn is_within(&self, parent: &Self) -> bool {
        self.iter()
            .all(|root| is_comparable(root) && parent.comparable().any(|p| root.starts_with(p)))
    }
}

/// Network: `net` in the capability set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Net {
    /// The hosts the agent may reach.
    pub hosts: Hosts,
}

impl Cut for Net {
    fn cut_from(&self, parent: &Self) -> Self {
        Net {
            hosts: self.hosts.cut_from(&parent.hosts),
        }
    }

    fn is_within(&self, parent: &Self) -> bool {
        self.hosts.is_within(&parent.hosts)
    }
}

/// The hosts an agent may reach: all of them, none, or a list of names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Hosts {
    /// Every host.
    All,
    /// No host.
    None,
    /// Only the hosts named.
    List(BTreeSet<String>),
}

impl Hosts {
    /// Whether `host` is in the set.
    pub fn allows(&self, host: &str) -> bool {
        match self {
            Hosts::All => true,
            Hosts::None => false,
            Hosts::List(hosts) => hosts.contains(host),
        }
    }
}

impl Cut for Hosts {
    /// `all` with anything is that thing; `none` with anything is `none`; two lists keep what both
    /// list.
    fn cut_from(&self, parent: &Self) -> Self {
        match (self, parent) {
            (Hosts::All, ceiling) => ceiling.clone(),
            (asked, Hosts::All) => asked.clone(),
            (Hosts::None, _) | (_, Hosts::None) => Hosts::None,
            (Hosts::List(asked), Hosts::List(ceiling)) => {
                Hosts::List(asked.intersection(ceiling).cloned().collect())
            }
        }
    }

    /// `none` is within everything, `all` only within `all`, a list within what lists all of it.
    /// An empty list is `none`.
    fn is_within(&self, parent: &Self) -> bool {
        match (self, parent) {
            (Hosts::All, Hosts::All) | (Hosts::None, _) | (Hosts::List(_), Hosts::All) => true,
            (Hosts::All, _) => false,
            (Hosts::List(asked), Hosts::None) => asked.is_empty(),
            (Hosts::List(asked), Hosts::List(ceiling)) => asked.is_subset(ceiling),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots(paths: &[&str]) -> Roots {
        Roots::from_iter(paths.iter().map(PathBuf::from))
    }

    #[test]
    fn a_path_is_allowed_only_if_both_allow_it() {
        let asked = roots(&["/work/src", "/tmp", "/other"]);
        let parent = roots(&["/work", "/var"]);
        let cut = asked.cut_from(&parent);
        // /work/src is under /work, so /work/src; /tmp and /other are unrelated to the parent's.
        assert_eq!(cut, roots(&["/work/src"]));
        assert!(cut.allows(Path::new("/work/src/main.rs")));
        assert!(!cut.allows(Path::new("/work/other")));
        assert!(cut.is_within(&parent) && cut.is_within(&asked));

        // The deeper of the pair, whichever side it is on.
        assert_eq!(
            roots(&["/work"]).cut_from(&roots(&["/work/src"])),
            roots(&["/work/src"])
        );
        // Two spellings of one folder are compared component by component: /ab is not under /a.
        assert_eq!(roots(&["/ab"]).cut_from(&roots(&["/a"])), Roots::new());
        assert!(Path::new("/a/b").starts_with(Path::new("/a/")));
        // Several roots give several pairs.
        let many = roots(&["/w/a", "/w/b", "/x"]).cut_from(&roots(&["/w", "/x/y"]));
        assert_eq!(many, roots(&["/w/a", "/w/b", "/x/y"]));
    }

    #[test]
    fn a_root_that_cannot_be_compared_is_never_cut() {
        // Relative, and with ..: never in a cut, never within anything.
        let asked = roots(&["src", "/work/../etc", "/work/ok"]);
        let parent = roots(&["/work", "/"]);
        assert_eq!(asked.cut_from(&parent), roots(&["/work/ok"]));
        assert_eq!(asked.cut_from(&Roots::new()), Roots::new());
        assert!(!asked.is_within(&parent));
        assert!(roots(&["/work/ok"]).is_within(&parent));
        assert!(!roots(&["/work/../etc"]).is_within(&roots(&["/"])));
        // A parent with such a root cannot give it.
        assert_eq!(
            roots(&["/etc/passwd"]).cut_from(&roots(&["/work/../etc"])),
            Roots::new()
        );
    }

    #[test]
    fn files_cut_read_with_read_and_write_with_write() {
        let asked = Fs {
            read: roots(&["/work/src", "/docs"]),
            write: roots(&["/tmp"]),
        };
        let parent = Fs {
            read: roots(&["/work"]),
            write: roots(&["/work", "/tmp"]),
        };
        assert_eq!(
            asked.cut_from(&parent),
            Fs {
                read: roots(&["/work/src"]),
                write: roots(&["/tmp"]),
            }
        );
        assert!(asked.cut_from(&parent).is_within(&parent));
        assert!(!asked.is_within(&parent));
    }

    #[test]
    fn hosts_meet_as_all_none_or_a_list() {
        use Hosts::{All, List, None};
        let list = |hosts: &[&str]| List(hosts.iter().map(|h| (*h).to_owned()).collect());
        assert_eq!(All.cut_from(&list(&["a"])), list(&["a"]));
        assert_eq!(list(&["a"]).cut_from(&All), list(&["a"]));
        assert_eq!(All.cut_from(&All), All);
        assert_eq!(None.cut_from(&list(&["a"])), None);
        assert_eq!(list(&["a"]).cut_from(&None), None);
        assert_eq!(list(&["a", "b"]).cut_from(&list(&["b", "c"])), list(&["b"]));
        assert!(All.is_within(&All) && !All.is_within(&list(&["a"])));
        assert!(None.is_within(&None) && None.is_within(&list(&["a"])));
        assert!(list(&["a"]).is_within(&All) && !list(&["a"]).is_within(&None));
        assert!(list(&["a", "b"]).is_within(&list(&["a", "b", "c"])));
        assert!(!list(&["a", "d"]).is_within(&list(&["a", "b", "c"])));
        assert!(list(&[]).is_within(&None) && None.is_within(&list(&[])));
        assert!(list(&["a"]).allows("a") && !list(&["a"]).allows("b"));
        assert!(All.allows("anything") && !None.allows("anything"));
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
            serde_json::from_str::<Fs>("{\"read\":[\"/a\"],\"write\":[]}").unwrap(),
            Fs {
                read: roots(&["/a"]),
                write: Roots::new(),
            }
        );
        assert_eq!(serde_json::to_string(&Hosts::All).unwrap(), "\"all\"");
        assert_eq!(serde_json::to_string(&Hosts::None).unwrap(), "\"none\"");
        assert_eq!(
            serde_json::to_string(&Hosts::List(["a".to_owned()].into())).unwrap(),
            "{\"list\":[\"a\"]}"
        );
    }
}
