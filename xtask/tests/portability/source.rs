//! Syntactic checks of first-party Rust, including code behind platform cfgs.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, Item, Lit, Meta, Token, Visibility};

use crate::macros;
use crate::names::{
    Dependencies, Index, Module, Name, Resolver, Scope, Target, ffi_crate, use_paths,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rule {
    Os,
    NativePath,
    Fork,
    Signal,
    FixedShell,
    CannotCheck,
}

impl Rule {
    pub(super) const ALL: [Self; 6] = [
        Self::Os,
        Self::NativePath,
        Self::Fork,
        Self::Signal,
        Self::FixedShell,
        Self::CannotCheck,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Os => "os-api",
            Self::NativePath => "native-path",
            Self::Fork => "fork",
            Self::Signal => "signal",
            Self::FixedShell => "fixed-shell",
            Self::CannotCheck => "cannot-check",
        }
    }

    pub(super) fn guidance(self) -> &'static str {
        match self {
            Self::Os => "Put OS operations behind seam-sys.",
            Self::NativePath => "Use a Seam path type and convert at the platform boundary.",
            Self::Fork => "Spawn a process from a description.",
            Self::Signal => "Use a Pty or ProcessTree operation from seam-sys.",
            Self::FixedShell => "Take the shell program from a setting.",
            Self::CannotCheck => "Use source the portability scan can check.",
        }
    }
}

pub(super) struct Finding {
    pub line: usize,
    pub column: usize,
    pub rule: Rule,
    pub api: String,
}

#[derive(Default)]
pub(super) struct Scan {
    pub findings: Vec<Finding>,
    pub modules: Vec<(PathBuf, PathBuf)>,
}

pub(super) struct ModuleFile {
    pub file: PathBuf,
    pub directory: PathBuf,
    pub module: Module,
}

/// Index every possible module before resolving any path. A name can be shared by source
/// files selected by different target cfgs.
pub(super) fn index_file(
    file: &syn::File,
    source: &Path,
    directory: &Path,
    module: &Module,
    index: &mut Index,
) -> Vec<ModuleFile> {
    let mut pending = Vec::new();
    if !cfg_test_only(&file.attrs) {
        index_module(
            &file.items,
            directory,
            source.parent().unwrap_or(directory),
            module,
            index,
            &mut pending,
        );
    }
    pending
}

fn index_module(
    items: &[Item],
    directory: &Path,
    path_attr_dir: &Path,
    module: &Module,
    index: &mut Index,
    pending: &mut Vec<ModuleFile>,
) {
    index
        .entry(module.clone())
        .or_default()
        .merge(Scope::collect(items.iter()));
    for item in items {
        if let Item::Macro(item) = item
            && item.mac.path.is_ident("macro_rules")
            && let Some(ident) = &item.ident
            && !cfg_test_only(&item.attrs)
            && item.attrs.iter().any(|attr| exports_macro(&attr.meta))
        {
            index
                .entry(Vec::new())
                .or_default()
                .macros
                .insert(ident.unraw().to_string());
        }
    }
    for item in items {
        let Item::Mod(item) = item else { continue };
        if cfg_test_only(&item.attrs) {
            continue;
        }
        let name = item.ident.unraw().to_string();
        let mut child = module.clone();
        child.push(name.clone());

        let explicit = attr_string(&item.attrs, "path").map(syn::LitStr::value);
        let mut overrides = Vec::new();
        for attr in &item.attrs {
            conditional_strings(&attr.meta, "path", &mut overrides);
        }
        let implicit = explicit.is_none();
        let mut paths: Vec<_> = overrides
            .into_iter()
            .chain(explicit)
            .map(|path| path_attr_dir.join(path))
            .collect();
        let normal_dir = directory.join(&name);
        if let Some((_, items)) = &item.content {
            if implicit {
                paths.push(normal_dir);
            }
            for dir in paths {
                index_module(items, &dir, &dir, &child, index, pending);
            }
            continue;
        }
        if implicit {
            let file = directory.join(format!("{name}.rs"));
            let file = if file.exists() {
                file
            } else {
                normal_dir.join("mod.rs")
            };
            if paths.is_empty() || file.exists() {
                pending.push(ModuleFile {
                    file,
                    directory: normal_dir,
                    module: child.clone(),
                });
            }
        }
        pending.extend(paths.into_iter().map(|file| ModuleFile {
            directory: file.parent().unwrap_or(path_attr_dir).to_path_buf(),
            file,
            module: child.clone(),
        }));
    }
}

fn exports_macro(meta: &Meta) -> bool {
    if meta.path().is_ident("cfg_attr")
        && let Meta::List(list) = meta
    {
        return list
            .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            .is_ok_and(|items| items.iter().skip(1).any(exports_macro));
    }
    meta.path().is_ident("macro_export")
}

