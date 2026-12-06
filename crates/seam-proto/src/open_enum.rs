//! Enums that travel as strings and that a newer peer may extend.

/// A string enum with an `Unknown` variant for values this build does not know,
/// so that a newer peer never breaks an older one ("Minor versions never
/// break").
macro_rules! open_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident = $wire:literal,)+
        }
    ) => {
        $(#[$meta])*
        #[derive(
            Debug,
            Clone,
            PartialEq,
            Eq,
            Hash,
            serde::Serialize,
            serde::Deserialize,
            schemars::JsonSchema,
        )]
        pub enum $name {
            $($(#[$variant_meta])* #[serde(rename = $wire)] $variant,)+
            /// A value this build does not know, kept as it was received. Never
            /// build one from a known value: it would read back as that value.
            #[serde(untagged)]
            Unknown(String),
        }

        impl $name {
            /// Every value this build knows.
            pub const KNOWN: &'static [Self] = &[$(Self::$variant),+];

            /// The wire form.
            #[must_use]
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $wire,)+
                    Self::Unknown(other) => other,
                }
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
