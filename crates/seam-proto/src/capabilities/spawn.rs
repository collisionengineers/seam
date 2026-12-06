//! Spawning children, and the limits it and the budget are written with.

use std::collections::BTreeSet;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A ceiling: a finite number, or explicitly no limit.
///
/// Nothing is assumed: a limit that is missing, `null`, negative or fractional is a decode error,
/// never "unlimited". On the wire it is a whole number of units, or the string `"unlimited"`.
/// Ordered with `Finite(_)` below `Unlimited`, so the smaller of two is the min.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Limit {
    /// At most this much.
    Finite(u64),
    /// No limit, said.
    Unlimited,
}

impl Serialize for Limit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Limit::Finite(n) => serializer.serialize_u64(*n),
            Limit::Unlimited => serializer.serialize_str("unlimited"),
        }
    }
}

impl<'de> Deserialize<'de> for Limit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Wire;

        impl<'de> serde::de::Visitor<'de> for Wire {
            type Value = Limit;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "a whole number of units, or the string \"unlimited\"")
            }

            fn visit_u64<E: serde::de::Error>(self, n: u64) -> Result<Limit, E> {
                Ok(Limit::Finite(n))
            }

            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Limit, E> {
                if s == "unlimited" {
                    Ok(Limit::Unlimited)
                } else {
                    Err(E::custom(format!("{s:?} is not a limit")))
                }
            }
        }

        deserializer.deserialize_any(Wire)
    }
}

impl JsonSchema for Limit {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Limit".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = serde_json::Map::new();
        schema.insert(
            "oneOf".to_owned(),
            serde_json::json!([
                { "type": "integer", "format": "uint64", "minimum": 0 },
                { "type": "string", "const": "unlimited" },
            ]),
        );
        schema.insert(
            "description".to_owned(),
            serde_json::json!(
                "A ceiling: a whole number of units, or `\"unlimited\"`. Never assumed: a missing one is an error."
            ),
        );
        schemars::Schema::from(schema)
    }
}

impl Limit {
    /// One level less: `Unlimited` stays, `Finite(0)` stays, `Finite(n)` is `Finite(n - 1)`.
    pub fn minus_one(self) -> Limit {
        match self {
            Limit::Unlimited => Limit::Unlimited,
            Limit::Finite(0) => Limit::Finite(0),
            Limit::Finite(n) => Limit::Finite(n - 1),
        }
    }

    /// Whether anything at all fits: `Unlimited`, or a finite number above zero.
    pub fn is_positive(self) -> bool {
        match self {
            Limit::Unlimited => true,
            Limit::Finite(n) => n > 0,
        }
    }
}

/// How many levels an agent may have below it, [`Limit`] with its own policy: a child's depth is
/// the smaller of what it asked for and one less than its parent's, so depth shrinks down the
/// tree, and a set with depth zero may not spawn.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
#[schemars(transparent)]
pub struct Depth(Limit);

impl Depth {
    /// A depth of `limit` levels.
    pub const fn new(limit: Limit) -> Depth {
        Depth(limit)
    }

    /// The limit itself.
    pub const fn limit(self) -> Limit {
        self.0
    }
}

/// `spawn` in the capability set: whether an agent may start children, how many, and which
/// profiles and nodes it may give them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    /// Whether it may spawn at all. A child gets it only if both say yes and the depth it gets is
    /// above zero: a set with depth zero may not spawn.
    pub may: bool,
    /// The most children at once.
    pub max_children: Limit,
    /// The most levels below it, this one excluded; `Unlimited` or a finite number. A child's is
    /// one less than its parent's.
    pub max_depth: Depth,
    /// The profiles it may give a child; not listed means none.
    pub profiles: BTreeSet<String>,
    /// The nodes it may start a child on; not listed means none.
    pub nodes: BTreeSet<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_is_stated_never_assumed() {
        assert_eq!(serde_json::to_string(&Limit::Finite(5)).unwrap(), "5");
        assert_eq!(
            serde_json::to_string(&Limit::Unlimited).unwrap(),
            "\"unlimited\""
        );
        assert_eq!(
            serde_json::from_str::<Limit>("5").unwrap(),
            Limit::Finite(5)
        );
        assert_eq!(
            serde_json::from_str::<Limit>("\"unlimited\"").unwrap(),
            Limit::Unlimited
        );
        assert_eq!(
            serde_json::from_str::<Limit>("0").unwrap(),
            Limit::Finite(0)
        );
        // Omission, misspelling, null, negative, fractional and overflowing are errors.
        for bad in [
            "null",
            "-1",
            "1.5",
            "18446744073709551616",
            "\"Unlimited\"",
            "\"none\"",
            "[]",
            "\"\"",
        ] {
            assert!(serde_json::from_str::<Limit>(bad).is_err(), "{bad}");
        }
        let full = "{\"may\":true,\"max_children\":5,\"max_depth\":\"unlimited\",\"profiles\":[],\"nodes\":[]}";
        assert_eq!(
            serde_json::from_str::<Spawn>(full).unwrap(),
            Spawn {
                may: true,
                max_children: Limit::Finite(5),
                max_depth: Depth::new(Limit::Unlimited),
                profiles: BTreeSet::new(),
                nodes: BTreeSet::new(),
            }
        );
        // A missing limit, a misspelt one, an unknown field.
        assert!(
            serde_json::from_str::<Spawn>(
                "{\"may\":true,\"max_depth\":\"unlimited\",\"profiles\":[],\"nodes\":[]}"
            )
            .is_err()
        );
        assert!(serde_json::from_str::<Spawn>("{\"may\":true,\"max_child\":5,\"max_depth\":\"unlimited\",\"profiles\":[],\"nodes\":[]}").is_err());
        assert!(serde_json::from_str::<Spawn>("{\"may\":true,\"max_children\":null,\"max_depth\":\"unlimited\",\"profiles\":[],\"nodes\":[]}").is_err());
        assert!(
            serde_json::from_str::<Spawn>(&format!("{},\"fork\":true}}", &full[..full.len() - 1]))
                .is_err()
        );
        assert!(
            serde_json::from_str::<Spawn>(
                "{\"may\":\"yes\",\"max_children\":5,\"max_depth\":1,\"profiles\":[],\"nodes\":[]}"
            )
            .is_err()
        );
    }

    #[test]
    fn depth_and_limits() {
        assert_eq!(Limit::Finite(3).minus_one(), Limit::Finite(2));
        assert_eq!(Limit::Finite(0).minus_one(), Limit::Finite(0));
        assert_eq!(Limit::Unlimited.minus_one(), Limit::Unlimited);
        assert!(Limit::Unlimited.is_positive() && Limit::Finite(1).is_positive());
        assert!(!Limit::Finite(0).is_positive());
        assert!(Limit::Finite(1) < Limit::Unlimited && Limit::Finite(0) < Limit::Finite(1));
        assert_eq!(
            serde_json::to_string(&Depth::new(Limit::Finite(2))).unwrap(),
            "2"
        );
        assert_eq!(
            serde_json::from_str::<Depth>("\"unlimited\"").unwrap(),
            Depth::new(Limit::Unlimited)
        );
    }
}
