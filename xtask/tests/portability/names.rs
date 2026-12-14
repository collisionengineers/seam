//! Resolve Rust paths against every binding that can be selected by a cfg.

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::{Item, Stmt, Type, UseTree};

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

    pub fn last(&self) -> Option<&str> {
        self.parts.last().map(String::as_str)
    }
}

#[derive(Default)]
pub(super) struct Scope {
    aliases: BTreeMap<String, BTreeSet<Name>>,
    globs: BTreeSet<Name>,
    functions: BTreeSet<String>,
    pub macros: BTreeSet<String>,
}

impl Scope {
    pub fn collect<'a>(items: impl Iterator<Item = &'a Item>) -> Self {
        let mut scope = Self::default();
        for item in items.filter(|item| !super::source::cfg_test_only(super::source::attrs(item))) {
            match item {
                Item::Use(item) => {
                    use_paths(&item.tree, &mut Vec::new(), &mut |path, alias, _| {
                        if let Some(alias) = alias {
                            scope.alias(alias, Name::new(path, item.leading_colon.is_some()));
                        } else if let Some((_, prefix)) = path.split_last() {
                            scope
                                .globs
                                .insert(Name::new(prefix, item.leading_colon.is_some()));
                        }
                    });
                }
                Item::Fn(item) => {
                    scope.functions.insert(item.sig.ident.unraw().to_string());
                }
                Item::Type(item) => {
                    if let Type::Path(path) = ungroup(&item.ty)
                        && path.qself.is_none()
                    {
                        scope.alias(item.ident.unraw().to_string(), Name::path(&path.path));
                    }
                }
                Item::Macro(item) if item.mac.path.is_ident("macro_rules") => {
                    if let Some(ident) = &item.ident {
                        scope.macros.insert(ident.unraw().to_string());
                    }
                }
                _ => {}
            }
        }
        scope
    }

    pub fn block(block: &syn::Block) -> Self {
        Self::collect(block.stmts.iter().filter_map(|stmt| match stmt {
            Stmt::Item(item) => Some(item),
            _ => None,
        }))
    }

    pub fn has_alias(&self, name: &str) -> bool {
        self.aliases.contains_key(name)
    }

    fn alias(&mut self, alias: String, name: Name) {
        if name.parts != [alias.as_str()] || name.absolute {
            self.aliases.entry(alias).or_default().insert(name);
        }
    }

    pub fn merge(&mut self, other: Self) {
        for (name, aliases) in other.aliases {
            self.aliases.entry(name).or_default().extend(aliases);
        }
        self.globs.extend(other.globs);
        self.functions.extend(other.functions);
        self.macros.extend(other.macros);
    }
}

pub(super) type Index = BTreeMap<Module, Scope>;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Target {
    Module(Module),
    Macro,
    External(Vec<String>),
}

pub(super) struct Resolver<'a> {
    pub index: &'a Index,
    pub dependencies: &'a Dependencies,
}

pub(super) fn ffi_crate(name: &str) -> bool {
    matches!(name, "libc" | "nix" | "rustix" | "linux_raw_sys")
}

impl Resolver<'_> {
    pub fn resolve(&self, name: &Name, module: &[String], blocks: &[Scope]) -> BTreeSet<Target> {
        self.path(name, module, blocks, &mut BTreeSet::new())
    }

    /// Globs are refused independently. Recognize restricted FFI names reached
    /// through them without expanding the imports of arbitrary dependencies.
    pub fn ffi_globs(
        &self,
        name: &str,
        module: &[String],
        blocks: &[Scope],
    ) -> BTreeSet<Vec<String>> {
        let scopes = self.scopes(module, blocks);
        if scopes
            .clone()
            .any(|(_, scope)| scope.functions.contains(name))
        {
            return BTreeSet::new();
        }
        let mut paths = BTreeSet::new();
        for (level, scope) in scopes {
            for glob in &scope.globs {
                for target in self.resolve(glob, module, &blocks[..level]) {
                    if let Target::External(mut path) = target
                        && path.first().is_some_and(|root| ffi_crate(root))
                    {
                        path.push(name.to_owned());
                        paths.insert(path);
                    }
                }
            }
        }
        paths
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

        for (level, scope) in self.scopes(module, blocks) {
            if tail.is_empty() && scope.macros.contains(first) {
                result.insert(Target::Macro);
            }
            if let Some(aliases) = scope.aliases.get(first) {
                let key = (module.to_vec(), first.clone(), level);
                if !seen.insert(key.clone()) {
                    continue;
                }
                for alias in aliases {
                    for target in self.path(alias, module, &blocks[..level], seen) {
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

    fn scopes<'a>(
        &'a self,
        module: &[String],
        blocks: &'a [Scope],
    ) -> impl Iterator<Item = (usize, &'a Scope)> + Clone {
        self.index
            .get(module)
            .into_iter()
            .map(|scope| (0, scope))
            .chain(
                blocks
                    .iter()
                    .enumerate()
                    .map(|(index, scope)| (index + 1, scope)),
            )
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

fn ungroup(mut ty: &Type) -> &Type {
    loop {
        ty = match ty {
            Type::Paren(ty) => &ty.elem,
            Type::Group(ty) => &ty.elem,
            _ => return ty,
        };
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
