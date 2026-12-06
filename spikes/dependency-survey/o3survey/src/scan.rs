//! `o3survey scan`: for every family, resolve its dependency tree and look
//! inside every crate for code that is not Rust.
//!
//! A crate falls in one class, in this order:
//!
//! 1. **compiled C/C++/asm** — it ships C, C++ or assembly sources and has a
//!    build script (so those sources are compiled into our binary);
//! 2. **system library bindings** — it links a library of the platform other
//!    than libc (a `links` key, or `#[link(name = "...")]` to a name that is
//!    not a Windows DLL, a macOS framework or libc itself);
//! 3. **inline asm** — `asm!` or `global_asm!` in its Rust sources (compiled
//!    by rustc; no C compiler involved);
//! 4. **libc declarations** — `extern "C" { .. }` blocks that declare the
//!    platform's C functions, and nothing else;
//! 5. **SIMD intrinsics** — pure Rust that calls `core::arch` CPU
//!    instructions;
//! 6. **pure**.
//!
//! Proc-macro crates run at build time only and are listed separately. Counts
//! are over all sources, including code for other platforms that is compiled
//! out on Linux.
//!
//! Output: `scan.md` (one table per family, then one table of every non-pure
//! crate and the families that pull it in) and `scan.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{must, Ctx, Family};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    Pure,
    Simd,
    /// `asm!` in Rust source (rustc assembles it; no C compiler).
    InlineAsm,
    /// `extern "C" { .. }` blocks that declare functions of the platform's C
    /// library (libc, dlopen, syscalls); no other library.
    LibcDeclarations,
    /// links a library of the platform other than libc (xkbcommon, X11,
    /// Wayland, Vulkan, fontconfig, ...), loaded or linked.
    SystemBindings,
    Compiled,
}

impl Class {
    fn label(self) -> &'static str {
        match self {
            Class::Pure => "pure",
            Class::Simd => "pure, SIMD intrinsics",
            Class::InlineAsm => "inline asm",
            Class::LibcDeclarations => "libc declarations",
            Class::SystemBindings => "system library bindings",
            Class::Compiled => "compiles C/C++/asm",
        }
    }
    fn rank(self) -> u8 {
        self as u8
    }
}

/// Link names that are not a C library on Linux: the C library and its
/// historical parts, Windows DLLs, and other platforms'.
const NOT_A_LINUX_LIBRARY: &[&str] = &[
    "c", "dl", "m", "rt", "pthread", "util", "bsd", "system", "gcc", "gcc_eh", "execinfo", "iconv", "gnu", "kvm", "devstat", "fdio",
    "kernel32", "advapi32", "bcrypt", "ole32", "oleaut32", "shell32", "ntdll", "user32", "gdi32", "d3d12", "dxgi", "d3dcompiler_47", "shcore",
    "propsys", "powrprof", "iphlpapi", "ws2_32", "ncrypt", "crypt32", "secur32", "security", "avrt", "mswsock", "dnsapi", "winmm", "setupapi",
    "cfgmgr32", "winspool", "cabinet", "shlwapi", "version", "zircon", "resolv", "corefoundation", "foundation", "objc", "bsm", "time_service_ndk",
];

/// `links` keys that do not stand for a C library.
const LINKS_WITHOUT_C: &[&str] = &["rayon-core", "prettyplease03", "defmt", "gpui-kit-default-icons", "wasm_bindgen", "stacker"];

#[derive(Clone, Debug)]
struct Facts {
    name: String,
    version: String,
    root: bool,
    c_lines: usize,
    c_files: usize,
    asm_lines: usize,
    asm_files: usize,
    test_c_lines: usize,
    build_tools: BTreeSet<&'static str>,
    links: Option<String>,
    /// every `#[link(name = "...")]` name seen
    link_names: BTreeSet<String>,
    /// the ones that are libraries of the platform on Linux
    system_libs: BTreeSet<String>,
    global_asm: usize,
    asm: usize,
    simd: usize,
    /// `extern "C" {` declaration blocks
    extern_c: usize,
    network_in_build: bool,
    proc_macro: bool,
    class: Class,
}

