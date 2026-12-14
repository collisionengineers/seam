//! Parse the Rust expressions and types carried in derive helper attributes.

use proc_macro2::{Spacing, TokenStream, TokenTree};
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Expr, Lit, LitStr, Meta, Token, Type};

use crate::source::Visitor;

pub(super) fn visit(visitor: &mut Visitor<'_>, meta: &Meta) -> bool {
    let Meta::List(list) = meta else { return false };
    if list.path.is_ident("error") {
        return error_args(visitor, list.tokens.clone());
    }
    list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
        .is_ok_and(|clauses| {
            // Keep checking the remaining clauses after an unreadable one.
            let mut understood = true;
            for clause in clauses {
                understood &= schema_clause(visitor, &clause);
            }
            understood
        })
}

fn error_args(visitor: &mut Visitor<'_>, tokens: TokenStream) -> bool {
    // thiserror permits field shorthand such as .0.display() in an argument.
    let mut normalized = TokenStream::new();
    let mut start = true;
    for token in tokens {
        if let TokenTree::Punct(punct) = &token
            && start
            && punct.as_char() == '.'
            && punct.spacing() == Spacing::Alone
        {
            normalized.extend([TokenTree::Ident(proc_macro2::Ident::new(
                "self",
                punct.span(),
            ))]);
        }
        start = matches!(&token, TokenTree::Punct(punct) if matches!(punct.as_char(), ',' | '='));
        normalized.extend([token]);
    }
    Punctuated::<Expr, Token![,]>::parse_terminated
        .parse2(normalized)
        .is_ok_and(|args| {
            for expr in args {
                visitor.visit_expr(&expr);
            }
            true
        })
}

fn schema_clause(visitor: &mut Visitor<'_>, meta: &Meta) -> bool {
    let Some(key) = meta.path().get_ident() else {
        return false;
    };
    match (key.to_string().as_str(), meta) {
        ("default" | "deny_unknown_fields" | "flatten" | "skip" | "transparent" | "untagged", Meta::Path(_)) => true,
        ("rename" | "rename_all" | "tag", Meta::NameValue(value)) => {
            if let Expr::Lit(expr) = &value.value && let Lit::Str(text) = &expr.lit {
                visitor.visit_lit_str(text);
                true
            } else {
                false
            }
        }
        ("from" | "try_from" | "into" | "remote" | "with", Meta::NameValue(value)) => {
            if let Expr::Lit(expr) = &value.value && let Lit::Str(text) = &expr.lit {
                visitor.visit_lit_str(text);
                text.parse::<Type>().is_ok_and(|ty| {
                    visitor.visit_type(&ty);
                    true
                })
            } else {
                false
            }
        }
        ("default" | "serialize_with" | "deserialize_with" | "skip_serializing_if"
            | "schema_with" | "transform", Meta::NameValue(value)) => {
            expression(visitor, &value.value)
        }
        ("extend", Meta::List(list)) => {
            list.parse_args_with(Punctuated::<Extension, Token![,]>::parse_terminated)
                .is_ok_and(|entries| {
                    for entry in entries {
                        visitor.visit_lit_str(&entry.key);
                        visitor.visit_expr(&entry.value);
                    }
                    true
                })
        }
        ("length", Meta::List(list)) => list
            .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            .is_ok_and(|bounds| bounds.iter().all(|bound| {
                matches!(bound, Meta::NameValue(value)
                    if (value.path.is_ident("min") || value.path.is_ident("max") || value.path.is_ident("equal"))
                        && matches!(&value.value, Expr::Lit(expr) if matches!(expr.lit, Lit::Int(_))))
            })),
        _ => false,
    }
}

fn expression(visitor: &mut Visitor<'_>, expr: &Expr) -> bool {
    if let Expr::Lit(literal) = expr
        && let Lit::Str(text) = &literal.lit
    {
        visitor.visit_lit_str(text);
        text.parse::<Expr>().is_ok_and(|expr| {
            visitor.visit_expr(&expr);
            true
        })
    } else {
        visitor.visit_expr(expr);
        true
    }
}

struct Extension {
    key: LitStr,
    value: Expr,
}

impl Parse for Extension {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let key = input.parse()?;
        input.parse::<Token![=]>()?;
        let value = input.parse()?;
        Ok(Self { key, value })
    }
}
