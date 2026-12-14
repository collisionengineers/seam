//! Resolve Rust paths against every binding that can be selected by a cfg.

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::{Expr, Item, Pat, Stmt, Type, UseTree};

pub(super) type Module = Vec<String>;
pub(super) type Dependencies = BTreeMap<String, BTreeSet<String>>;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Name {
    parts: Vec<String>,
    absolute: bool,
}

impl Name {
    pub fn new(parts: &[String], absolute: bool) -> Self {
        Self {
            parts: parts.to_vec(),
            absolute,
        }
    }

    pub fn path(path: &syn::Path) -> Self {
        Self {
            parts: path
                .segments
                .iter()
                .map(|seg| seg.ident.unraw().to_string())
                .collect(),
            absolute: path.leading_colon.is_some(),
        }
    }

    pub fn same_bare_name(&self, resolved: &[String]) -> bool {
        !self.absolute && self.parts.len() == 1 && self.parts == resolved
    }
}

#[derive(Default)]
pub(super) struct Scope {
    aliases: BTreeMap<String, BTreeSet<Name>>,
    pub values: BTreeMap<String, Vec<Program>>,
}

pub(super) enum Program {
    Literal(String),
    Name(Name),
}

impl Scope {
    pub fn collect<'a>(items: impl Iterator<Item = &'a Item>) -> Self {
        let mut scope = Self::default();
        for item in items.filter(|item| !super::source::test_only(super::source::attrs(item))) {
            match item {
                Item::Use(item) => {
                    use_paths(&item.tree, &mut Vec::new(), &mut |path, alias, _| {
                        if let Some(alias) = alias {
                            scope.alias(alias, Name::new(path, item.leading_colon.is_some()));
                        }
                    });
                }
                Item::ExternCrate(item) => {
                    if let Some((_, alias)) = &item.rename {
                        scope.alias(
                            alias.unraw().to_string(),
                            Name::new(&[item.ident.unraw().to_string()], true),
                        );
                    }
                }
                Item::Type(item) => {
                    if let Type::Path(path) = item.ty.as_ref()
                        && path.qself.is_none()
                    {
                        scope.alias(item.ident.unraw().to_string(), Name::path(&path.path));
                    }
                }
                Item::Const(item) => scope.program(item.ident.unraw().to_string(), &item.expr),
                Item::Static(item) => scope.program(item.ident.unraw().to_string(), &item.expr),
                _ => {}
            }
        }
        scope
    }

    pub fn block(block: &syn::Block) -> Self {
        let mut scope = Self::collect(block.stmts.iter().filter_map(|stmt| match stmt {
            Stmt::Item(item) => Some(item),
            _ => None,
        }));
        for stmt in &block.stmts {
            if let Stmt::Local(local) = stmt
                && !super::source::test_only(&local.attrs)
                && let Some(init) = &local.init
            {
                let pat = match &local.pat {
                    Pat::Type(pat) => pat.pat.as_ref(),
                    pat => pat,
                };
                if let Pat::Ident(pat) = pat {
                    scope.program(pat.ident.unraw().to_string(), &init.expr);
                }
            }
            if let Stmt::Expr(Expr::Assign(assignment), _) = stmt
                && let Expr::Path(path) = assignment.left.as_ref()
                && let Some(ident) = path.path.get_ident()
            {
                scope.program(ident.unraw().to_string(), &assignment.right);
            }
        }
        scope
    }

    fn alias(&mut self, alias: String, name: Name) {
        if name.parts != [alias.as_str()] || name.absolute {
            self.aliases.entry(alias).or_default().insert(name);
        }
    }

    fn program(&mut self, name: String, expression: &Expr) {
        match expression {
            Expr::Lit(lit) if let syn::Lit::Str(value) = &lit.lit => {
                self.values
                    .entry(name)
                    .or_default()
                    .push(Program::Literal(value.value()));
            }
            Expr::Path(path) if path.qself.is_none() => {
                self.values
                    .entry(name)
                    .or_default()
                    .push(Program::Name(Name::path(&path.path)));
            }
            Expr::Paren(expr) => self.program(name, &expr.expr),
            Expr::Group(expr) => self.program(name, &expr.expr),
            Expr::Reference(expr) => self.program(name, &expr.expr),
            _ => {}
        }
    }

    pub fn merge(&mut self, other: Self) {
        for (name, aliases) in other.aliases {
            self.aliases.entry(name).or_default().extend(aliases);
        }
        for (name, values) in other.values {
            self.values.entry(name).or_default().extend(values);
        }
    }
}

pub(super) type Index = BTreeMap<Module, Scope>;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Target {
    Module(Module),
    Local(Module, String),
    External(Vec<String>),
}

pub(super) struct Resolver<'a> {
    pub index: &'a Index,
    pub dependencies: &'a Dependencies,
}