impl Facts {
    fn why(&self) -> String {
        let mut parts = Vec::new();
        let files = |n: usize| if n == 1 { "file" } else { "files" };
        if self.c_files > 0 {
            parts.push(format!("{} lines of C/C++ in {} {}", self.c_lines, self.c_files, files(self.c_files)));
        }
        if self.asm_files > 0 {
            parts.push(format!("{} lines of assembly in {} {}", self.asm_lines, self.asm_files, files(self.asm_files)));
        }
        if self.test_c_lines > 0 && self.c_files == 0 && self.asm_files == 0 {
            parts.push(format!("{} lines of C in tests only", self.test_c_lines));
        }
        if !self.build_tools.is_empty() {
            parts.push(format!("build needs: {}", self.build_tools.iter().copied().collect::<Vec<_>>().join(", ")));
        }
        if !self.system_libs.is_empty() {
            parts.push(format!("links the system libraries {}", self.system_libs.iter().cloned().collect::<Vec<_>>().join(", ")));
        }
        let other: Vec<_> = self.link_names.difference(&self.system_libs).cloned().collect();
        if !other.is_empty() {
            parts.push(format!("other `#[link]` names (other platforms, or libc): {}", other.join(", ")));
        }
        if self.global_asm > 0 {
            parts.push(format!("{} `global_asm!`", self.global_asm));
        }
        if self.asm > 0 {
            parts.push(format!("{} `asm!` in Rust (any CPU architecture; compiled only where the target matches)", self.asm));
        }
        if self.extern_c > 0 {
            parts.push(format!("{} `extern \"C\" {{ }}` declaration blocks", self.extern_c));
        }
        if self.simd > 0 && self.class == Class::Simd {
            parts.push(format!("{} CPU-intrinsic calls", self.simd));
        }
        if self.network_in_build {
            parts.push("build script names a URL".to_string());
        }
        parts.join("; ")
    }
}

