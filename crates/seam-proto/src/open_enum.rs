//! Enums that travel as strings and that a newer peer may extend.

/// A string enum with an `Unknown` variant for values this build does not know,
/// so that a newer peer never breaks an older one ("Minor versions never
/// break").
///
/// The payload of `Unknown` is a type of its own that only `from_wire` makes, so
/// it never holds a known spelling.
macro_rules! open_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident, unknown $unknown:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $wire:literal,)+
        }
    ) => {
        $(#[$meta])*
        ///
        /// A value this build does not know is made with `from_wire` only.
        // `serde(..)` is read by the schema derive; serde itself goes through
        // `as_str` and `from_wire` below.
        #[derive(Debug, Clone, PartialEq, Eq, Hash, schemars::JsonSchema)]
        pub enum $name {
            $($(#[$variant_meta])* #[serde(rename = $wire)] $variant,)+
            /// A value this build does not know, kept as it was received.
            #[serde(untagged)]
            Unknown($unknown),
        }

        /// A value this build does not know. Read it with the enum's `as_str`.
        #[derive(Debug, Clone, PartialEq, Eq, Hash, schemars::JsonSchema)]
        pub struct $unknown(String);

        impl $name {
            /// Every value this build knows.
            pub const KNOWN: &'static [Self] = &[$(Self::$variant),+];

            /// The value spelt `text`: the known one if there is one.
            #[must_use]
            pub fn from_wire(text: impl Into<String>) -> Self {
                let text = text.into();
                match text.as_str() {
                    $($wire => Self::$variant,)+
                    _ => Self::Unknown($unknown(text)),
                }
            }

            /// The wire form.
            #[must_use]
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $wire,)+
                    Self::Unknown(other) => &other.0,
                }
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <String as serde::Deserialize>::deserialize(deserializer).map(Self::from_wire)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

pub(crate) use open_enum;
