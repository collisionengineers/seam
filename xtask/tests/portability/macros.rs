//! Check Rust inside known macro arguments and report opaque expansions.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Expr, Macro, Pat, Path, Token};

use crate::names::Target;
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
                | "expect"
                | "forbid"
                | "from"
                | "inline"
                | "link"
                | "must_use"
                | "non_exhaustive"
                | "repr"
                | "track_caller"
                | "warn"
        )
    })
}

pub(super) fn visit(visitor: &mut Visitor<'_>, mac: &Macro, platform: bool, token_only: bool) {
    let targets = visitor.macro_targets(&mac.path);
    let span = mac.bang_token.span;
    let name = mac
        .path
        .segments
        .last()
        .map(|segment| segment.ident.unraw().to_string());
    let name = name.as_deref().unwrap_or("unknown");
    let mut unknown = std::collections::BTreeSet::new();
    let mut unresolved = targets.is_empty();
    let mut unreadable = false;
    if name == "include" {
        visitor.hit(
            Rule::CannotCheck,
            span,
            "include! inserts Rust source".into(),
        );
        return;
    }
    for target in targets {
        let Target::External(path) = target else {
            if target == Target::Macro {
                tokens(visitor, mac.tokens.clone());
            } else {
                unresolved = true;
            }
            continue;
        };
        let parts: Vec<_> = path.iter().map(String::as_str).collect();
        let name = match parts.as_slice() {
            [name] | ["std" | "core", name] => *name,
            ["schemars", "json_schema"] | ["serde_json", "json"] => {
                tokens(visitor, mac.tokens.clone());
                continue;
            }
            _ => {
                unknown.insert(path.last().cloned().unwrap_or_else(|| name.to_owned()));
                continue;
            }
        };
        match name {
            "include" => visitor.hit(
                Rule::CannotCheck,
                span,
                "include! inserts Rust source".into(),
            ),
            "cfg" | "stringify" | "file" | "line" | "column" | "module_path" => {
                tokens(visitor, mac.tokens.clone());
            }
            "matches" => {
                if token_only {
                    tokens(visitor, mac.tokens.clone());
                } else if let Ok(args) = syn::parse2::<Matches>(mac.tokens.clone()) {
                    visitor.visit_expr(&args.value);
                    visitor.visit_pat(&args.pattern);
                    if let Some(guard) = args.guard {
                        visitor.visit_expr(&guard);
                    }
                } else {
                    unreadable = true;
                }
            }
            "thread_local" => {
                if token_only {
                    tokens(visitor, mac.tokens.clone());
                } else if let Ok(file) = syn::parse2::<syn::File>(mac.tokens.clone()) {
                    visitor.visit_file(&file);
                } else {
                    unreadable = true;
                }
            }
            "vec" => {
                let group = proc_macro2::Group::new(Delimiter::Bracket, mac.tokens.clone());
                if token_only {
                    tokens(visitor, mac.tokens.clone());
                } else if let Ok(expr) = syn::parse2::<Expr>(TokenTree::Group(group).into()) {
                    visitor.visit_expr(&expr);
                } else {
                    unreadable = true;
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
                unreadable |= !arguments(visitor, mac, token_only);
            }
            "assert" | "assert_eq" | "assert_ne" | "debug_assert" | "debug_assert_eq"
            | "debug_assert_ne" | "concat" | "env" | "option_env" | "format" | "format_args"
            | "include_bytes" | "include_str" | "panic" | "todo" | "unimplemented"
            | "unreachable" | "write" | "writeln" => {
                unreadable |= !arguments(visitor, mac, token_only);
            }
            _ if parts.len() > 1 => {
                unknown.insert(name.to_owned());
            }
            _ => unresolved = true,
        }
    }
    if unresolved || !unknown.is_empty() || unreadable {
        if token_only || !expressions(visitor, mac) {
            tokens(visitor, mac.tokens.clone());
        }
        for name in unknown {
            visitor.hit(Rule::CannotCheck, span, format!("macro::{name}"));
        }
        if unresolved {
            visitor.hit(Rule::CannotCheck, span, format!("unresolved macro {name}!"));
        }
        if unreadable {
            visitor.hit(
                Rule::CannotCheck,
                span,
                format!("unreadable arguments to {name}!"),
            );
        }
    }
}

fn arguments(visitor: &mut Visitor<'_>, mac: &Macro, token_only: bool) -> bool {
    if token_only {
        tokens(visitor, mac.tokens.clone());
        true
    } else {
        expressions(visitor, mac)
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

/// Read spelled paths, imports, and literals without expanding a token tree.
pub(super) fn tokens(visitor: &mut Visitor<'_>, stream: TokenStream) {
    let trees: Vec<_> = stream.into_iter().collect();
    let mut index = 0;
    while let Some(tree) = trees.get(index) {
        let start = index;
        index += 1;
        match tree {
            TokenTree::Group(group) => tokens(visitor, group.stream()),
            TokenTree::Literal(_) => {
                if let Ok(literal) = syn::parse2::<syn::LitStr>(tree.clone().into()) {
                    visitor.visit_lit_str(&literal);
                }
            }
            TokenTree::Ident(ident) => {
                let first = ident.unraw().to_string();
                if start > 0 && punct(trees.get(start - 1), '$') && first != "crate" {
                    continue;
                }
                if first == "use" {
                    if let Some(end) = trees[index..]
                        .iter()
                        .position(|tree| punct(Some(tree), ';'))
                    {
                        index += end + 1;
                        let start = import_start(&trees, start);
                        let tokens = trees[start..index].iter().cloned().collect();
                        if let Ok(item) = syn::parse2::<syn::ItemUse>(tokens) {
                            visitor.visit_item_use(&item);
                            continue;
                        }
                    }
                    visitor.hit(Rule::CannotCheck, ident.span(), "macro use tree".into());
                    continue;
                }
                if first == "mod"
                    || (first == "extern"
                        && matches!(trees.get(index), Some(TokenTree::Ident(ident)) if ident == "crate"))
                {
                    visitor.hit(
                        Rule::CannotCheck,
                        ident.span(),
                        format!("macro {first} declaration"),
                    );
                }

                let absolute = start >= 2 && path_separator(&trees, start - 2);
                let mut parts = vec![first];
                while path_separator(&trees, index)
                    && let Some(TokenTree::Ident(part)) = trees.get(index + 2)
                {
                    parts.push(part.unraw().to_string());
                    index += 3;
                }
                if punct(trees.get(index), '!')
                    && matches!(trees.get(index + 1), Some(TokenTree::Group(group)) if group.delimiter() != Delimiter::None)
                {
                    let path_start = if absolute { start - 2 } else { start };
                    let call = trees[path_start..index + 2].iter().cloned().collect();
                    if let Ok(mac) = syn::parse2::<Macro>(call) {
                        visitor.token_macro(&mac);
                        index += 2;
                        continue;
                    }
                }
                visitor.token_path(&parts, absolute, ident.span());
            }
            TokenTree::Punct(_) => {}
        }
    }
}

fn punct(tree: Option<&TokenTree>, expected: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(punct)) if punct.as_char() == expected)
}

fn import_start(trees: &[TokenTree], start: usize) -> usize {
    let mut visibility = start;
    if start > 0
        && matches!(&trees[start - 1], TokenTree::Group(group) if group.delimiter() == Delimiter::Parenthesis)
    {
        visibility -= 1;
    }
    if visibility > 0 && matches!(&trees[visibility - 1], TokenTree::Ident(ident) if ident == "pub")
    {
        visibility - 1
    } else {
        start
    }
}

fn path_separator(trees: &[TokenTree], index: usize) -> bool {
    matches!(trees.get(index), Some(TokenTree::Punct(punct))
        if punct.as_char() == ':' && punct.spacing() == Spacing::Joint)
        && punct(trees.get(index + 1), ':')
}