impl Resolver<'_> {
    pub fn resolve(&self, name: &Name, module: &[String], blocks: &[Scope]) -> BTreeSet<Target> {
        self.path(name, module, blocks, &mut BTreeSet::new())
    }

    fn path(
        &self,
        name: &Name,
        module: &[String],
        blocks: &[Scope],
        seen: &mut BTreeSet<(Module, String, usize)>,
    ) -> BTreeSet<Target> {
        if name.absolute {
            return self.external(&name.parts);
        }
        let mut parts = name.parts.as_slice();
        let namespace = match parts {
            [first, tail @ ..] if first == "crate" => {
                parts = tail;
                Some(&[][..])
            }
            [first, tail @ ..] if first == "self" => {
                parts = tail;
                Some(module)
            }
            [first, ..] if first == "super" => {
                let count = parts.iter().take_while(|part| *part == "super").count();
                parts = &parts[count..];
                Some(&module[..module.len().saturating_sub(count)])
            }
            _ => None,
        };
        if let Some(namespace) = namespace {
            self.local(parts, namespace, &[], seen)
        } else {
            let mut result = self.local(parts, module, blocks, seen);
            if parts.first().is_some_and(|first| {
                result.is_empty()
                    || matches!(first.as_str(), "std" | "core" | "alloc")
                    || self.dependencies.contains_key(first)
            }) {
                result.extend(self.external(parts));
            }
            result
        }
    }

    fn local(
        &self,
        parts: &[String],
        module: &[String],
        blocks: &[Scope],
        seen: &mut BTreeSet<(Module, String, usize)>,
    ) -> BTreeSet<Target> {
        let [first, tail @ ..] = parts else {
            return BTreeSet::from([Target::Module(module.to_vec())]);
        };
        let mut result = BTreeSet::new();
        let mut child = module.to_vec();
        child.push(first.clone());
        if self.index.contains_key(&child) {
            result.extend(self.local(tail, &child, &[], seen));
        }

        let scopes = self
            .index
            .get(module)
            .into_iter()
            .map(|scope| (0, scope))
            .chain(
                blocks
                    .iter()
                    .enumerate()
                    .map(|(index, scope)| (index + 1, scope)),
            );
        for (level, scope) in scopes {
            if tail.is_empty() && scope.values.contains_key(first) {
                result.insert(Target::Local(module.to_vec(), first.clone()));
            }
            if let Some(aliases) = scope.aliases.get(first) {
                let key = (module.to_vec(), first.clone(), level);
                if !seen.insert(key.clone()) {
                    continue;
                }
                for alias in aliases {
                    let context = if level == 0 { &[] } else { &blocks[..level] };
                    for target in self.path(alias, module, context, seen) {
                        match target {
                            Target::Module(module) if !tail.is_empty() => {
                                result.extend(self.local(tail, &module, &[], seen));
                            }
                            Target::External(mut path) => {
                                path.extend_from_slice(tail);
                                result.insert(Target::External(path));
                            }
                            target => {
                                result.insert(target);
                            }
                        }
                    }
                }
                seen.remove(&key);
            }
        }
        result
    }

    fn external(&self, parts: &[String]) -> BTreeSet<Target> {
        let Some((first, tail)) = parts.split_first() else {
            return BTreeSet::new();
        };
        let crates = self.dependencies.get(first);
        let mut targets = BTreeSet::new();
        for name in crates.into_iter().flatten() {
            let mut path = vec![name.clone()];
            path.extend_from_slice(tail);
            targets.insert(Target::External(path));
        }
        if crates.is_none() || matches!(first.as_str(), "std" | "core" | "alloc") {
            targets.insert(Target::External(parts.to_vec()));
        }
        targets
    }
}

pub(super) fn use_paths(
    tree: &UseTree,
    prefix: &mut Vec<String>,
    each: &mut impl FnMut(&[String], Option<String>, Span),
) {
    match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.unraw().to_string());
            use_paths(&path.tree, prefix, each);
            prefix.pop();
        }
        UseTree::Group(group) => {
            for tree in &group.items {
                use_paths(tree, prefix, each);
            }
        }
        UseTree::Glob(glob) => {
            prefix.push("*".to_owned());
            each(prefix, None, glob.star_token.span);
            prefix.pop();
        }
        UseTree::Name(name) => use_leaf(&name.ident, &name.ident, prefix, each),
        UseTree::Rename(rename) => use_leaf(&rename.ident, &rename.rename, prefix, each),
    }
}

fn use_leaf(
    ident: &syn::Ident,
    binding: &syn::Ident,
    prefix: &mut Vec<String>,
    each: &mut impl FnMut(&[String], Option<String>, Span),
) {
    let grouped_self = *ident == "self" && !prefix.is_empty();
    if !grouped_self {
        prefix.push(ident.unraw().to_string());
    }
    let bound = if *binding == "self" {
        prefix.last().cloned()
    } else {
        Some(binding.unraw().to_string())
    };
    each(prefix, bound, ident.span());
    if !grouped_self {
        prefix.pop();
    }
}
