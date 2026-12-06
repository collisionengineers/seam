//! The one declaration of the cut, and the macro that reads it.
//!
//! `cuttable!` is invoked once, in `mod.rs`, with every field of the capability set and of its
//! parts. A field is written `name (policy) as Variant: Type`, and the policy is not a comment:
//! it is the trait whose `meet` and `within` cut that field, generated into the cut, the
//! containment check and the reporting from this one line. A field of a struct that is not named
//! here makes the generated literal fail to compile; a policy a field's type does not implement
//! does not compile either. There is no way to mention a field without cutting it.
//!
//! Policies: `(meet)`, `(rules)`, `(roots)`, `(depth)`, `(and_if_positive(earlier_field))` for a
//! switch that depends on a field cut before it, and `(part { … })` for a nested struct cut by
//! its own leaves, each with its own policy.
//!
//! The inner rules pass the names of `self`, `parent`, `other`, `field` and `answer` along,
//! because identifiers made in a macro cannot see the ones a function's signature made.

macro_rules! cuttable {
    (root $root:ident { $( $(#[$fmeta:meta])* $field:ident $body:tt as $variant:ident : $ty:ty ),* $(,)? }) => {
        crate::cut::declare::cuttable!(@enum [] [] [] [ $( $field $variant $body, )* ]);

        impl Field {
            /// Every leaf, in the order of the declaration.
            pub const ALL: &'static [Field] = &FIELD_VARIANTS;

            /// Each leaf's path, in the order of `ALL`.
            const NAMES: &'static [&'static str] = &FIELD_NAMES;

            /// The leaf's path, `field` or `part.field`, as it is on the wire.
            pub const fn name(self) -> &'static str {
                Self::NAMES[self as usize]
            }
        }

        impl From<Field> for &'static str {
            fn from(field: Field) -> Self {
                field.name()
            }
        }

        impl Cuttable for $root {
            fn cut_from(&self, parent: &Self) -> Self {
                $( crate::cut::declare::cuttable!(@cut self parent $field $body $ty); )*
                Self { $( $field ),* }
            }

            fn is_within(&self, parent: &Self) -> bool {
                true $( && crate::cut::declare::cuttable!(@within self parent $field $body $ty) )*
            }

            fn is_part_of(&self, grant: &Self) -> bool {
                true $( && crate::cut::declare::cuttable!(@partof self grant $field $body $ty) )*
            }

            fn narrowed_in(&self, other: &Self, field: Field) -> Option<bool> {
                let mut answer: Option<bool> = None;
                $( crate::cut::declare::cuttable!(@leaf self other field answer $field $variant $body $ty); )*
                $( crate::cut::declare::cuttable!(@chain self other field answer $field $body $ty); )*
                answer
            }
        }

        $( crate::cut::declare::cuttable!(@part $field $body $ty); )*
    };

    // The leaf enum and its two lists, built one field at a time: a macro call cannot stand where
    // a variant or an array element does, and a part has several leaves.
    (@enum [$( $variants:tt )*] [$( $qualified:tt )*] [$( $names:tt )*] [ $field:ident $variant:ident ($pol:ident), $( $rest:tt )* ]) => {
        crate::cut::declare::cuttable!(@enum [$( $variants )* #[doc = concat!("The `", stringify!($field), "` leaf.")] $variant,] [$( $qualified )* Field::$variant,] [$( $names )* stringify!($field),] [ $( $rest )* ]);
    };
    (@enum [$( $variants:tt )*] [$( $qualified:tt )*] [$( $names:tt )*] [ $field:ident $variant:ident (and_if_positive($earlier:ident)), $( $rest:tt )* ]) => {
        crate::cut::declare::cuttable!(@enum [$( $variants )* #[doc = concat!("The `", stringify!($field), "` leaf.")] $variant,] [$( $qualified )* Field::$variant,] [$( $names )* stringify!($field),] [ $( $rest )* ]);
    };
    (@enum [$( $variants:tt )*] [$( $qualified:tt )*] [$( $names:tt )*] [ $field:ident $variant:ident (part { $( $(#[$lm:meta])* $lf:ident $lb:tt as $lv:ident : $lt:ty ),* $(,)? }), $( $rest:tt )* ]) => {
        crate::cut::declare::cuttable!(@enum [$( $variants )* $( #[doc = concat!("The `", stringify!($field), ".", stringify!($lf), "` leaf.")] $lv, )*] [$( $qualified )* $( Field::$lv, )*] [$( $names )* $( concat!(stringify!($field), ".", stringify!($lf)), )*] [ $( $rest )* ]);
    };
    (@enum [$( $variants:tt )*] [$( $qualified:tt )*] [$( $names:tt )*] []) => {
        /// One leaf of a capability set: a field, or a field of one of its parts, named by its path.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
        #[serde(into = "&'static str")]
        pub enum Field {
            $( $variants )*
        }

        const FIELD_VARIANTS: &[Field] = &[ $( $qualified )* ];

        const FIELD_NAMES: &[&str] = &[ $( $names )* ];
    };

    // `meet`: the most that both allow.
    (@cut $s:ident $p:ident $field:ident (meet) $ty:ty) => {
        let $field = <$ty as crate::cut::policies::Meet>::meet(&$s.$field, &$p.$field);
    };
    (@within $s:ident $p:ident $field:ident (meet) $ty:ty) => {
        <$ty as crate::cut::policies::Meet>::within(&$s.$field, &$p.$field)
    };
    (@partof $s:ident $p:ident $field:ident (meet) $ty:ty) => {
        <$ty as crate::cut::policies::Meet>::is_part_of(&$s.$field, &$p.$field)
    };
    (@leaf $s:ident $o:ident $f:ident $a:ident $field:ident $variant:ident (meet) $ty:ty) => {
        if $a.is_none() && $f == Field::$variant {
            $a = Some(!<$ty as crate::cut::policies::Meet>::is_part_of(&$s.$field, &$o.$field));
        }
    };

    // `rules`: a child never gains an allow its parent does not have.
    (@cut $s:ident $p:ident $field:ident (rules) $ty:ty) => {
        let $field = <$ty as crate::cut::policies::RulesCut>::meet(&$s.$field, &$p.$field);
    };
    (@within $s:ident $p:ident $field:ident (rules) $ty:ty) => {
        <$ty as crate::cut::policies::RulesCut>::within(&$s.$field, &$p.$field)
    };
    (@partof $s:ident $p:ident $field:ident (rules) $ty:ty) => {
        <$ty as crate::cut::policies::RulesCut>::is_part_of(&$s.$field, &$p.$field)
    };
    (@leaf $s:ident $o:ident $f:ident $a:ident $field:ident $variant:ident (rules) $ty:ty) => {
        if $a.is_none() && $f == Field::$variant {
            $a = Some(!<$ty as crate::cut::policies::RulesCut>::is_part_of(&$s.$field, &$o.$field));
        }
    };

    // `roots`: a path is allowed only if both sets allow it.
    (@cut $s:ident $p:ident $field:ident (roots) $ty:ty) => {
        let $field = <$ty as crate::cut::policies::RootsCut>::meet(&$s.$field, &$p.$field);
    };
    (@within $s:ident $p:ident $field:ident (roots) $ty:ty) => {
        <$ty as crate::cut::policies::RootsCut>::within(&$s.$field, &$p.$field)
    };
    (@partof $s:ident $p:ident $field:ident (roots) $ty:ty) => {
        <$ty as crate::cut::policies::RootsCut>::is_part_of(&$s.$field, &$p.$field)
    };
    (@leaf $s:ident $o:ident $f:ident $a:ident $field:ident $variant:ident (roots) $ty:ty) => {
        if $a.is_none() && $f == Field::$variant {
            $a = Some(!<$ty as crate::cut::policies::RootsCut>::is_part_of(&$s.$field, &$o.$field));
        }
    };

    // `depth`: the smaller of what was asked for and one less than the parent's.
    (@cut $s:ident $p:ident $field:ident (depth) $ty:ty) => {
        let $field = <$ty as crate::cut::policies::DepthCut>::meet(&$s.$field, &$p.$field);
    };
    (@within $s:ident $p:ident $field:ident (depth) $ty:ty) => {
        <$ty as crate::cut::policies::DepthCut>::within(&$s.$field, &$p.$field)
    };
    (@partof $s:ident $p:ident $field:ident (depth) $ty:ty) => {
        <$ty as crate::cut::policies::DepthCut>::is_part_of(&$s.$field, &$p.$field)
    };
    (@leaf $s:ident $o:ident $f:ident $a:ident $field:ident $variant:ident (depth) $ty:ty) => {
        if $a.is_none() && $f == Field::$variant {
            $a = Some(!<$ty as crate::cut::policies::DepthCut>::is_part_of(&$s.$field, &$o.$field));
        }
    };

    // A simple policy is neither a switch nor a part: nothing for the chain, no impl to generate.
    (@chain $s:ident $o:ident $f:ident $a:ident $field:ident ($pol:ident) $ty:ty) => {};
    (@part $field:ident ($pol:ident) $ty:ty) => {};

    // `and_if_positive(earlier)`: a switch that also needs the earlier field's cut to be above zero.
    (@cut $s:ident $p:ident $field:ident (and_if_positive($earlier:ident)) $ty:ty) => {
        let $field = <$ty as crate::cut::policies::MayCut>::meet(&$s.$field, &$p.$field, &$earlier);
    };
    (@within $s:ident $p:ident $field:ident (and_if_positive($earlier:ident)) $ty:ty) => {
        <$ty as crate::cut::policies::MayCut>::within(&$s.$field, &$p.$field, &$s.$earlier)
    };
    (@partof $s:ident $p:ident $field:ident (and_if_positive($earlier:ident)) $ty:ty) => {
        <$ty as crate::cut::policies::MayCut>::is_part_of(&$s.$field, &$p.$field, &$s.$earlier)
    };
    (@leaf $s:ident $o:ident $f:ident $a:ident $field:ident $variant:ident (and_if_positive($earlier:ident)) $ty:ty) => {
        if $a.is_none() && $f == Field::$variant {
            $a = Some(!<$ty as crate::cut::policies::MayCut>::is_part_of(&$s.$field, &$o.$field, &$s.$earlier));
        }
    };
    (@chain $s:ident $o:ident $f:ident $a:ident $field:ident (and_if_positive($earlier:ident)) $ty:ty) => {};
    (@part $field:ident (and_if_positive($earlier:ident)) $ty:ty) => {};

    // `part { leaves }`: a nested struct, cut by its own leaves and reported by them.
    (@cut $s:ident $p:ident $field:ident (part { $( $(#[$lm:meta])* $lf:ident $lb:tt as $lv:ident : $lt:ty ),* $(,)? }) $ty:ty) => {
        let $field = <$ty as Cuttable>::cut_from(&$s.$field, &$p.$field);
    };
    (@within $s:ident $p:ident $field:ident (part { $( $(#[$lm:meta])* $lf:ident $lb:tt as $lv:ident : $lt:ty ),* $(,)? }) $ty:ty) => {
        <$ty as Cuttable>::is_within(&$s.$field, &$p.$field)
    };
    (@partof $s:ident $p:ident $field:ident (part { $( $(#[$lm:meta])* $lf:ident $lb:tt as $lv:ident : $lt:ty ),* $(,)? }) $ty:ty) => {
        <$ty as Cuttable>::is_part_of(&$s.$field, &$p.$field)
    };
    (@leaf $s:ident $o:ident $f:ident $a:ident $field:ident $variant:ident (part { $( $(#[$lm:meta])* $lf:ident $lb:tt as $lv:ident : $lt:ty ),* $(,)? }) $ty:ty) => {};
    (@chain $s:ident $o:ident $f:ident $a:ident $field:ident (part { $( $(#[$lm:meta])* $lf:ident $lb:tt as $lv:ident : $lt:ty ),* $(,)? }) $ty:ty) => {
        if $a.is_none() {
            $a = <$ty as Cuttable>::narrowed_in(&$s.$field, &$o.$field, $f);
        }
    };
    (@part $field:ident (part { $( $(#[$lm:meta])* $lf:ident $lb:tt as $lv:ident : $lt:ty ),* $(,)? }) $ty:ty) => {
        impl Cuttable for $ty {
            fn cut_from(&self, parent: &Self) -> Self {
                $( crate::cut::declare::cuttable!(@cut self parent $lf $lb $lt); )*
                Self { $( $lf ),* }
            }

            fn is_within(&self, parent: &Self) -> bool {
                true $( && crate::cut::declare::cuttable!(@within self parent $lf $lb $lt) )*
            }

            fn is_part_of(&self, grant: &Self) -> bool {
                true $( && crate::cut::declare::cuttable!(@partof self grant $lf $lb $lt) )*
            }

            fn narrowed_in(&self, other: &Self, field: Field) -> Option<bool> {
                let mut answer: Option<bool> = None;
                $( crate::cut::declare::cuttable!(@leaf self other field answer $lf $lv $lb $lt); )*
                answer
            }
        }
    };
}

pub(crate) use cuttable;