pub(super) struct Visitor<'a> {
    platform: bool,
    resolver: Resolver<'a>,
    workspace_crates: &'a BTreeSet<String>,
    module: Module,
    blocks: Vec<Scope>,
    type_alias: Option<bool>,
    attribute_strings: bool,
    in_macro: bool,
    findings: Vec<Finding>,
}

pub(super) fn scan_indexed(
    file: &syn::File,
    module: Module,
    index: &Index,
    dependencies: &Dependencies,
    workspace_crates: &BTreeSet<String>,
    platform: bool,
) -> Vec<Finding> {
    let mut visitor = Visitor {
        platform,
        resolver: Resolver {
            index,
            dependencies,
        },
        workspace_crates,
        module,
        blocks: Vec::new(),
        type_alias: None,
        attribute_strings: false,
        in_macro: false,
        findings: Vec::new(),
    };
    if !cfg_test_only(&file.attrs) {
        visitor.visit_file(file);
    }
    visitor.findings
}

#[cfg(test)]
fn scan(
    file: &syn::File,
    source: &Path,
    directory: &Path,
    dependencies: &Dependencies,
    platform: bool,
) -> Scan {
    let module = Module::new();
    let mut index = Index::new();
    let pending = index_file(file, source, directory, &module, &mut index);
    Scan {
        findings: scan_indexed(
            file,
            module,
            &index,
            dependencies,
            &BTreeSet::new(),
            platform,
        ),
        modules: pending
            .into_iter()
            .map(|child| (child.file, child.directory))
            .collect(),
    }
}
pub(super) fn attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(syn::ItemConst { attrs, .. })
        | Item::Enum(syn::ItemEnum { attrs, .. })
        | Item::ExternCrate(syn::ItemExternCrate { attrs, .. })
        | Item::Fn(syn::ItemFn { attrs, .. })
        | Item::ForeignMod(syn::ItemForeignMod { attrs, .. })
        | Item::Impl(syn::ItemImpl { attrs, .. })
        | Item::Macro(syn::ItemMacro { attrs, .. })
        | Item::Mod(syn::ItemMod { attrs, .. })
        | Item::Static(syn::ItemStatic { attrs, .. })
        | Item::Struct(syn::ItemStruct { attrs, .. })
        | Item::Trait(syn::ItemTrait { attrs, .. })
        | Item::TraitAlias(syn::ItemTraitAlias { attrs, .. })
        | Item::Type(syn::ItemType { attrs, .. })
        | Item::Union(syn::ItemUnion { attrs, .. })
        | Item::Use(syn::ItemUse { attrs, .. }) => attrs,
        _ => &[],
    }
}

pub(super) fn cfg_test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<Meta>()
                .is_ok_and(|meta| matches!(meta, Meta::Path(path) if path.is_ident("test")))
    })
}

fn item_ident(item: &Item) -> Option<&syn::Ident> {
    match item {
        Item::Const(item) => Some(&item.ident),
        Item::Enum(item) => Some(&item.ident),
        Item::Fn(item) => Some(&item.sig.ident),
        Item::Macro(item) => item.ident.as_ref(),
        Item::Mod(item) => Some(&item.ident),
        Item::Static(item) => Some(&item.ident),
        Item::Struct(item) => Some(&item.ident),
        Item::Trait(item) => Some(&item.ident),
        Item::TraitAlias(item) => Some(&item.ident),
        Item::Type(item) => Some(&item.ident),
        Item::Union(item) => Some(&item.ident),
        _ => None,
    }
}

fn attr_string<'a>(attrs: &'a [Attribute], key: &str) -> Option<&'a syn::LitStr> {
    attrs.iter().find_map(|attr| meta_string(&attr.meta, key))
}

fn meta_string<'a>(meta: &'a Meta, key: &str) -> Option<&'a syn::LitStr> {
    if let Meta::NameValue(meta) = meta
        && meta.path.is_ident(key)
        && let Expr::Lit(expr) = &meta.value
        && let Lit::Str(value) = &expr.lit
    {
        Some(value)
    } else {
        None
    }
}

fn conditional_strings(meta: &Meta, key: &str, values: &mut Vec<String>) {
    if let Meta::List(list) = meta
        && list.path.is_ident("cfg_attr")
        && let Ok(items) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
    {
        for attr in items.into_iter().skip(1) {
            if let Some(path) = meta_string(&attr, key) {
                values.push(path.value());
            } else {
                conditional_strings(&attr, key, values);
            }
        }
    }
}