/// What the non-Rust code in a crate is for. Hand-written; crates not listed
/// get the measured facts only.
fn note(name: &str) -> Option<&'static str> {
    Some(match name {
        "ring" => {
            "TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time."
        }
        "aws-lc-sys" => {
            "aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps."
        }
        "aws-lc-rs" => "Rust wrappers around the C of aws-lc-sys; no C of its own in the compiled set (a few C files are for tests).",
        "onig_sys" => "Oniguruma, the regular-expression engine in C that syntect uses by default.",
        "onig" => "Rust bindings to onig_sys.",
        "zstd-sys" => "the zstd compression library in C (Facebook), vendored and compiled.",
        "libz-sys" => "zlib in C (vendored or the system's).",
        "lz4-sys" => "lz4 compression library in C.",
        "tree-sitter" => "the tree-sitter parser runtime in C (generated from grammar.js).",
        "tree-sitter-rust" => "the Rust grammar for tree-sitter: a parser table generated into C.",
        "psm" => "portable stack manipulation (C and assembly) used by `stacker` to grow the stack on demand; pulled in for deep recursion.",
        "stacker" => "stack growth on demand; uses psm (C/asm).",
        "libsqlite3-sys" => "SQLite in C.",
        "openssl-sys" => "bindings to the system OpenSSL (C); with the `vendored` feature it compiles OpenSSL from source instead.",
        "openssl-src" => "OpenSSL sources in C and assembly, compiled by openssl-sys when `vendored` is on.",
        "xkbcommon-sys" => "bindings to libxkbcommon, the keyboard-layout library in C; needed by Wayland clients.",
        "libudev-sys" => "bindings to libudev (C) to enumerate devices.",
        "blake3" => "hash function in Rust with assembly and C paths for several CPUs; on x86-64 it uses Rust intrinsics.",
        "rustix" => "system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled.",
        "libc" => {
            "the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations."
        }
        "getrandom" => "random bytes from the operating system (a syscall or a libc call).",
        "nix" => "Rust wrappers over libc; no C of its own.",
        "sha2" | "sha1" | "md-5" | "whirlpool" | "blake2" => "hash function in Rust; assembly or intrinsics on some CPUs, for speed.",
        "crc32fast" => "CRC32 with SSE4.2/CLMUL intrinsics; pure Rust.",
        "aes" | "chacha20" | "poly1305" | "ghash" => "RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific.",
        "bindgen" => "generates Rust declarations from C headers at build time (needs libclang).",
        "cc" | "cmake" | "pkg-config" => "build helper crates: a C compiler, cmake or pkg-config is run at build time.",
        "rav1e" | "av-scenechange" => {
            "AV1 video encoding in Rust with large amounts of hand-written assembly for SIMD; pulled in by the image features the GUI toolkits enable by default. Not needed by Seam."
        }
        "freetype-sys" => "FreeType, the font rasteriser in C, vendored and compiled; gpui uses it on Linux to enumerate and render fonts.",
        "signal-hook" => "a few dozen lines of C to forward a signal into a pipe safely (gix and alacritty_terminal pull it in).",
        "alloca" => "16 lines of C for stack allocation; a dependency of proptest (test code only).",
        "wayland-backend" => "a small C shim to call into libwayland; used by the GUI toolkits on Wayland.",
        "tree-sitter-language" => "C glue for a tree-sitter grammar's ABI.",
        "tree-sitter-highlight" => "Rust; drives the tree-sitter runtime (C).",
        "zlib-rs" => "zlib reimplemented in pure Rust; flate2's Rust backend since 2025. Nothing non-Rust.",
        "boringtun" => "WireGuard in Rust with a small C shim for logging.",
        "sysinfo" => "system information in Rust; the C is for macOS.",
        "portable-atomic" => "atomics in Rust with inline-asm fallbacks for CPUs that lack native ones.",
        "x11" => "bindings to libX11 (C).",
        "libloading" => "dlopen/dlsym through libc; no C of its own.",
        "linux-raw-sys" => "Linux syscall numbers and types in Rust; no code.",
        "zmij" => "float parsing in Rust.",
        "wasm-bindgen" | "wasm-bindgen-macro-support" | "wasm-bindgen-shared" => "WebAssembly glue; compiled out on Linux.",
        "iana-time-zone" => "time-zone data; reads /etc/localtime on Linux.",
        "wayland-client" => "Wayland protocol in Rust over wayland-sys.",
        "wayland-sys" => "Wayland protocol in Rust; `wayland-sys` loads or links the C libwayland.",
        "khronos-egl" | "x11-dl" | "tiny-xlib" | "glow" => "loads the GL / EGL / X11 C libraries of the machine at run time (dlopen).",
        "xkbcommon" => "Rust bindings to libxkbcommon (C).",
        "xcb" => "Rust bindings to libxcb (C).",
        "yeslogic-fontconfig-sys" => "bindings to fontconfig (C).",
        "ash" => "Rust bindings to the Vulkan loader (C library of the graphics driver stack); with the `loaded` feature it is opened at run time.",
        "wgpu-hal" | "wgpu-core" => "graphics abstraction in Rust; talks to the Vulkan loader (C), Direct3D or Metal through bindings.",
        "wgpu" => {
            "graphics abstraction in pure Rust (the `extern \"C\"` blocks are WebAssembly imports, compiled out on Linux); the GPU work happens in the driver's C/C++ through wgpu-hal."
        }
        "winit" => {
            "window handling in Rust; on Linux it speaks X11 and Wayland through the bindings above. Its `extern \"C\"` blocks are WebAssembly imports, compiled out on Linux."
        }
        "cosmic-text" => "text shaping in Rust (a port of HarfBuzz); nothing non-Rust.",
        "swash" => "text shaping over HarfBuzz (C) and FreeType.",
        "fontdb" => "font database in Rust.",
        "x11rb" => "the X11 protocol reimplemented in Rust (no libX11).",
        "russh-cryptovec" => "Rust; an inline `asm!` barrier so the compiler cannot optimise away zeroising.",
        "hassle-rs" => "loads Microsoft's shader compiler DLL at run time (C++).",
        "backtrace" => "Rust; declares the unwinding functions of libgcc (part of the platform's toolchain).",
        "dlib" => "macro helpers for loading C libraries at run time; the `#[link]` is in a documentation example. No C compiled.",
        "errno" | "time" => "Rust; declares a few libc functions (`__errno_location`, `tzset`); the other `#[link]` names are for other platforms.",
        "mio" | "socket2" => "socket calls through libc; no C of its own.",
        _ => return None,
    })
}

fn is_c(ext: &str) -> bool {
    matches!(ext, "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" | "m" | "mm" | "S" | "s" | "asm")
}

