//! Check Rust inside known macro arguments and report opaque expansions.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Expr, Lit, Macro, Meta, Pat, Token};

use crate::names::Target;
use crate::source::{Rule, Visitor};

pub(super) fn known_derive(path: &[String]) -> bool {
    let (Some(root), Some(name)) = (path.first(), path.last()) else {
        return false;
    };
    if path.len() > 1 && !matches!(root.as_str(), "std" | "core") {
        return false;
    }
    matches!(
        name.as_str(),
        "Clone" | "Copy" | "Debug" | "Default" | "Eq" | "Hash" | "Ord" | "PartialEq" | "PartialOrd"
    )
}

const DEPENDENCY_MACROS: &[(&str, &str)] = &[
    ("serde", "Deserialize"),
    ("serde", "Serialize"),
    ("serde_json", "json"),
    ("schemars", "JsonSchema"),
    ("schemars", "json_schema"),
    ("thiserror", "Error"),
    ("tokio", "main"),
    ("tokio", "test"),
];

pub(super) fn known_dependency_macro(path: &[String]) -> bool {
    let [dependency, name] = path else {
        return false;
    };
    DEPENDENCY_MACROS.contains(&(dependency.as_str(), name.as_str()))
}

pub(super) fn known_template_derive(visitor: &Visitor<'_>, path: &[String]) -> bool {
    let [name] = path else { return false };
    DEPENDENCY_MACROS.iter().any(|(dependency, allowed)| {
        name == allowed && visitor.dependency_path(&[(*dependency).to_owned()])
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
        if visitor.workspace_path(&path) || known_dependency_macro(&path) {
            tokens(visitor, mac.tokens.clone());
            continue;
        }
        let parts: Vec<_> = path.iter().map(String::as_str).collect();
        let name = match parts.as_slice() {
            [name] | ["std" | "core", name] => *name,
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
            _ if visitor.declares_macro(name) => tokens(visitor, mac.tokens.clone()),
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
    scan_tokens(visitor, stream, true, false);
}

pub(super) fn attribute_tokens(visitor: &mut Visitor<'_>, stream: TokenStream, in_macro: bool) {
    scan_tokens(visitor, stream, in_macro, true);
}

fn scan_tokens(visitor: &mut Visitor<'_>, stream: TokenStream, in_macro: bool, in_attribute: bool) {
    let trees: Vec<_> = stream.into_iter().collect();
    let mut index = 0;
    while let Some(tree) = trees.get(index) {
        let start = index;
        index += 1;
        match tree {
            TokenTree::Group(group) => scan_tokens(visitor, group.stream(), in_macro, in_attribute),
            TokenTree::Literal(_) => {
                if let Ok(literal) = syn::parse2::<Lit>(tree.clone().into()) {
                    visitor.visit_lit(&literal);
                }
            }
            TokenTree::Ident(ident) => {
                let first = ident.unraw().to_string();
                if start > 0 && punct(trees.get(start - 1), '$') && first != "crate" {
                    continue;
                }
                if first == "use" && !in_attribute {
                    if let Some(end) = trees[index..]
                        .iter()
                        .position(|tree| punct(Some(tree), ';'))
                    {
                        index += end + 1;
                        let start = import_start(&trees, start);
                        let tokens = without_macro_crate_marker(&trees[start..index]);
                        if let Ok(item) = syn::parse2::<syn::ItemUse>(tokens) {
                            visitor.visit_item_use(&item);
                            continue;
                        }
                    }
                    visitor.hit(Rule::CannotCheck, ident.span(), "macro use tree".into());
                    continue;
                }
                if !in_attribute
                    && (first == "mod"
                        || (first == "extern"
                            && matches!(trees.get(index), Some(TokenTree::Ident(ident)) if ident == "crate")))
                {
                    visitor.hit(
                        Rule::CannotCheck,
                        ident.span(),
                        format!("macro {first} declaration"),
                    );
                }
                if in_macro
                    && visitor.portable()
                    && first == "extern"
                    && trees.get(index).is_some_and(|token| {
                        matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace)
                            || (matches!(token, TokenTree::Literal(_))
                                && syn::parse2::<syn::LitStr>(token.clone().into()).is_ok())
                    })
                {
                    visitor.hit(Rule::Os, ident.span(), "extern-block".into());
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
            TokenTree::Punct(mark) if mark.as_char() == '#' => {
                let bracket = index + usize::from(punct(trees.get(index), '!'));
                if let Some(TokenTree::Group(group)) = trees.get(bracket)
                    && group.delimiter() == Delimiter::Bracket
                    && let Ok(meta) = syn::parse2::<Meta>(group.stream())
                {
                    visitor.attribute(&meta, in_macro);
                    index = bracket + 1;
                }
            }
            TokenTree::Punct(_) => {}
        }
    }
}

fn without_macro_crate_marker(trees: &[TokenTree]) -> TokenStream {
    let mut trees = trees.iter().peekable();
    let mut tokens = TokenStream::new();
    while let Some(token) = trees.next() {
        if !punct(Some(token), '$')
            || !matches!(trees.peek(), Some(TokenTree::Ident(ident)) if ident == "crate")
        {
            tokens.extend([token.clone()]);
        }
    }
    tokens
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