impl Visitor<'_> {
    pub fn hit(&mut self, rule: Rule, span: Span, api: String) {
        let location = span.start();
        self.findings.push(Finding {
            line: location.line,
            column: location.column,
            rule,
            api,
        });
    }

    fn resolve(&self, path: &Name) -> BTreeSet<Target> {
        self.resolver.resolve(path, &self.module, &self.blocks)
    }

    pub fn external(&self, path: &syn::Path) -> Vec<Vec<String>> {
        self.resolve(&Name::path(path))
            .into_iter()
            .filter_map(|target| match target {
                Target::External(path) => Some(path),
                _ => None,
            })
            .collect()
    }

    pub fn macro_targets(&self, path: &syn::Path) -> BTreeSet<Target> {
        let targets = self.resolve(&Name::path(path));
        if let Some(ident) = path.get_ident() {
            let name = ident.unraw().to_string();
            if targets == BTreeSet::from([Target::External(vec![name.clone()])])
                && (0..self.module.len()).any(|depth| {
                    self.resolver
                        .index
                        .get(&self.module[..depth])
                        .is_some_and(|scope| scope.macros.contains(&name))
                })
            {
                return BTreeSet::from([Target::Macro]);
            }
        }
        targets
    }

    pub fn workspace_path(&self, path: &[String]) -> bool {
        path.first()
            .is_some_and(|name| self.workspace_crates.contains(name))
    }

    pub fn declares_macro(&self, name: &str) -> bool {
        self.resolver
            .index
            .values()
            .any(|scope| scope.macros.contains(name))
    }

    pub fn dependency_path(&self, path: &[String]) -> bool {
        path.first().is_some_and(|name| {
            self.resolver
                .dependencies
                .values()
                .any(|names| names.contains(name))
        })
    }

    pub fn portable(&self) -> bool {
        !self.platform
    }

    fn test_function(&self, item: &Item) -> bool {
        let Item::Fn(item) = item else { return false };
        item.attrs.iter().any(|attr| {
            let Meta::Path(path) = &attr.meta else {
                return false;
            };
            path.is_ident("test")
                || path.is_ident("bench")
                || (path.segments.len() == 2
                    && path.segments[0].ident == "tokio"
                    && path.segments[1].ident == "test"
                    && (path.leading_colon.is_some() || !self.tokio_shadowed())
                    && self.external(path) == [vec!["tokio".to_owned(), "test".to_owned()]])
        })
    }

    fn tokio_shadowed(&self) -> bool {
        let mut child = self.module.clone();
        child.push("tokio".into());
        self.resolver.index.contains_key(&child)
            || self
                .blocks
                .iter()
                .chain(self.resolver.index.get(&self.module))
                .any(|scope| scope.has_alias("tokio"))
    }

    fn reserved_binding(&mut self, name: &str, span: Span) {
        if matches!(name, "test" | "bench") {
            self.hit(
                Rule::CannotCheck,
                span,
                format!("binding reserved test attribute name {name}"),
            );
        }
    }

    pub fn token_path(&mut self, parts: &[String], absolute: bool, span: Span) {
        self.check(&Name::new(parts, absolute), span, false, true);
    }

    pub fn token_macro(&mut self, mac: &syn::Macro) {
        self.scan_macro(mac, true);
    }

    fn scan_macro(&mut self, mac: &syn::Macro, token_only: bool) {
        self.visit_path(&mac.path);
        let previous = std::mem::replace(&mut self.in_macro, true);
        macros::visit(self, mac, self.platform, token_only);
        self.in_macro = previous;
    }

    fn check(&mut self, name: &Name, span: Span, exported: bool, bare_use: bool) {
        if let Some(hook) = name.last().filter(|name| exec_hook(name)) {
            self.hit(Rule::Fork, span, hook.to_owned());
            if exported {
                self.hit(
                    Rule::CannotCheck,
                    span,
                    format!("restricted re-export {hook}"),
                );
            }
            return;
        }
        for target in self.resolve(name) {
            let Target::External(full) = target else {
                continue;
            };
            let parts: Vec<_> = full.iter().map(String::as_str).collect();
            if matches!(parts.as_slice(), ["std" | "core", "include"]) {
                self.hit(
                    Rule::CannotCheck,
                    span,
                    "include! inserts Rust source".into(),
                );
                continue;
            }
            if bare_use && name.same_bare_name(&full) {
                continue;
            }
            let rule = path_rule(&parts);
            let rule = if !matches!(rule, Some(Rule::Fork | Rule::FixedShell))
                && has_os_module(&parts)
                && (matches!(parts[0], "std" | "core" | "alloc")
                    || self.dependency_path(&full)
                    || self.workspace_path(&full))
            {
                Some(Rule::Os)
            } else {
                rule
            };
            if let Some(rule) = rule
                && (matches!(rule, Rule::Fork | Rule::FixedShell) || !self.platform)
            {
                self.hit(rule, span, full.join("::"));
            }
            if exported
                && (rule.is_some()
                    || matches!(
                        parts.as_slice(),
                        ["std" | "tokio"] | ["std" | "tokio", "io"] | ["std", "net"]
                    ))
            {
                self.hit(
                    Rule::CannotCheck,
                    span,
                    format!("restricted re-export {}", full.join("::")),
                );
            }
        }
    }

    pub fn attribute(&mut self, meta: &Meta, in_macro: bool) {
        let path = meta.path();
        let span = path.segments[0].ident.span();
        if in_macro
            && self.portable()
            && let Some(name) = path.get_ident().map(IdentExt::unraw)
            && matches!(
                name.to_string().as_str(),
                "link" | "link_name" | "no_mangle" | "export_name"
            )
        {
            self.hit(Rule::Os, span, format!("attribute::{name}"));
        }
        if (path.is_ident("cfg_attr") || path.is_ident("unsafe"))
            && let Meta::List(list) = meta
            && let Ok(items) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
        {
            for attribute in items {
                self.attribute(&attribute, in_macro);
            }
            return;
        }
        if path.is_ident("derive")
            && let Meta::List(list) = meta
            && let Ok(derives) =
                list.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
        {
            for derive in derives {
                self.visit_path(&derive);
                self.attribute_macro(&derive, true, in_macro);
            }
            return;
        }
        if path.is_ident("path") && meta_string(meta, "path").is_none() {
            self.hit(
                Rule::CannotCheck,
                span,
                "attribute path requires a string".into(),
            );
        }
        if path.is_ident("link_name") {
            let name = meta_string(meta, "link_name").map(|literal| {
                let name = literal.value();
                self.string_literal(name.as_bytes(), literal.span());
                name
            });
            if let Some(name) = name.filter(|name| {
                syn::Ident::parse_any
                    .parse_str(name)
                    .is_ok_and(|ident| ident.unraw() == name.as_str())
            }) {
                if let Some(rule) = symbol_rule(&name) {
                    self.hit(rule, span, name);
                }
            } else {
                self.hit(
                    Rule::CannotCheck,
                    span,
                    "attribute link_name requires a plain identifier string".into(),
                );
            }
            return;
        }
        // Documentation strings are prose. Helper values may encode Rust paths.
        let previous = std::mem::replace(&mut self.attribute_strings, !path.is_ident("doc"));
        self.visit_path(path);
        self.attribute_macro(path, false, in_macro);
        match meta {
            Meta::Path(_) => {}
            Meta::List(list) => macros::attribute_tokens(self, list.tokens.clone(), in_macro),
            Meta::NameValue(value) => self.visit_expr(&value.value),
        }
        self.attribute_strings = previous;
    }

    fn attribute_macro(&mut self, path: &syn::Path, derive: bool, in_macro: bool) {
        for resolved in self.external(path) {
            let is_macro = derive || (resolved.len() > 1 && self.dependency_path(&resolved));
            let compiler_derive = derive && macros::known_derive(&resolved);
            let template_derive =
                derive && in_macro && macros::known_template_derive(self, &resolved);
            if is_macro
                && !self.workspace_path(&resolved)
                && !macros::known_dependency_macro(&resolved)
                && !compiler_derive
                && !template_derive
                && let Some(name) = resolved.last()
            {
                self.hit(
                    Rule::CannotCheck,
                    path.segments[0].ident.span(),
                    format!("macro::{name}"),
                );
            }
        }
    }
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        if !cfg_test_only(attrs(item)) && !self.test_function(item) {
            if let Some(ident) = item_ident(item) {
                self.reserved_binding(&ident.unraw().to_string(), ident.span());
            }
            visit::visit_item(self, item);
        }
    }

    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        self.attribute(&attr.meta, self.in_macro);
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.blocks.push(Scope::block(block));
        visit::visit_block(self, block);
        self.blocks.pop();
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        for attr in &item.attrs {
            self.visit_attribute(attr);
        }
        use_paths(&item.tree, &mut Vec::new(), &mut |path, alias, span| {
            if let Some(alias) = alias {
                self.reserved_binding(&alias, span);
            }
            if path.last().is_some_and(|part| part == "*") {
                self.hit(
                    Rule::CannotCheck,
                    span,
                    format!("glob import {}", path.join("::")),
                );
            }
            self.check(
                &Name::new(path, item.leading_colon.is_some()),
                span,
                !matches!(item.vis, Visibility::Inherited),
                false,
            );
        });
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        self.hit(
            Rule::CannotCheck,
            item.extern_token.span,
            "extern crate".into(),
        );
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        let previous = self
            .type_alias
            .replace(!matches!(item.vis, Visibility::Inherited));
        visit::visit_item_type(self, item);
        self.type_alias = previous;
    }

    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        if self.type_alias.is_some()
            && let Some(qself) = &ty.qself
        {
            self.hit(
                Rule::CannotCheck,
                qself.lt_token.span,
                "projected type in a type alias".into(),
            );
        }
        visit::visit_type_path(self, ty);
    }

    fn visit_item_foreign_mod(&mut self, item: &'ast syn::ItemForeignMod) {
        if !self.platform && (!self.in_macro || item.abi.name.is_none()) {
            self.hit(
                Rule::Os,
                item.abi.extern_token.span,
                "extern-block".to_owned(),
            );
        }
        visit::visit_item_foreign_mod(self, item);
    }

    fn visit_abi(&mut self, abi: &'ast syn::Abi) {
        if self.in_macro && self.portable() && abi.name.is_some() {
            self.hit(Rule::Os, abi.extern_token.span, "extern-block".into());
        }
        visit::visit_abi(self, abi);
    }

    fn visit_foreign_item_fn(&mut self, item: &'ast syn::ForeignItemFn) {
        if !cfg_test_only(&item.attrs) {
            self.foreign_symbol(&item.sig.ident);
            visit::visit_foreign_item_fn(self, item);
        }
    }

    fn visit_foreign_item_static(&mut self, item: &'ast syn::ForeignItemStatic) {
        if !cfg_test_only(&item.attrs) {
            self.foreign_symbol(&item.ident);
            visit::visit_foreign_item_static(self, item);
        }
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        for attr in &item.attrs {
            self.visit_attribute(attr);
        }
        if !self.blocks.is_empty() {
            self.hit(
                Rule::CannotCheck,
                item.ident.span(),
                "block-local module".into(),
            );
        } else if let Some((_, items)) = &item.content {
            self.module.push(item.ident.unraw().to_string());
            for item in items {
                self.visit_item(item);
            }
            self.module.pop();
        }
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(last) = path.segments.last() {
            self.check(
                &Name::path(path),
                last.ident.span(),
                self.type_alias == Some(true),
                true,
            );
        }
        visit::visit_path(self, path);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        for attr in &item.attrs {
            self.visit_attribute(attr);
        }
        if item.ident.is_some() && item.mac.path.is_ident("macro_rules") {
            macros::tokens(self, item.mac.tokens.clone());
        } else {
            self.visit_macro(&item.mac);
        }
    }

    fn visit_macro(&mut self, item: &'ast syn::Macro) {
        self.scan_macro(item, false);
    }

    fn visit_expr_call(&mut self, expr: &'ast syn::ExprCall) {
        if let Expr::Path(path) = &*expr.func
            && path.qself.is_none()
            && let Some(ident) = path.path.get_ident()
        {
            let name = ident.unraw().to_string();
            if let Some(rule) = symbol_rule(&name)
                && self.resolve(&Name::path(&path.path))
                    == BTreeSet::from([Target::External(vec![name.clone()])])
            {
                for path in self.resolver.ffi_globs(&name, &self.module, &self.blocks) {
                    self.hit(rule, ident.span(), path.join("::"));
                }
            }
        }
        visit::visit_expr_call(self, expr);
    }

    fn visit_expr_method_call(&mut self, expr: &'ast syn::ExprMethodCall) {
        let name = expr.method.unraw().to_string();
        if exec_hook(&name) {
            self.hit(Rule::Fork, expr.method.span(), name);
        }
        visit::visit_expr_method_call(self, expr);
    }

    fn visit_lit_str(&mut self, literal: &'ast syn::LitStr) {
        self.string_literal(literal.value().as_bytes(), literal.span());
    }

    fn visit_lit_byte_str(&mut self, literal: &'ast syn::LitByteStr) {
        self.string_literal(&literal.value(), literal.span());
    }

    fn visit_lit_cstr(&mut self, literal: &'ast syn::LitCStr) {
        self.string_literal(literal.value().as_bytes_with_nul(), literal.span());
    }
}