fn is_test_path(p: &Path) -> bool {
    p.components().any(|c| {
        let s = c.as_os_str().to_string_lossy();
        matches!(s.as_ref(), "tests" | "test" | "fuzz" | "examples" | "benches" | "testdata" | "test_data" | "testsrc" | "bogo") || s.starts_with("test-")
    })
}

fn count_lines(b: &[u8]) -> usize {
    b.iter().filter(|&&c| c == b'\n').count() + usize::from(!b.is_empty() && b.last() != Some(&b'\n'))
}

fn inspect(dir: &Path, name: &str, version: &str, root: bool, links: Option<String>, build_deps: Vec<String>, proc_macro: bool) -> Facts {
    let mut f = Facts {
        name: name.to_string(),
        version: version.to_string(),
        root,
        c_lines: 0,
        c_files: 0,
        asm_lines: 0,
        asm_files: 0,
        test_c_lines: 0,
        build_tools: BTreeSet::new(),
        links: links.clone(),
        link_names: BTreeSet::new(),
        system_libs: BTreeSet::new(),
        global_asm: 0,
        asm: 0,
        simd: 0,
        extern_c: 0,
        network_in_build: false,
        proc_macro,
        class: Class::Pure,
    };
    let mut stack = vec![dir.to_path_buf()];
    let mut build_rs: Option<PathBuf> = None;
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            let ft = match e.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if ft.is_dir() {
                let n = p.file_name().unwrap_or_default().to_string_lossy();
                if n == ".git" || n == "target" || n == ".github" {
                    continue;
                }
                stack.push(p);
            } else if ft.is_file() {
                let ext = p.extension().unwrap_or_default().to_string_lossy().to_string();
                let base = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                let test = is_test_path(&p);
                if base == "build.rs" && build_rs.is_none() {
                    build_rs = Some(p.clone());
                    continue;
                }
                let asm = matches!(ext.as_str(), "S" | "s" | "asm");
                if is_c(&ext) {
                    let Ok(b) = std::fs::read(&p) else { continue };
                    let n = count_lines(&b);
                    if test {
                        f.test_c_lines += n;
                    } else if asm {
                        f.asm_lines += n;
                        f.asm_files += 1;
                    } else {
                        f.c_lines += n;
                        f.c_files += 1;
                    }
                } else if ext == "rs" && !test {
                    let Ok(text) = std::fs::read_to_string(&p) else { continue };
                    let total_asm = text.matches("asm!(").count();
                    let global = text.matches("global_asm!(").count();
                    f.global_asm += global;
                    f.asm += total_asm - global;
                    f.simd += text.matches("_mm_").count() + text.matches("_mm256_").count() + text.matches("_mm512_").count();
                    f.extern_c += text.matches("extern \"C\" {").count()
                        + text.matches("extern \"C\"{").count()
                        + text.matches("extern \"C-unwind\" {").count()
                        + text.matches("extern \"system\" {").count();
                    for (lname, kind) in link_attrs(&text) {
                        f.link_names.insert(lname.clone());
                        let framework = matches!(kind.as_deref(), Some("framework") | Some("raw-dylib"));
                        if !framework && !lname.is_empty() && !NOT_A_LINUX_LIBRARY.contains(&lname.to_ascii_lowercase().as_str()) {
                            f.system_libs.insert(lname);
                        }
                    }
                }
            }
        }
    }
    if let Some(br) = build_rs.as_ref() {
        let t = std::fs::read_to_string(br).unwrap_or_default();
        for (needle, tool) in [
            ("cc::", "a C compiler (cc crate)"),
            ("cc =", "a C compiler (cc crate)"),
            ("cmake::", "cmake"),
            ("cmake =", "cmake"),
            ("bindgen::", "bindgen (libclang)"),
            ("bindgen =", "bindgen (libclang)"),
            ("pkg_config::", "pkg-config"),
            ("pkg-config", "pkg-config"),
            ("\"perl\"", "perl"),
            ("\"nasm\"", "nasm"),
            ("\"make\"", "make"),
        ] {
            if t.contains(needle) {
                f.build_tools.insert(tool);
            }
        }
        f.network_in_build = t.contains("https://") || t.contains("http://");
    }
    for d in &build_deps {
        let tool = match d.as_str() {
            "cc" => Some("a C compiler (cc crate)"),
            "cmake" => Some("cmake"),
            "bindgen" | "bindgen-cli" => Some("bindgen (libclang)"),
            "pkg-config" => Some("pkg-config"),
            "perl" | "perlasm" => Some("perl"),
            "nasm" => Some("nasm"),
            _ => None,
        };
        if let Some(t) = tool {
            f.build_tools.insert(t);
        }
    }
    if let Some(l) = &f.links {
        if !LINKS_WITHOUT_C.contains(&l.as_str()) && !l.starts_with("aws_lc") && !l.starts_with("ring_core") {
            f.system_libs.insert(format!("{l} (via `links`)"));
        }
    }
    if matches!(name, "libc" | "dlib" | "errno" | "time" | "iana-time-zone") {
        // every other platform's link names, or a `#[link]` inside a doc example
        f.system_libs.clear();
    }
    f.class = if (f.c_files > 0 || f.asm_files > 0) && (build_rs.is_some() || f.links.is_some()) {
        Class::Compiled
    } else if !f.system_libs.is_empty() {
        Class::SystemBindings
    } else if f.global_asm > 0 || f.asm > 0 {
        Class::InlineAsm
    } else if f.extern_c >= 5 {
        Class::LibcDeclarations
    } else if f.simd > 0 {
        Class::Simd
    } else {
        Class::Pure
    };
    if f.proc_macro {
        // compiled for the build machine and run at compile time; never in the binary
        f.class = Class::Pure;
    }
    f
}

