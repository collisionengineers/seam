//! Syntactic checks of first-party Rust, including code behind platform cfgs.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, Item, Lit, Meta, Token, UseTree};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rule {
    Os,
    NativePath,
    Fork,
    Signal,
    FixedShell,
}

impl Rule {
    pub(super) const ALL: [Self; 5] = [
        Self::Os,
        Self::NativePath,
        Self::Fork,
        Self::Signal,
        Self::FixedShell,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Os => "os-api",
            Self::NativePath => "native-path",
            Self::Fork => "fork",
            Self::Signal => "signal",
            Self::FixedShell => "fixed-shell",
        }
    }

    pub(super) fn guidance(self) -> &'static str {
        match self {
            Self::Os => "Put OS operations behind seam-sys.",
            Self::NativePath => "Use a Seam path type and convert at the platform boundary.",
            Self::Fork => "Spawn a process from a description.",
            Self::Signal => "Use a Pty or ProcessTree operation from seam-sys.",
            Self::FixedShell => "Take the shell program from a setting.",
        }
    }
}

pub(super) struct Finding {
    pub line: usize,
    pub rule: Rule,
    pub api: String,
}

#[derive(Default)]
pub(super) struct Scan {
    pub findings: Vec<Finding>,
    pub modules: Vec<(PathBuf, PathBuf)>,
}

type Bindings = BTreeMap<String, Vec<String>>;

struct Visitor<'a> {
    platform: bool,
    dependency_aliases: &'a BTreeMap<String, String>,
    bindings: Bindings,
    module_dir: PathBuf,
    path_attr_dir: PathBuf,
    scan: Scan,
}

pub(super) fn scan(
    file: &syn::File,
    source: &Path,
    module_dir: &Path,
    dependency_aliases: &BTreeMap<String, String>,
    platform: bool,
) -> Scan {
    let mut visitor = Visitor {
        platform,
        dependency_aliases,
        bindings: Bindings::new(),
        module_dir: module_dir.to_path_buf(),
        path_attr_dir: source.parent().unwrap_or(module_dir).to_path_buf(),
        scan: Scan::default(),
    };
    if !test_only(&file.attrs) {
        visitor.visit_items(&file.items);
    }
    visitor.scan
}

fn attrs(item: &Item) -> &[Attribute] {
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

fn test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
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

fn conditional_paths(meta: &Meta, paths: &mut Vec<String>) {
    if let Meta::List(list) = meta
        && list.path.is_ident("cfg_attr")
        && let Ok(items) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
    {
        for attr in items.into_iter().skip(1) {
            if let Some(path) = meta_string(&attr, "path") {
                paths.push(path.value());
            } else {
                conditional_paths(&attr, paths);
            }
        }
    }
}

fn use_paths(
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
    let name = ident.unraw().to_string();
    if name != "self" {
        prefix.push(name);
    }
    let bound = if *binding == "self" {
        prefix.last().cloned()
    } else {
        Some(binding.unraw().to_string())
    };
    each(prefix, bound, ident.span());
    if *ident != "self" {
        prefix.pop();
    }
}

fn bindings<'a>(items: impl Iterator<Item = &'a Item>) -> Bindings {
    let mut map = Bindings::new();
    for item in items.filter(|item| !test_only(attrs(item))) {
        match item {
            Item::Use(item) => use_paths(&item.tree, &mut Vec::new(), &mut |path, alias, _| {
                if let Some(alias) = alias
                    && path.first().is_some_and(|first| *first != alias)
                {
                    map.insert(alias, path.to_vec());
                }
            }),
            Item::ExternCrate(item) => {
                if let Some((_, alias)) = &item.rename {
                    map.insert(
                        alias.unraw().to_string(),
                        vec![item.ident.unraw().to_string()],
                    );
                }
            }
            _ => {}
        }
    }
    map
}