impl Visitor<'_> {
    fn string_literal(&mut self, bytes: &[u8], span: Span) {
        let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);
        let Ok(value) = std::str::from_utf8(bytes) else {
            return;
        };
        if is_shell(value) {
            self.hit(Rule::FixedShell, span, value.to_ascii_lowercase());
        }
        if self.attribute_strings {
            let literal = syn::LitStr::new(value, span);
            if let Ok(path) = literal.parse::<syn::Path>() {
                self.visit_path(&path);
            } else if let Ok(ty) = literal.parse::<syn::Type>() {
                self.visit_type(&ty);
            }
        }
    }

    fn foreign_symbol(&mut self, ident: &syn::Ident) {
        let name = ident.unraw().to_string();
        self.reserved_binding(&name, ident.span());
        if let Some(rule) = symbol_rule(&name) {
            self.hit(rule, ident.span(), name);
        }
    }
}

fn exec_hook(name: &str) -> bool {
    matches!(name, "pre_exec" | "before_exec")
}

fn fork_name(name: &str) -> bool {
    matches!(name, "fork" | "vfork" | "forkpty" | "_Fork" | "daemon")
}

fn symbol_rule(name: &str) -> Option<Rule> {
    if fork_name(name) {
        Some(Rule::Fork)
    } else if matches!(name, "system" | "popen" | "wordexp") {
        Some(Rule::FixedShell)
    } else {
        None
    }
}