/// Every `#[link(...)]` attribute in a Rust source: (name, kind).
///
/// Finds `#[link(`, takes the balanced parenthesis (strings respected, so a
/// multi-line attribute works) and reads `name = "..."` and `kind = "..."`.
/// `#[link_name = "..."]` renames a symbol and is not a library, so it is
/// skipped.
fn link_attrs(text: &str) -> Vec<(String, Option<String>)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = text[i..].find("#[link(") {
        let open = i + p + "#[link".len(); // at the `(`
        let mut depth = 0usize;
        let mut j = open;
        let mut in_str = false;
        while j < b.len() {
            let c = b[j] as char;
            if in_str {
                if c == '"' && b[j - 1] != b'\\' {
                    in_str = false;
                }
            } else if c == '"' {
                in_str = true;
            } else if c == '(' {
                depth += 1;
            } else if c == ')' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            j += 1;
        }
        let inner = &text[(open + 1).min(text.len())..j.min(text.len())];
        let kv = |k: &str| -> Option<String> {
            // `name = "..."` with `name` a whole word (not `link_name`)
            let mut at = 0;
            while let Some(idx) = inner[at..].find(k) {
                let abs = at + idx;
                let whole_before = abs == 0 || inner[..abs].ends_with([' ', '(', ',']);
                let rest = inner[abs + k.len()..].trim_start();
                if whole_before && rest.starts_with('=') {
                    let rest = rest[1..].trim_start();
                    let rest = rest.strip_prefix('"')?;
                    return Some(rest.split('"').next().unwrap_or("").to_string());
                }
                at = abs + k.len();
            }
            None
        };
        let name = kv("name").unwrap_or_default();
        if !name.is_empty() {
            out.push((name, kv("kind")));
        }
        i = j;
    }
    out
}

/// `cargo metadata` for the family's workspace, used for versions, paths and
/// `links`. It unifies features over the whole workspace, so the *set* of
/// crates of a family is not taken from it.
fn metadata(ctx: &Ctx, fam: &Family) -> Value {
    // The family's features are passed so that its optional dependencies are
    // part of the resolve.
    let feats = fam.features.join(",");
    let mut args = vec!["metadata", "--format-version", "1", "--filter-platform", "x86_64-unknown-linux-gnu"];
    if !feats.is_empty() {
        args.push("--features");
        args.push(&feats);
    }
    let out = must(&ctx.root.join(fam.dir), "cargo", &args);
    serde_json::from_str(&out).expect("cargo metadata json")
}