impl Visitor<'_> {
    fn hit(&mut self, rule: Rule, span: Span, api: String) {
        self.scan.findings.push(Finding {
            line: span.start().line,
            rule,
            api,
        });
    }

    fn visit_items(&mut self, items: &[Item]) {
        let previous = std::mem::replace(&mut self.bindings, bindings(items.iter()));
        for item in items {
            self.visit_item(item);
        }
        self.bindings = previous;
    }

    fn expand(&self, path: &[String], absolute: bool) -> Vec<String> {
        let mut parts = path.to_vec();
        let mut seen = BTreeSet::new();
        if !absolute {
            while let Some(first) = parts.first().filter(|first| seen.insert((*first).clone()))
                && let Some(binding) = self.bindings.get(first)
            {
                parts.splice(..1, binding.iter().cloned());
            }
        }
        if let Some(first) = parts.first_mut()
            && let Some(name) = self.dependency_aliases.get(first)
        {
            *first = name.clone();
        }
        parts
    }

    fn check(&mut self, path: &[String], absolute: bool, span: Span) {
        let full = self.expand(path, absolute);
        let parts: Vec<_> = full.iter().map(String::as_str).collect();
        let rule = if is_fork(&parts) {
            Rule::Fork
        } else if self.platform {
            return;
        } else if is_signal(&parts) {
            Rule::Signal
        } else if matches!(parts.as_slice(), ["std", "path", ..] | ["camino", ..]) {
            Rule::NativePath
        } else if is_os(&parts) {
            Rule::Os
        } else {
            return;
        };
        self.hit(rule, span, full.join("::"));
    }

    fn macro_paths(&mut self, stream: TokenStream) {
        let mut tokens = stream.into_iter().peekable();
        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Group(group) => self.macro_paths(group.stream()),
                TokenTree::Ident(ident) => {
                    let mut parts = vec![ident.unraw().to_string()];
                    while matches!(tokens.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ':' && punct.spacing() == proc_macro2::Spacing::Joint)
                    {
                        tokens.next();
                        if !matches!(tokens.next(), Some(TokenTree::Punct(punct)) if punct.as_char() == ':')
                        {
                            break;
                        }
                        let Some(TokenTree::Ident(next)) = tokens.peek() else {
                            break;
                        };
                        parts.push(next.unraw().to_string());
                        tokens.next();
                    }
                    if parts.len() > 1 {
                        self.check(&parts, false, ident.span());
                    }
                }
                _ => {}
            }
        }
    }
}