fn is_signal(parts: &[&str]) -> bool {
    matches!(
        parts,
        ["tokio", "signal", ..]
            | ["nix", "sys", "signal", ..]
            | ["libc", "kill" | "killpg" | "raise" | "sigaction" | "signal"]
            | [
                "signal_hook" | "signal_hook_tokio" | "signal_hook_registry" | "ctrlc",
                ..
            ]
    )
}

fn is_os(parts: &[&str]) -> bool {
    match parts {
        ["std", "env", "consts", ..] => false,
        ["std", "net", name, ..] => !matches!(
            *name,
            "IpAddr"
                | "Ipv4Addr"
                | "Ipv6Addr"
                | "SocketAddr"
                | "SocketAddrV4"
                | "SocketAddrV6"
                | "AddrParseError"
        ),
        ["std", "*" | "env" | "fs" | "os" | "process" | "thread", ..]
        | [
            "std" | "tokio",
            "io",
            "*" | "stdin" | "stdout" | "stderr" | "Stdin" | "Stdout" | "Stderr" | "StdinLock"
            | "StdoutLock" | "StderrLock" | "IsTerminal",
            ..,
        ]
        | ["tokio", "*" | "fs" | "net" | "process", ..]
        | ["std", "io", "pipe" | "PipeReader" | "PipeWriter", ..]
        | [
            "libc" | "libc_print" | "nix" | "rustix" | "linux_raw_sys" | "windows" | "windows_sys"
            | "winapi" | "socket2" | "mio" | "cap_std" | "async_fs" | "async_process" | "fs_err"
            | "dirs" | "directories" | "home" | "walkdir" | "glob" | "which" | "tempfile"
            | "landlock" | "seccompiler" | "portable_pty" | "async_std" | "smol" | "notify"
            | "os_pipe" | "polling" | "interprocess" | "winreg" | "keyring" | "conpty"
            | "uds_windows",
            ..,
        ] => true,
        _ => false,
    }
}

