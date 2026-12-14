//! Syntactic checks of first-party Rust, including code behind platform cfgs.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, Item, Lit, Meta, Token, Type, Visibility};

use crate::macros;
use crate::names::{
    Dependencies, Index, Module, Name, Program, Resolver, Scope, Target, use_paths,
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
    if !test_only(&file.attrs) {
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
        let Item::Mod(item) = item else { continue };
        if test_only(&item.attrs) {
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

pub(super) struct Visitor<'a> {
    platform: bool,
    resolver: Resolver<'a>,
    module: Module,
    blocks: Vec<Scope>,
    findings: Vec<Finding>,
}

pub(super) fn scan_indexed(
    file: &syn::File,
    module: Module,
    index: &Index,
    dependencies: &Dependencies,
    platform: bool,
) -> Vec<Finding> {
    let mut visitor = Visitor {
        platform,
        resolver: Resolver {
            index,
            dependencies,
        },
        module,
        blocks: Vec::new(),
        findings: Vec::new(),
    };
    if !test_only(&file.attrs) {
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
        findings: scan_indexed(file, module, &index, dependencies, platform),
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

pub(super) fn test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let path = attr.path();
        path.is_ident("test")
            || path.is_ident("bench")
            || (path.segments.len() == 2
                && path.segments[0].ident == "tokio"
                && path.segments[1].ident == "test")
            || (attr.path().is_ident("cfg") && attr.parse_args::<Meta>().is_ok_and(requires_test))
    })
}

fn requires_test(meta: Meta) -> bool {
    if meta.path().is_ident("test") {
        return true;
    }
    let Meta::List(list) = meta else { return false };
    let Ok(items) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) else {
        return false;
    };
    if list.path.is_ident("all") {
        return items.into_iter().any(requires_test);
    }
    list.path.is_ident("any") && !items.is_empty() && items.into_iter().all(requires_test)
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

    fn check(&mut self, name: &Name, span: Span, exported: bool, bare_use: bool) {
        for target in self.resolve(name) {
            let Target::External(full) = target else {
                continue;
            };
            let parts: Vec<_> = full.iter().map(String::as_str).collect();
            if bare_use && name.same_bare_name(&full) && !is_fork(&parts) {
                continue;
            }
            let rule = path_rule(&parts);
            if let Some(rule) = rule
                && (rule == Rule::Fork || !self.platform)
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

    fn attribute(&mut self, meta: &Meta) {
        let path = meta.path();
        if path.is_ident("cfg_attr") {
            if let Meta::List(list) = meta
                && let Ok(items) =
                    list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            {
                for attribute in items.into_iter().skip(1) {
                    self.attribute(&attribute);
                }
                return;
            }
        } else if path.is_ident("derive") {
            if let Meta::List(list) = meta
                && let Ok(derives) =
                    list.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            {
                for derive in derives {
                    let paths = self.external(&derive);
                    if paths.is_empty() || paths.iter().any(|path| !macros::known_derive(path)) {
                        self.hit(
                            Rule::CannotCheck,
                            derive.segments[0].ident.span(),
                            format!("derive {}", NameDisplay(&derive)),
                        );
                    }
                }
                return;
            }
        } else if path.is_ident("path") {
            if meta_string(meta, "path").is_some() {
                return;
            }
        } else if macros::known_attribute(path) {
            return;
        }
        self.hit(
            Rule::CannotCheck,
            path.segments[0].ident.span(),
            format!("attribute {}", NameDisplay(path)),
        );
    }

    fn shell_values(
        &self,
        expr: &Expr,
        module: &[String],
        blocks: &[Scope],
        chain: &mut BTreeSet<(Module, String, usize)>,
        values: &mut BTreeSet<String>,
    ) {
        match expr {
            Expr::Lit(literal)
                if let Lit::Str(value) = &literal.lit
                    && is_shell(&value.value()) =>
            {
                values.insert(value.value());
            }
            Expr::Path(path) if path.qself.is_none() => {
                self.bound_shell(&Name::path(&path.path), module, blocks, chain, values);
            }
            Expr::Paren(expr) => self.shell_values(&expr.expr, module, blocks, chain, values),
            Expr::Group(expr) => self.shell_values(&expr.expr, module, blocks, chain, values),
            Expr::Reference(expr) => self.shell_values(&expr.expr, module, blocks, chain, values),
            Expr::If(expr) => {
                if let Some(syn::Stmt::Expr(value, None)) = expr.then_branch.stmts.last() {
                    self.shell_values(value, module, blocks, chain, values);
                }
                if let Some((_, value)) = &expr.else_branch {
                    self.shell_values(value, module, blocks, chain, values);
                }
            }
            Expr::Block(expr)
                if let Some(syn::Stmt::Expr(value, None)) = expr.block.stmts.last() =>
            {
                // Check bindings introduced in the expression as well as those visible outside it.
                self.shell_values(value, module, &[Scope::block(&expr.block)], chain, values);
                self.shell_values(value, module, blocks, chain, values);
            }
            _ => {}
        }
    }

    fn bound_shell(
        &self,
        name: &Name,
        module: &[String],
        blocks: &[Scope],
        chain: &mut BTreeSet<(Module, String, usize)>,
        values: &mut BTreeSet<String>,
    ) {
        for target in self.resolver.resolve(name, module, blocks) {
            let Target::Local(target_module, name) = target else {
                continue;
            };
            let local = if target_module == module { blocks } else { &[] };
            let scopes = self
                .resolver
                .index
                .get(&target_module)
                .into_iter()
                .map(|scope| (0, scope))
                .chain(
                    local
                        .iter()
                        .enumerate()
                        .map(|(index, scope)| (index + 1, scope)),
                );
            for (level, scope) in scopes {
                let key = (target_module.clone(), name.clone(), level);
                if let Some(programs) = scope.values.get(&name)
                    && chain.insert(key.clone())
                {
                    for program in programs {
                        match program {
                            Program::Literal(value) if is_shell(value) => {
                                values.insert(value.to_owned());
                            }
                            Program::Name(path) => self.bound_shell(
                                path,
                                &target_module,
                                &local[..level],
                                chain,
                                values,
                            ),
                            Program::Literal(_) => {}
                        }
                    }
                    chain.remove(&key);
                }
            }
        }
    }
}

struct NameDisplay<'a>(&'a syn::Path);

impl std::fmt::Display for NameDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, segment) in self.0.segments.iter().enumerate() {
            if index > 0 {
                f.write_str("::")?;
            }
            write!(f, "{}", segment.ident.unraw())?;
        }
        Ok(())
    }
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        if !test_only(attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        self.attribute(&attr.meta);
        visit::visit_attribute(self, attr);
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
        use_paths(&item.tree, &mut Vec::new(), &mut |path, _, span| {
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
        self.check(
            &Name::new(&[item.ident.unraw().to_string()], true),
            item.ident.span(),
            !matches!(item.vis, Visibility::Inherited),
            false,
        );
        visit::visit_item_extern_crate(self, item);
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        if !matches!(item.vis, Visibility::Inherited)
            && let Type::Path(path) = item.ty.as_ref()
        {
            self.check(&Name::path(&path.path), item.ident.span(), true, false);
        }
        visit::visit_item_type(self, item);
    }

    fn visit_item_foreign_mod(&mut self, item: &'ast syn::ItemForeignMod) {
        if !self.platform {
            self.hit(
                Rule::Os,
                item.abi.extern_token.span,
                "extern-block".to_owned(),
            );
        }
        visit::visit_item_foreign_mod(self, item);
    }

    fn visit_foreign_item_fn(&mut self, item: &'ast syn::ForeignItemFn) {
        if !test_only(&item.attrs) {
            let mut names = vec![
                attr_string(&item.attrs, "link_name")
                    .map_or_else(|| item.sig.ident.unraw().to_string(), syn::LitStr::value),
            ];
            for attr in &item.attrs {
                conditional_strings(&attr.meta, "link_name", &mut names);
            }
            for name in names {
                if fork_name(&name) {
                    self.hit(Rule::Fork, item.sig.ident.span(), name);
                }
            }
            visit::visit_foreign_item_fn(self, item);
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
            self.check(&Name::path(path), last.ident.span(), false, true);
        }
        visit::visit_path(self, path);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        for attr in &item.attrs {
            self.visit_attribute(attr);
        }
        if let Some(ident) = &item.ident {
            macros::opaque(self, &item.mac, "definition", &ident.unraw().to_string());
        } else {
            self.visit_macro(&item.mac);
        }
    }

    fn visit_macro(&mut self, item: &'ast syn::Macro) {
        self.visit_path(&item.path);
        macros::visit(self, item, self.platform);
    }

    fn visit_expr_method_call(&mut self, expr: &'ast syn::ExprMethodCall) {
        let name = expr.method.unraw().to_string();
        if matches!(name.as_str(), "pre_exec" | "before_exec") {
            self.hit(Rule::Fork, expr.method.span(), name);
        }
        visit::visit_expr_method_call(self, expr);
    }

    fn visit_expr_call(&mut self, expr: &'ast syn::ExprCall) {
        if let (Expr::Path(function), Some(program)) = (expr.func.as_ref(), expr.args.first())
            && self.external(&function.path).iter().any(|path| {
                let parts: Vec<_> = path.iter().map(String::as_str).collect();
                matches!(
                    parts.as_slice(),
                    [
                        "std" | "tokio" | "async_std" | "smol",
                        "process",
                        "Command",
                        "new"
                    ] | ["async_process", "Command", "new"]
                )
            })
        {
            let mut values = BTreeSet::new();
            self.shell_values(
                program,
                &self.module,
                &self.blocks,
                &mut BTreeSet::new(),
                &mut values,
            );
            for value in values {
                self.hit(
                    Rule::FixedShell,
                    function.path.segments[0].ident.span(),
                    format!("fixed shell {value:?}"),
                );
            }
        }
        visit::visit_expr_call(self, expr);
    }
}

fn fork_name(name: &str) -> bool {
    matches!(name, "fork" | "vfork" | "forkpty" | "_Fork")
}

fn is_fork(parts: &[&str]) -> bool {
    match parts {
        [name] => fork_name(name),
        [
            "libc" | "libc_print" | "linux_raw_sys" | "rustix" | "nix",
            ..,
            name,
        ] => {
            fork_name(name)
                || matches!(*name, "SYS_fork" | "SYS_vfork" | "__NR_fork" | "__NR_vfork")
        }
        [
            "std",
            "os",
            "unix",
            "process",
            "CommandExt",
            "pre_exec" | "before_exec",
        ] => true,
        _ => false,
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
        | [
            "libc" | "libc_print" | "nix" | "rustix" | "linux_raw_sys" | "windows" | "windows_sys"
            | "winapi" | "socket2" | "mio" | "cap_std" | "async_fs" | "async_process" | "fs_err"
            | "dirs" | "directories" | "home" | "walkdir" | "glob" | "which" | "tempfile"
            | "landlock" | "seccompiler" | "portable_pty" | "async_std" | "smol" | "notify"
            | "os_pipe",
            ..,
        ] => true,
        _ => false,
    }
}

pub(super) fn path_rule(parts: &[&str]) -> Option<Rule> {
    if is_fork(parts) {
        Some(Rule::Fork)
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
fn is_shell(program: &str) -> bool {
    let base = program
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(program)
        .to_ascii_lowercase();
    matches!(
        base.trim_end_matches(".exe"),
        "sh" | "bash"
            | "zsh"
            | "fish"
            | "dash"
            | "ash"
            | "ksh"
            | "csh"
            | "tcsh"
            | "cmd"
            | "powershell"
            | "pwsh"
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
            #[cfg(all(test, windows))] mod external_tests;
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
    fn rejects_includes_and_unexpanded_macros_in_all_platform_contexts() {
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
            assert_eq!(rules(input, platform), [Rule::CannotCheck; 8]);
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