fn path_parts(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|part| part.ident.unraw().to_string())
        .collect()
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        if !test_only(attrs(item)) {
            visit::visit_item(self, item);
        }
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        let local = bindings(block.stmts.iter().filter_map(|stmt| {
            if let syn::Stmt::Item(item) = stmt {
                Some(item)
            } else {
                None
            }
        }));
        let previous = self.bindings.clone();
        self.bindings.extend(local);
        visit::visit_block(self, block);
        self.bindings = previous;
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        use_paths(&item.tree, &mut Vec::new(), &mut |path, _, span| {
            self.check(path, item.leading_colon.is_some(), span);
        });
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        self.check(&[item.ident.unraw().to_string()], true, item.ident.span());
    }

    fn visit_item_foreign_mod(&mut self, item: &'ast syn::ItemForeignMod) {
        if !self.platform {
            self.hit(
                Rule::Os,
                item.abi.extern_token.span,
                "extern block".to_owned(),
            );
        }
        visit::visit_item_foreign_mod(self, item);
    }

    fn visit_foreign_item_fn(&mut self, item: &'ast syn::ForeignItemFn) {
        let name = attr_string(&item.attrs, "link_name")
            .map_or_else(|| item.sig.ident.to_string(), syn::LitStr::value);
        if !test_only(&item.attrs) && matches!(name.as_str(), "fork" | "vfork" | "_Fork") {
            self.hit(Rule::Fork, item.sig.ident.span(), name);
        }
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        let name = item.ident.unraw().to_string();
        let explicit = attr_string(&item.attrs, "path").map(syn::LitStr::value);
        let mut overrides = Vec::new();
        for attr in &item.attrs {
            conditional_paths(&attr.meta, &mut overrides);
        }
        let implicit = explicit.is_none();
        let mut paths: Vec<_> = overrides
            .into_iter()
            .chain(explicit)
            .map(|path| self.path_attr_dir.join(path))
            .collect();
        let normal_dir = self.module_dir.join(&name);
        if let Some((_, items)) = &item.content {
            if implicit {
                paths.push(normal_dir);
            }
            for dir in paths {
                let previous_module = std::mem::replace(&mut self.module_dir, dir.clone());
                let previous_path = std::mem::replace(&mut self.path_attr_dir, dir);
                self.visit_items(items);
                self.path_attr_dir = previous_path;
                self.module_dir = previous_module;
            }
            return;
        }
        if implicit {
            let file = self.module_dir.join(format!("{name}.rs"));
            let file = if file.exists() {
                file
            } else {
                normal_dir.join("mod.rs")
            };
            if paths.is_empty() || file.exists() {
                self.scan.modules.push((file, normal_dir));
            }
        }
        self.scan.modules.extend(paths.into_iter().map(|path| {
            let dir = path.parent().unwrap_or(&self.path_attr_dir).to_path_buf();
            (path, dir)
        }));
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(last) = path.segments.last()
            && (path.segments.len() > 1
                || self.bindings.contains_key(&last.ident.unraw().to_string()))
        {
            self.check(
                &path_parts(path),
                path.leading_colon.is_some(),
                last.ident.span(),
            );
        }
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, item: &'ast syn::Macro) {
        self.visit_path(&item.path);
        self.macro_paths(item.tokens.clone());
    }

    fn visit_expr_method_call(&mut self, expr: &'ast syn::ExprMethodCall) {
        if expr.method == "pre_exec" {
            self.hit(Rule::Fork, expr.method.span(), "pre_exec".into());
        }
        visit::visit_expr_method_call(self, expr);
    }

    fn visit_expr_call(&mut self, expr: &'ast syn::ExprCall) {
        if !self.platform
            && let (Expr::Path(function), Some(Expr::Lit(program))) =
                (expr.func.as_ref(), expr.args.first())
            && let Lit::Str(literal) = &program.lit
            && is_shell(&literal.value())
        {
            let full = self.expand(
                &path_parts(&function.path),
                function.path.leading_colon.is_some(),
            );
            let parts: Vec<_> = full.iter().map(String::as_str).collect();
            if matches!(
                parts.as_slice(),
                ["std" | "tokio", "process", "Command", "new"]
                    | ["async_process", "Command", "new"]
            ) {
                self.hit(
                    Rule::FixedShell,
                    literal.span(),
                    format!("fixed shell {:?}", literal.value()),
                );
            }
        }
        visit::visit_expr_call(self, expr);
    }
}

fn is_fork(parts: &[&str]) -> bool {
    matches!(
        parts,
        ["fork", ..]
            | [
                "libc" | "libc_print" | "linux_raw_sys" | "rustix" | "nix",
                ..,
                "fork"
                    | "vfork"
                    | "forkpty"
                    | "_Fork"
                    | "SYS_fork"
                    | "SYS_vfork"
                    | "__NR_fork"
                    | "__NR_vfork"
            ]
            | ["std", "os", "unix", "process", "CommandExt", "pre_exec"]
    )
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
        ["std", "*" | "env" | "fs" | "os" | "process", ..]
        | [
            "std",
            "io",
            "stdin" | "stdout" | "stderr" | "Stdin" | "Stdout" | "Stderr" | "StdinLock"
            | "StdoutLock" | "StderrLock",
            ..,
        ]
        | ["tokio", "*" | "fs" | "net" | "process", ..]
        | [
            "tokio",
            "io",
            "stdin" | "stdout" | "stderr" | "Stdin" | "Stdout" | "Stderr",
            ..,
        ]
        | [
            "libc" | "nix" | "rustix" | "linux_raw_sys" | "windows" | "windows_sys" | "winapi"
            | "socket2" | "mio" | "cap_std" | "async_fs" | "async_process" | "fs_err" | "dirs"
            | "directories" | "home" | "walkdir" | "glob" | "which" | "tempfile",
            ..,
        ] => true,
        _ => false,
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
            &BTreeMap::from([("ffi".into(), "libc".into())]),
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
        assert_eq!(findings(input, false), vec![Rule::Os; 5]);
        assert!(findings(input, true).is_empty());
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
                println!(r#"tokio::signal"#);
                if windows { drop(home); }
            }
        "##;
        let actual = scan(
            &syn::parse_file(input).unwrap(),
            Path::new("src/lib.rs"),
            Path::new("src"),
            &BTreeMap::new(),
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
            &BTreeMap::new(),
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