pub(super) fn has_os_module(parts: &[&str]) -> bool {
    parts.iter().skip(1).any(|part| {
        matches!(
            *part,
            "unix" | "windows" | "linux" | "macos" | "android" | "wasi" | "fd" | "os"
        )
    })
}

pub(super) fn path_rule(parts: &[&str]) -> Option<Rule> {
    if parts.last().is_some_and(|name| exec_hook(name)) {
        Some(Rule::Fork)
    } else if let [root, .., name] = parts
        && (ffi_crate(root) || *root == "libc_print")
        && matches!(*name, "SYS_fork" | "SYS_vfork" | "__NR_fork" | "__NR_vfork")
    {
        Some(Rule::Fork)
    } else if let [root, .., name] = parts
        && ffi_crate(root)
        && let Some(rule) = symbol_rule(name)
    {
        Some(rule)
    } else if is_signal(parts) {
        Some(Rule::Signal)
    } else if matches!(parts, ["std", "path", ..] | ["camino", ..]) {
        Some(Rule::NativePath)
    } else if is_os(parts) {
        Some(Rule::Os)
    } else {
        None
    }
}
pub(super) fn is_shell(program: &str) -> bool {
    matches!(
        program.to_ascii_lowercase().as_str(),
        "sh" | "/bin/sh"
            | "bash"
            | "/bin/bash"
            | "zsh"
            | "cmd"
            | "cmd.exe"
            | "powershell"
            | "powershell.exe"
            | "pwsh"
            | "pwsh.exe"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn findings(text: &str, platform: bool) -> Vec<Rule> {
        scan(
            &syn::parse_file(text).unwrap(),
            Path::new("src/lib.rs"),
            Path::new("src"),
            &Dependencies::from([("ffi".into(), BTreeSet::from(["libc".into()]))]),
            platform,
        )
        .findings
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
    }

    #[test]
    fn rejects_os_apis_even_when_the_host_would_cfg_them_out() {
        let input = r#"
            #[cfg(windows)]
            fn platform() { use ::std::{os::windows::fs::OpenOptionsExt, fs as files}; }
            #[cfg(any(test, target_os = "android"))]
            fn android() { ffi::close(0); }
            fn socket() { use std as s; let _ = s::net::TcpStream::connect(addr); }
            fn expansion() { wrapper! { std::fs::read(name) } }
        "#;
        assert_eq!(
            findings(input, false),
            [
                Rule::Os,
                Rule::Os,
                Rule::Os,
                Rule::Os,
                Rule::Os,
                Rule::CannotCheck
            ]
        );
        assert_eq!(findings(input, true), [Rule::CannotCheck]);
    }

    #[test]
    fn rejects_native_paths_and_separator_constants() {
        assert_eq!(
            findings("use std::path::{PathBuf as Name, MAIN_SEPARATOR};", false),
            [Rule::NativePath; 2]
        );
    }

    #[test]
    fn rejects_fork_even_in_the_platform_crate() {
        let input = r#"
            use ffi as calls;
            fn child() { unsafe { calls::vfork() }; }
            unsafe extern "C" { #[link_name = "fork"] fn copy() -> i32; }
            fn before_exec(cmd: &mut std::process::Command) { unsafe { cmd.pre_exec(hook) }; }
        "#;
        assert_eq!(findings(input, true), [Rule::Fork; 3]);
    }

    #[test]
    fn allows_only_the_platform_crate_to_use_signal_apis() {
        let input = "use tokio::signal as events; use nix::sys::signal::kill;";
        assert_eq!(findings(input, false), [Rule::Signal; 2]);
        assert!(findings(input, true).is_empty());
    }

    #[test]
    fn detects_a_fixed_shell_even_when_command_is_renamed() {
        let input = r#"
            use std::process::Command as Child;
            fn run() { Child::new("/bin/sh"); Child::new("pwsh.exe"); Child::new(settings.shell()); }
        "#;
        let actual = findings(input, false);
        assert_eq!(
            actual
                .iter()
                .filter(|rule| **rule == Rule::FixedShell)
                .count(),
            2
        );
    }

    #[test]
    fn allows_pure_values_and_test_only_os_fixtures() {
        let input = r##"
            //! `std::fs::read` is an example in documentation.
            use std::{io::Cursor, net::IpAddr};
            #[cfg(test)] mod external_tests;
            #[cfg(test)] mod tests { fn setup() { std::fs::create_dir("tmp").unwrap(); } }
            #[test] fn fixture() { std::env::set_current_dir("tmp").unwrap(); }
            fn value(home: String, windows: bool) {
                let _ = format!(r#"tokio::signal"#);
                if windows { drop(home); }
            }
        "##;
        let actual = scan(
            &syn::parse_file(input).unwrap(),
            Path::new("src/lib.rs"),
            Path::new("src"),
            &Dependencies::new(),
            false,
        );
        assert!(actual.findings.is_empty());
        assert!(actual.modules.is_empty());
    }

    #[test]
    fn visits_alternate_module_paths_for_all_targets() {
        let text = r#"
            #[cfg_attr(windows, path = "windows/implementation.rs")]
            #[cfg_attr(unix, path = "unix/implementation.rs")]
            mod os;
        "#;
        let actual = scan(
            &syn::parse_file(text).unwrap(),
            Path::new("source/lib.rs"),
            Path::new("source"),
            &Dependencies::new(),
            false,
        );
        assert_eq!(
            actual.modules,
            [
                (
                    "source/windows/implementation.rs".into(),
                    "source/windows".into()
                ),
                ("source/unix/implementation.rs".into(), "source/unix".into()),
            ]
        );
    }
}

#[cfg(test)]
mod regression {
    use super::*;

    fn rules(text: &str, platform: bool) -> Vec<Rule> {
        scan(
            &syn::parse_file(text).unwrap(),
            Path::new("src/lib.rs"),
            Path::new("src"),
            &Dependencies::new(),
            platform,
        )
        .findings
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
    }

    #[test]
    fn follows_qualified_aliases_across_inline_modules() {
        let input = r#"
            use std as runtime;
            mod child {
                use super::runtime as host;
                fn check() {
                    self::host::fs::read("x");
                    crate::runtime::path::PathBuf::new();
                }
            }
        "#;
        let actual = rules(input, false);
        assert!(actual.contains(&Rule::Os));
        assert!(actual.contains(&Rule::NativePath));
    }

    #[test]
    fn keeps_cfg_alternatives_instead_of_overwriting_them() {
        let input = r#"
            #[cfg(unix)] use std as runtime;
            #[cfg(windows)] use core as runtime;
            fn check() {
                #[cfg(unix)]
                runtime::fs::read("x");
            }
        "#;
        assert_eq!(rules(input, false), [Rule::Os]);
    }

    #[test]
    fn checks_macro_blocks_as_rust() {
        let input = r#"
            fn check() {
                format!("{:?}", { use std::{fs, io}; (fs::read("x"), io::empty()) });
            }
        "#;
        assert!(rules(input, false).contains(&Rule::Os));
        assert!(
            rules("fn f() { dbg!(unsafe { cmd.pre_exec(hook) }); }", true).contains(&Rule::Fork)
        );
    }

    #[test]
    fn checks_raw_fork_symbols_and_both_pre_exec_spellings() {
        let input = r#"
            unsafe extern "C" { fn r#fork(); fn forkpty(); }
            fn check(cmd: &mut std::process::Command) {
                cmd.before_exec(hook);
                std::os::unix::process::CommandExt::before_exec(cmd, hook);
            }
        "#;
        assert_eq!(rules(input, true), [Rule::Fork; 4]);
    }

    #[test]
    fn rejects_bound_shells_in_the_platform_crate() {
        let input = r#"
            const DEFAULT_SHELL: &str = "/bin/sh";
            fn check(settings: Settings) {
                let selected = DEFAULT_SHELL;
                std::process::Command::new(selected);
                let configured = settings.shell();
                std::process::Command::new(configured);
            }
        "#;
        assert_eq!(rules(input, true), [Rule::FixedShell]);
    }

    #[test]
    fn rejects_includes_and_macro_module_declarations_in_all_platform_contexts() {
        let input = r#"
            #[cfg(unix)]
            include!("platform.rs");
            include!(concat!(env!("OUT_DIR"), "/generated.rs"));
            macro_rules! forward { ($root:ident, $mod:ident) => { $root::$mod::read("x") }; }
            macro_rules! declare { ($name:ident) => { mod $name; }; }
            fn check() { forward!(std, fs); }
            declare!(unscanned);
            #[derive(Unknown)]
            #[cfg_attr(windows, custom(std::env::var))]
            struct Generated;
        "#;
        for platform in [true, false] {
            let findings = rules(input, platform);
            assert_eq!(
                findings
                    .iter()
                    .filter(|rule| **rule == Rule::CannotCheck)
                    .count(),
                4
            );
            assert_eq!(
                findings.iter().filter(|rule| **rule == Rule::Os).count(),
                usize::from(!platform)
            );
        }
    }

    #[test]
    fn rejects_restricted_reexports_even_in_the_platform_crate() {
        let input = r#"
            pub use libc;
            pub use std::fs as files;
            pub use std::net as sockets;
            pub use std::process::Command;
            pub(crate) use std as runtime;
            pub(crate) type NativeCommand = std::process::Command;
            pub use std::net::IpAddr;
        "#;
        assert_eq!(rules(input, true), [Rule::CannotCheck; 6]);
    }

    #[test]
    fn rejects_unresolved_globs_including_stdio_and_platform_ffi() {
        let input = r#"
            use std::io::*;
            use tokio::io::*;
            use nix::unistd::*;
            use super::unresolved::*;
            fn check() { fork(); }
        "#;
        assert_eq!(
            rules(input, true),
            [
                Rule::CannotCheck,
                Rule::CannotCheck,
                Rule::CannotCheck,
                Rule::CannotCheck,
                Rule::Fork
            ]
        );
        let actual = rules(input, false);
        assert_eq!(
            actual
                .iter()
                .filter(|rule| **rule == Rule::CannotCheck)
                .count(),
            4
        );
        assert_eq!(actual.iter().filter(|rule| **rule == Rule::Os).count(), 3);
    }

    #[test]
    fn rejects_os_crates_named_in_the_plan_and_reviews() {
        let input = r#"
            use landlock::Ruleset;
            use seccompiler::BpfProgram;
            use portable_pty::native_pty_system;
            fn check() {
                notify::recommended_watcher(callback);
                os_pipe::pipe();
                async_std::process::Command::new("sh");
                smol::process::Command::new("sh");
            }
        "#;
        let actual = rules(input, false);
        assert_eq!(actual.iter().filter(|rule| **rule == Rule::Os).count(), 7);
        assert_eq!(
            actual
                .iter()
                .filter(|rule| **rule == Rule::FixedShell)
                .count(),
            2
        );
    }

    #[test]
    fn keeps_block_and_target_specific_bindings() {
        let input = r#"
            use std as runtime;
            fn check() {
                #[cfg(windows)] use core as runtime;
                #[cfg(unix)] runtime::fs::read("x");
                #[cfg_attr(windows, cfg(unix))] use dep as renamed;
                renamed::fs::read("x");
            }
        "#;
        let dependencies = Dependencies::from([(
            "dep".into(),
            BTreeSet::from(["tokio".into(), "core".into()]),
        )]);
        let actual = scan(
            &syn::parse_file(input).unwrap(),
            Path::new("src/lib.rs"),
            Path::new("src"),
            &dependencies,
            false,
        );
        assert_eq!(
            actual
                .findings
                .iter()
                .map(|finding| finding.api.as_str())
                .collect::<Vec<_>>(),
            ["std::fs::read", "tokio::fs::read"]
        );
    }

    #[test]
    fn allows_compile_time_environment_constants_and_tokio_test_code() {
        let input = r#"
            const HOST: &str = std::env::consts::OS;
            #[tokio::test]
            async fn setup() { std::fs::read("fixture"); }
        "#;
        assert!(rules(input, false).is_empty());
    }
}
