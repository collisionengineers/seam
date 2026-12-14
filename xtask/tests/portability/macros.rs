//! Check Rust inside known macro arguments and report opaque expansions.

use std::hash::{DefaultHasher, Hash, Hasher};

use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Expr, Macro, Pat, Path, Token};

use crate::source::{Rule, Visitor};

pub(super) fn known_derive(path: &[String]) -> bool {
    let parts: Vec<_> = path.iter().map(String::as_str).collect();
    matches!(
        parts.as_slice(),
        ["Clone"
            | "Copy"
            | "Debug"
            | "Default"
            | "Eq"
            | "Hash"
            | "Ord"
            | "PartialEq"
            | "PartialOrd"]
            | ["serde", "Deserialize" | "Serialize"]
            | ["schemars", "JsonSchema"]
            | ["thiserror", "Error"]
    )
}

pub(super) fn known_attribute(path: &Path) -> bool {
    path.get_ident().is_some_and(|ident| {
        matches!(
            ident.unraw().to_string().as_str(),
            "allow"
                | "cfg"
                | "default"
                | "deny"
                | "deprecated"
                | "doc"
                | "error"
                | "expect"
                | "forbid"
                | "from"
                | "inline"
                | "link"
                | "link_name"
                | "must_use"
                | "non_exhaustive"
                | "path"
                | "repr"
                | "schemars"
                | "serde"
                | "track_caller"
                | "warn"
        )
    })
}

pub(super) fn visit(visitor: &mut Visitor<'_>, mac: &Macro, platform: bool) {
    let paths = visitor.external(&mac.path);
    let mut opaque_call = paths.is_empty();
    for path in paths {
        let parts: Vec<_> = path.iter().map(String::as_str).collect();
        let name = match parts.as_slice() {
            [name] | ["std" | "core", name] => *name,
            ["schemars", "json_schema"] => "json_schema",
            ["serde_json", "json"] => "json",
            _ => {
                opaque_call = true;
                continue;
            }
        };
        let span = mac.path.segments[0].ident.span();
        match name {
            "include" => visitor.hit(
                Rule::CannotCheck,
                span,
                "include! inserts Rust source".into(),
            ),
            "cfg" | "stringify" | "file" | "line" | "column" | "module_path" => {}
            "matches" => {
                if let Ok(args) = syn::parse2::<Matches>(mac.tokens.clone()) {
                    visitor.visit_expr(&args.value);
                    visitor.visit_pat(&args.pattern);
                    if let Some(guard) = args.guard {
                        visitor.visit_expr(&guard);
                    }
                } else {
                    opaque_call = true;
                }
            }
            "thread_local" => {
                if let Ok(file) = syn::parse2::<syn::File>(mac.tokens.clone()) {
                    visitor.visit_file(&file);
                } else {
                    opaque_call = true;
                }
            }
            "vec" => {
                let group =
                    proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, mac.tokens.clone());
                if let Ok(expr) = syn::parse2::<Expr>(proc_macro2::TokenTree::Group(group).into()) {
                    visitor.visit_expr(&expr);
                } else {
                    opaque_call = true;
                }
            }
            "print" | "println" | "eprint" | "eprintln" | "dbg" => {
                if !platform {
                    let io = if name.starts_with('e') || name == "dbg" {
                        "stderr"
                    } else {
                        "stdout"
                    };
                    visitor.hit(Rule::Os, span, format!("std::io::{io}"));
                }
                opaque_call |= !expressions(visitor, mac);
            }
            "assert" | "assert_eq" | "assert_ne" | "debug_assert" | "debug_assert_eq"
            | "debug_assert_ne" | "concat" | "env" | "option_env" | "format" | "format_args"
            | "include_bytes" | "include_str" | "json" | "json_schema" | "panic" | "todo"
            | "unimplemented" | "unreachable" | "write" | "writeln" => {
                opaque_call |= !expressions(visitor, mac);
            }
            _ => opaque_call = true,
        }
    }
    if opaque_call {
        // Parsed expressions can still give a more specific diagnostic alongside the
        // error for the opaque expansion. They do not certify its output.
        expressions(visitor, mac);
        let name = mac.path.segments.last().map_or_else(
            || "unknown".into(),
            |segment| segment.ident.unraw().to_string(),
        );
        opaque(visitor, mac, "invocation", &name);
    }
}

fn expressions(visitor: &mut Visitor<'_>, mac: &Macro) -> bool {
    if let Ok(args) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
        for arg in args {
            visitor.visit_expr(&arg);
        }
        true
    } else {
        false
    }
}

struct Matches {
    value: Expr,
    pattern: Pat,
    guard: Option<Expr>,
}

impl Parse for Matches {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let value = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern = Pat::parse_multi_with_leading_vert(input)?;
        let guard = if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        Ok(Self {
            value,
            pattern,
            guard,
        })
    }
}

pub(super) fn opaque(visitor: &mut Visitor<'_>, mac: &Macro, kind: &str, name: &str) {
    // The pinned toolchain's token printer and hasher bind a review exception to
    // this syntax, including punctuation and nested groups, independent of line numbers.
    let mut hash = DefaultHasher::new();
    name.hash(&mut hash);
    mac.path.leading_colon.is_some().hash(&mut hash);
    for part in &mac.path.segments {
        part.ident.to_string().hash(&mut hash);
    }
    mac.tokens.to_string().hash(&mut hash);
    visitor.hit(
        Rule::CannotCheck,
        mac.path.segments[0].ident.span(),
        format!("macro::{kind}::{name}::{:016x}", hash.finish()),
    );
}