/// The crates of one family's tree, normal and build dependencies only, with
/// the family's own features resolved (which `cargo tree -p` does and
/// `cargo metadata` does not). Returns `name@version` labels.
fn tree(ctx: &Ctx, fam: &Family) -> Vec<String> {
    let dir = ctx.root.join(fam.dir);
    let pkg = crate::build::pkg_name(&dir);
    let feats = fam.features.join(",");
    let mut args = vec![
        "tree".to_string(),
        "-p".to_string(),
        pkg,
        "-e".to_string(),
        "normal,build".to_string(),
        "--prefix".to_string(),
        "none".to_string(),
        "--format".to_string(),
        "{p}".to_string(),
    ];
    if !feats.is_empty() {
        args.push("--features".into());
        args.push(feats);
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = must(&dir, "cargo", &args);
    out.lines()
        .filter_map(|l| {
            let l = l.trim();
            let mut it = l.split(' ');
            let name = it.next()?;
            let ver = it.next()?.strip_prefix('v')?;
            Some(format!("{name}@{ver}"))
        })
        .collect()
}

struct Resolved {
    crates: BTreeMap<String, Facts>,
}

fn resolve(ctx: &Ctx, fam: &Family) -> Resolved {
    let m = metadata(ctx, fam);
    let dir = ctx.root.join(fam.dir);
    let set = tree(ctx, fam);
    let mut by_label: BTreeMap<String, &Value> = BTreeMap::new();
    let mut root_id = String::new();
    for p in m["packages"].as_array().expect("packages") {
        let name = p["name"].as_str().unwrap_or("");
        let ver = p["version"].as_str().unwrap_or("");
        by_label.insert(format!("{name}@{ver}"), p);
        if let Some(mp) = p["manifest_path"].as_str() {
            if Path::new(mp).parent() == Some(dir.as_path()) {
                root_id = p["id"].as_str().unwrap_or("").to_string();
            }
        }
    }
    let mut crates = BTreeMap::new();
    for label in &set {
        let Some(p) = by_label.get(label) else {
            eprintln!("  {}: {} is in the tree but not in the metadata", fam.name, label);
            continue;
        };
        let id = p["id"].as_str().unwrap_or("");
        if crates.contains_key(id) {
            continue;
        }
        let mp = Path::new(p["manifest_path"].as_str().expect("manifest"));
        let proc_macro = p["targets"]
            .as_array()
            .map(|t| t.iter().any(|t| t["kind"].as_array().map(|k| k.iter().any(|x| x == "proc-macro")).unwrap_or(false)))
            .unwrap_or(false);
        let mut build_deps = Vec::new();
        for t in p["targets"].as_array().unwrap_or(&Vec::new()) {
            let is_build_script = t["kind"].as_array().map(|k| k.iter().any(|x| x == "custom-build")).unwrap_or(false);
            if !is_build_script {
                continue;
            }
            for d in t["dependencies"].as_array().unwrap_or(&Vec::new()) {
                if d["kind"].as_array().map(|k| k.iter().any(|x| x == "build")).unwrap_or(false) {
                    build_deps.push(d["name"].as_str().unwrap_or("").to_string());
                }
            }
        }
        let links = p["links"].as_str().map(str::to_string);
        let f = inspect(mp.parent().unwrap(), p["name"].as_str().unwrap_or(""), p["version"].as_str().unwrap_or(""), id == root_id, links, build_deps, proc_macro);
        crates.insert(id.to_string(), f);
    }
    if crates.is_empty() {
        panic!("no crates resolved for {}", fam.name);
    }
    Resolved { crates }
}

pub fn run(ctx: &Ctx, fams: &[Family]) {
    let mut md = String::new();
    md.push_str("# What is not Rust, family by family\n\n");
    md.push_str(&format!(
        "Machine `{}`, {}. Each table lists the crates of the family's resolved tree (normal and build dependencies, with the family's features) that are not pure Rust, then the pure ones by name. ",
        crate::hostname(),
        crate::machine::one_line()
    ));
    md.push_str("\"compiles C/C++/asm\" means the crate ships C, C++ or assembly sources and a build script that compiles them; \"system library bindings\" means it links a library of the platform other than libc; \"libc declarations\" means `extern \"C\"` blocks that declare the platform's C functions; \"inline asm\" means `asm!` in Rust source, which rustc assembles. Counts are over all sources, including code for other platforms that is compiled out on Linux. Produced by `cargo run --release -p o3survey -- scan`.\n\n");
    // every non-pure crate → the families that pull it in
    let mut by_crate: BTreeMap<String, (Facts, BTreeSet<String>)> = BTreeMap::new();
    let mut json = serde_json::Map::new();
    for fam in fams {
        let r = resolve(ctx, fam);
        let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
        let mut nonpure: Vec<&Facts> = r.crates.values().filter(|f| f.class != Class::Pure).collect();
        nonpure.sort_by(|a, b| b.class.rank().cmp(&a.class.rank()).then(a.name.cmp(&b.name)));
        for f in r.crates.values() {
            *counts.entry(f.class.rank()).or_default() += 1;
        }
        for f in &nonpure {
            by_crate.entry(format!("{}@{}", f.name, f.version)).or_insert_with(|| ((**f).clone(), BTreeSet::new())).1.insert(fam.name.to_string());
        }
        let fam_json: Vec<Value> = r
            .crates
            .values()
            .map(|f| {
                serde_json::json!({
                    "name": f.name, "version": f.version, "class": f.class.label(),
                    "c_lines": f.c_lines, "asm_lines": f.asm_lines, "asm_bangs": f.asm + f.global_asm,
                    "extern_c": f.extern_c, "simd": f.simd, "links": f.links, "build_tools": f.build_tools, "why": f.why(),
                })
            })
            .collect();
        md.push_str(&format!(
            "## {} — `{}`{}\n\n",
            fam.name,
            fam.dir,
            if fam.features.is_empty() { String::new() } else { format!(" --features {}", fam.features.join(",")) }
        ));
        md.push_str(&format!(
            "{} crates: {} compiled C/C++/asm, {} bindings to system libraries, {} libc declarations, {} inline asm, {} SIMD intrinsics, {} pure.\n\n",
            r.crates.len(),
            counts.get(&5).copied().unwrap_or(0),
            counts.get(&4).copied().unwrap_or(0),
            counts.get(&3).copied().unwrap_or(0),
            counts.get(&2).copied().unwrap_or(0),
            counts.get(&1).copied().unwrap_or(0),
            counts.get(&0).copied().unwrap_or(0),
        ));
        if nonpure.is_empty() {
            md.push_str("Nothing that is not Rust.\n\n");
        } else {
            md.push_str("| crate | version | class | what is in it | what it is for |\n|---|---|---|---|---|\n");
            for f in &nonpure {
                md.push_str(&format!(
                    "| `{}`{} | {} | {} | {} | {} |\n",
                    f.name,
                    if f.root { " (the family)" } else { "" },
                    f.version,
                    f.class.label(),
                    f.why(),
                    note(&f.name).unwrap_or("")
                ));
            }
            md.push('\n');
        }
        let (macro_names, pure): (Vec<&Facts>, Vec<&Facts>) = r.crates.values().filter(|f| f.class == Class::Pure).partition(|f| f.proc_macro);
        let names = |v: &[&Facts]| v.iter().map(|f| f.name.clone()).collect::<Vec<_>>().join(", ");
        md.push_str(&format!("Pure Rust ({}): {}.\n\n", pure.len(), names(&pure)));
        if !macro_names.is_empty() {
            md.push_str(&format!(
                "Proc macros ({}; compiled for the build machine, run at compile time, never in the binary): {}.\n\n",
                macro_names.len(),
                names(&macro_names)
            ));
        }
        json.insert(fam.name.to_string(), Value::Array(fam_json));
    }
    md.push_str("# Every crate that is not pure Rust, and where it comes from\n\n");
    md.push_str("| crate | class | what is in it | what it is for | pulled in by |\n|---|---|---|---|---|\n");
    let mut rows: Vec<_> = by_crate.into_iter().collect();
    rows.sort_by(|a, b| b.1 .0.class.rank().cmp(&a.1 .0.class.rank()).then(a.1 .0.c_lines.cmp(&b.1 .0.c_lines)).then(a.0.cmp(&b.0)));
    for (label, (f, where_)) in &rows {
        md.push_str(&format!(
            "| `{label}` | {} | {} | {} | {} |\n",
            f.class.label(),
            f.why(),
            note(&f.name).unwrap_or(""),
            where_.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    std::fs::write(ctx.results.join("scan.md"), md).unwrap();
    std::fs::write(ctx.results.join("scan.json"), Value::Object(json).to_string()).unwrap();
    println!("wrote {}", ctx.results.join("scan.md").display());
}
