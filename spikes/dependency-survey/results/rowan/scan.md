# What is not Rust, family by family

Machine `rowan`, 11th Gen Intel(R) Core(TM) i5-1135G7 @ 2.40GHz (8 threads), Ubuntu 24.04.4 LTS, kernel 6.8.0-149-generic, rustc 1.100.1 (20ddd0171 2026-11-25). Each table lists the crates of the family's resolved tree (normal and build dependencies, with the family's features) that are not pure Rust, then the pure ones by name. "compiles C/C++/asm" means the crate ships C, C++ or assembly sources and a build script that compiles them; "system library bindings" means it links a library of the platform other than libc; "libc declarations" means `extern "C"` blocks that declare the platform's C functions; "inline asm" means `asm!` in Rust source, which rustc assembles. Counts are over all sources, including code for other platforms that is compiled out on Linux. Produced by `cargo run --release -p o3survey -- scan`.

## base — `families/base`

55 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 2 inline asm, 1 SIMD intrinsics, 50 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (46): f-base, anstream, anstyle-parse, anstyle-query, anstyle, bytes, cfg-if, clap, clap_builder, clap_lex, colorchoice, errno, heck, is_terminal_polyfill, itoa, lazy_static, lock_api, log, matchers, mio, nu-ansi-term, once_cell, parking_lot_core, pin-project-lite, proc-macro2, quote, regex-automata, regex-syntax, scopeguard, serde, serde_core, serde_json, sharded-slab, signal-hook-registry, smallvec, socket2, strsim, syn, thread_local, tokio, tracing-core, tracing-log, tracing-subscriber, tracing, unicode-ident, utf8parse.

Proc macros (4; compiled for the build machine, run at compile time, never in the binary): clap_derive, serde_derive, tokio-macros, tracing-attributes.

## postcard — `families/postcard`

21 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 0 inline asm, 0 SIMD intrinsics, 20 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |

Pure Rust (18): f-postcard, byteorder, cobs, hash32, heapless, lock_api, postcard, proc-macro2, quote, rustc_version, scopeguard, semver, serde, serde_core, spin, stable_deref_trait, thiserror, unicode-ident.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): serde_derive, thiserror-impl.

## rmp — `families/rmp`

12 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 0 inline asm, 0 SIMD intrinsics, 11 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |

Pure Rust (10): f-rmp, autocfg, num-traits, proc-macro2, quote, rmp-serde, rmp, serde, serde_core, unicode-ident.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): serde_derive.

## schemars — `families/schemars`

18 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 1 inline asm, 1 SIMD intrinsics, 15 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (12): f-schemars, dyn-clone, itoa, proc-macro2, quote, ref-cast, schemars, serde, serde_core, serde_derive_internals, serde_json, unicode-ident.

Proc macros (3; compiled for the build machine, run at compile time, never in the binary): ref-cast-impl, schemars_derive, serde_derive.

## redb — `families/redb`

3 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 0 inline asm, 1 SIMD intrinsics, 1 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `redb` | 5.0.1 | pure, SIMD intrinsics | other `#[link]` names (other platforms, or libc): kernel32; 1 `extern "C" { }` declaration blocks; 42 CPU-intrinsic calls |  |

Pure Rust (1): f-redb.

## fjall — `families/fjall`

43 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 3 inline asm, 4 SIMD intrinsics, 35 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `twox-hash` | 2.1.5 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `hashbrown` | 0.14.5 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.16.1 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `xxhash-rust` | 0.8.21 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |

Pure Rust (34): f-fjall, bitflags, byteorder-lite, byteview, cfg-if, compare, crossbeam-epoch, crossbeam-skiplist, crossbeam-utils, dashmap, equivalent, fastrand, fjall, flume, interval-heap, lock_api, log, lsm-tree, lz4_flex, once_cell, parking_lot_core, proc-macro2, quick_cache, quote, rustc-hash, scopeguard, self_cell, sfa, smallvec, spin, syn, tempfile, unicode-ident, varint-rs.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): enum_dispatch.

## tantivy — `families/tantivy`

122 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 6 inline asm, 9 SIMD intrinsics, 104 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `zstd-sys` | 2.2.0+zstd.1.6.0 | compiles C/C++/asm | 81522 lines of C/C++ in 101 files; 766 lines of assembly in 1 file; build needs: a C compiler (cc crate), bindgen (libclang), cmake, pkg-config; links the system libraries zstd (via `links`); 479 `extern "C" { }` declaration blocks; build script names a URL | the zstd compression library in C (Facebook), vendored and compiled. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `getrandom` | 0.3.4 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 11 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `minimal-lexical` | 0.2.1 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `tantivy-bitpacker` | 0.27.0 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `bitpacking` | 0.9.3 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `ppv-lite86` | 0.2.21 | pure, SIMD intrinsics | 184 CPU-intrinsic calls |  |
| `rand` | 0.9.5 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (96): f-tantivy, arc-swap, autocfg, bitflags, bon, byteorder, cc, census, cfg-if, crossbeam-channel, crossbeam-deque, crossbeam-epoch, crossbeam-utils, crunchy, darling, darling_core, datasketches, deranged, downcast-rs, either, erased-serde, fastdivide, fastrand, find-msvc-tools, fnv, foldhash, frostem, fs4, futures-core, futures-task, futures-util, htmlescape, ident_case, inventory, itertools, itoa, jobserver, levenshtein_automata, log, lru, lz4_flex, measure_time, memmap2, murmurhash32, nom, num-conv, num-traits, once_cell, oneshot, ordered-float, ownedbytes, pin-project-lite, pkg-config, powerfmt, prettyplease, proc-macro2, quote, rand_chacha, rand_core, rayon-core, rayon, regex-automata, regex-syntax, regex, rustc-hash, serde-tuple-vec-map, serde, serde_core, serde_json, shlex, sketches-ddsketch, slab, smallvec, stable_deref_trait, strsim, tantivy-columnar, tantivy-common, tantivy-fst, tantivy-query-grammar, tantivy-sstable, tantivy-stacker, tantivy-tokenizer-api, tantivy, tempfile, thiserror, time-core, time, typeid, typetag, unicode-ident, unwrap-infallible, utf8-ranges, uuid, zerocopy, zstd-safe, zstd.

Proc macros (8; compiled for the build machine, run at compile time, never in the binary): async-trait, bon-macros, darling_macro, futures-macro, rustversion, serde_derive, thiserror-impl, typetag-impl.

## tantivy-pure — `families/tantivy-pure`

114 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 6 inline asm, 9 SIMD intrinsics, 97 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `getrandom` | 0.3.4 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 11 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `minimal-lexical` | 0.2.1 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `tantivy-bitpacker` | 0.27.0 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `bitpacking` | 0.9.3 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `ppv-lite86` | 0.2.21 | pure, SIMD intrinsics | 184 CPU-intrinsic calls |  |
| `rand` | 0.9.5 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (89): f-tantivy-pure, arc-swap, autocfg, bitflags, bon, byteorder, census, cfg-if, crossbeam-channel, crossbeam-deque, crossbeam-epoch, crossbeam-utils, crunchy, darling, darling_core, datasketches, deranged, downcast-rs, either, erased-serde, fastdivide, fastrand, fnv, foldhash, frostem, fs4, futures-core, futures-task, futures-util, htmlescape, ident_case, inventory, itertools, itoa, levenshtein_automata, log, lru, lz4_flex, measure_time, memmap2, murmurhash32, nom, num-conv, num-traits, once_cell, oneshot, ordered-float, ownedbytes, pin-project-lite, powerfmt, prettyplease, proc-macro2, quote, rand_chacha, rand_core, rayon-core, rayon, regex-automata, regex-syntax, regex, rustc-hash, serde-tuple-vec-map, serde, serde_core, serde_json, sketches-ddsketch, slab, smallvec, stable_deref_trait, strsim, tantivy-columnar, tantivy-common, tantivy-fst, tantivy-query-grammar, tantivy-sstable, tantivy-stacker, tantivy-tokenizer-api, tantivy, tempfile, thiserror, time-core, time, typeid, typetag, unicode-ident, unwrap-infallible, utf8-ranges, uuid, zerocopy.

Proc macros (8; compiled for the build machine, run at compile time, never in the binary): async-trait, bon-macros, darling_macro, futures-macro, rustversion, serde_derive, thiserror-impl, typetag-impl.

## vte — `families/vte`

4 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 0 libc declarations, 0 inline asm, 1 SIMD intrinsics, 3 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (3): f-vte, arrayvec, vte.

## rustix-default — `families/rustix-default`

4 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 0 libc declarations, 1 inline asm, 1 SIMD intrinsics, 2 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |

Pure Rust (2): f-rustix-default, bitflags.

## rustix-libc — `families/rustix-libc`

5 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 1 inline asm, 1 SIMD intrinsics, 2 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |

Pure Rust (2): f-rustix-libc, bitflags.

## landlock-seccompiler — `families/landlock-seccompiler`

13 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 0 inline asm, 0 SIMD intrinsics, 11 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |

Pure Rust (9): f-landlock-seccompiler, enumflags2, landlock, proc-macro2, quote, seccompiler, syn, thiserror, unicode-ident.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): enumflags2_derive, thiserror-impl.

## portable-pty — `families/portable-pty`

19 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 0 inline asm, 0 SIMD intrinsics, 18 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |

Pure Rust (17): f-portable-pty, anyhow, bitflags, cfg-if, cfg_aliases, downcast-rs, filedescriptor, log, nix, portable-pty, proc-macro2, quote, serial2, shell-words, syn, thiserror, unicode-ident.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): thiserror-impl.

## http-hyper-rustls-ring — `families/http-hyper-rustls-ring`

45 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 3 libc declarations, 1 inline asm, 1 SIMD intrinsics, 39 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `httparse` | 1.10.1 | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  |

Pure Rust (38): f-http-hyper-rustls-ring, atomic-waker, bytes, cc, cfg-if, find-msvc-tools, futures-channel, futures-core, futures-task, futures-util, http-body-util, http-body, http, httpdate, hyper-util, hyper, itoa, mio, once_cell, pin-project-lite, proc-macro2, quote, rustls-pki-types, rustls-webpki, rustls, shlex, smallvec, socket2, subtle, tokio-rustls, tokio, tower-service, tracing-core, tracing, try-lock, unicode-ident, untrusted, want.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): tokio-macros.

## http-reqwest-default — `families/http-reqwest-default`

105 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 2 inline asm, 4 SIMD intrinsics, 96 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `aws-lc-sys` | 0.47.0 | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `encoding_rs` | 0.8.44 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `httparse` | 1.10.1 | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  |
| `simdutf8` | 0.1.5 | pure, SIMD intrinsics | 100 CPU-intrinsic calls |  |

Pure Rust (89): f-http-reqwest-default, atomic-waker, aws-lc-rs, bitflags, bytes, cc, cfg-if, cmake, core_detect, dunce, equivalent, find-msvc-tools, fnv, form_urlencoded, fs_extra, futures-channel, futures-core, futures-sink, futures-task, futures-util, h2, http-body-util, http-body, http, hyper-rustls, hyper-util, hyper, icu_collections, icu_locale_core, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, idna, idna_adapter, indexmap, ipnet, itoa, jobserver, litemap, log, mime, mio, once_cell, openssl-probe, percent-encoding, pin-project-lite, pkg-config, potential_utf, proc-macro2, quote, reqwest, rustls-native-certs, rustls-pki-types, rustls-platform-verifier, rustls-webpki, rustls, scopeguard, shlex, slab, smallvec, socket2, stable_deref_trait, subtle, sync_wrapper, synstructure, tinystr, tokio-rustls, tokio-util, tokio, tower-http, tower-layer, tower-service, tower, tracing-core, tracing, try-lock, unicode-ident, untrusted, url, utf8_iter, utf_types, want, writeable, yoke, zerofrom, zerotrie, zerovec.

Proc macros (7; compiled for the build machine, run at compile time, never in the binary): displaydoc, multiversion_no_op, rustversion, tokio-macros, yoke-derive, zerofrom-derive, zerovec-derive.

## http-reqwest-ring — `families/http-reqwest-ring`

100 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 3 libc declarations, 2 inline asm, 4 SIMD intrinsics, 90 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `encoding_rs` | 0.8.44 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `httparse` | 1.10.1 | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  |
| `simdutf8` | 0.1.5 | pure, SIMD intrinsics | 100 CPU-intrinsic calls |  |

Pure Rust (83): f-http-reqwest-ring, atomic-waker, bitflags, bytes, cc, cfg-if, core_detect, equivalent, find-msvc-tools, fnv, form_urlencoded, futures-channel, futures-core, futures-sink, futures-task, futures-util, h2, http-body-util, http-body, http, hyper-rustls, hyper-util, hyper, icu_collections, icu_locale_core, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, idna, idna_adapter, indexmap, ipnet, itoa, litemap, log, mime, mio, once_cell, openssl-probe, percent-encoding, pin-project-lite, potential_utf, proc-macro2, quote, reqwest, rustls-native-certs, rustls-pki-types, rustls-platform-verifier, rustls-webpki, rustls, scopeguard, shlex, slab, smallvec, socket2, stable_deref_trait, subtle, sync_wrapper, synstructure, tinystr, tokio-rustls, tokio-util, tokio, tower-http, tower-layer, tower-service, tower, tracing-core, tracing, try-lock, unicode-ident, untrusted, url, utf8_iter, utf_types, want, writeable, yoke, zerofrom, zerotrie, zerovec.

Proc macros (7; compiled for the build machine, run at compile time, never in the binary): displaydoc, multiversion_no_op, rustversion, tokio-macros, yoke-derive, zerofrom-derive, zerovec-derive.

## tls-ring — `crypto-bench` --features ring

44 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 3 libc declarations, 3 inline asm, 2 SIMD intrinsics, 35 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (33): crypto-bench, bytes, cc, cfg-if, cfg_aliases, find-msvc-tools, lru-slab, mio, once_cell, pin-project-lite, proc-macro2, quinn-proto, quinn-udp, quinn, quote, rand_core, rand_pcg, rustc-hash, rustls-pemfile, rustls-pki-types, rustls-webpki, rustls, shlex, slab, socket2, subtle, thiserror, tinyvec, tokio, tracing-core, tracing, unicode-ident, untrusted.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): thiserror-impl, tokio-macros.

## tls-aws-lc-rs — `crypto-bench` --features aws-lc-rs

50 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 3 inline asm, 2 SIMD intrinsics, 42 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `aws-lc-sys` | 0.47.0 | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (40): crypto-bench, aws-lc-rs, bytes, cc, cfg-if, cfg_aliases, cmake, dunce, find-msvc-tools, fs_extra, jobserver, lru-slab, mio, once_cell, pin-project-lite, pkg-config, proc-macro2, quinn-proto, quinn-udp, quinn, quote, rand_core, rand_pcg, rustc-hash, rustls-pemfile, rustls-pki-types, rustls-webpki, rustls, shlex, slab, socket2, subtle, thiserror, tinyvec, tokio, tracing-core, tracing, unicode-ident, untrusted, untrusted.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): thiserror-impl, tokio-macros.

## tls-rustcrypto — `crypto-bench` --features rustcrypto

101 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 3 libc declarations, 5 inline asm, 6 SIMD intrinsics, 86 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `aes` | 0.9.4 | pure, SIMD intrinsics | 99 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.9.1 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `polyval` | 0.7.3 | pure, SIMD intrinsics | 27 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (82): crypto-bench, aead, aes-gcm, autocfg, base16ct, base64ct, block-buffer, bytes, cc, cfg-if, cfg_aliases, chacha20poly1305, cipher, const-oid, cpubits, crypto-bigint, crypto-common, crypto-primes, ctr, ctutils, der, digest, ecdsa, ed25519-dalek, ed25519, elliptic-curve, ff, find-msvc-tools, ghash, group, hkdf, hmac, hybrid-array, inout, lru-slab, mio, num-traits, once_cell, p256, p384, pem-rfc7468, pin-project-lite, pkcs1, pkcs8, primefield, primeorder, proc-macro2, quinn-proto, quinn-udp, quinn, quote, rand_core, rand_pcg, rfc6979, rsa, rustc-hash, rustc_version, rustls-pemfile, rustls-pki-types, rustls-rustcrypto, rustls-webpki, rustls, sec1, semver, shlex, signature, slab, socket2, spki, subtle, syn, thiserror, tinyvec, tokio, tracing-core, tracing, typenum, unicode-ident, universal-hash, untrusted, wnaf, x25519-dalek.

Proc macros (4; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive, paste, thiserror-impl, tokio-macros.

## tls-rustcrypto-tls-only — `crypto-bench` --features rustcrypto-tls-only

96 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 5 inline asm, 6 SIMD intrinsics, 83 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `aes` | 0.9.4 | pure, SIMD intrinsics | 99 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.9.1 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `polyval` | 0.7.3 | pure, SIMD intrinsics | 27 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (79): crypto-bench, aead, aes-gcm, autocfg, base16ct, base64ct, block-buffer, bytes, cfg-if, cfg_aliases, chacha20poly1305, cipher, const-oid, cpubits, crypto-bigint, crypto-common, crypto-primes, ctr, ctutils, der, digest, ecdsa, ed25519-dalek, ed25519, elliptic-curve, ff, ghash, group, hkdf, hmac, hybrid-array, inout, lru-slab, mio, num-traits, once_cell, p256, p384, pem-rfc7468, pin-project-lite, pkcs1, pkcs8, primefield, primeorder, proc-macro2, quinn-proto, quinn-udp, quinn, quote, rand_core, rand_pcg, rfc6979, rsa, rustc-hash, rustc_version, rustls-pemfile, rustls-pki-types, rustls-rustcrypto, rustls-webpki, rustls, sec1, semver, signature, slab, socket2, spki, subtle, syn, thiserror, tinyvec, tokio, tracing-core, tracing, typenum, unicode-ident, universal-hash, untrusted, wnaf, x25519-dalek.

Proc macros (4; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive, paste, thiserror-impl, tokio-macros.

## prims — `prims-bench` --features rc-fast

65 crates: 2 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 5 inline asm, 6 SIMD intrinsics, 50 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `aws-lc-sys` | 0.47.0 | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. |
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `aes` | 0.9.4 | pure, SIMD intrinsics | 99 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.9.1 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `polyval` | 0.7.3 | pure, SIMD intrinsics | 27 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (49): prims-bench, aead, aes-gcm, autocfg, aws-lc-rs, block-buffer, cc, cfg-if, chacha20poly1305, cipher, cmake, cpubits, crypto-common, ctr, ctutils, digest, dunce, ed25519-dalek, ed25519, find-msvc-tools, fs_extra, ghash, hybrid-array, inout, jobserver, keccak, kem, ml-kem, module-lattice, num-traits, pkg-config, proc-macro2, quote, rand_core, rustc_version, semver, sha3, shake, shlex, signature, sponge-cursor, subtle, syn, typenum, unicode-ident, universal-hash, untrusted, untrusted, x25519-dalek.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive.

## prims-slow — `prims-bench`

65 crates: 2 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 5 inline asm, 6 SIMD intrinsics, 50 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `aws-lc-sys` | 0.47.0 | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. |
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `aes` | 0.9.4 | pure, SIMD intrinsics | 99 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.9.1 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `polyval` | 0.7.3 | pure, SIMD intrinsics | 27 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (49): prims-bench, aead, aes-gcm, autocfg, aws-lc-rs, block-buffer, cc, cfg-if, chacha20poly1305, cipher, cmake, cpubits, crypto-common, ctr, ctutils, digest, dunce, ed25519-dalek, ed25519, find-msvc-tools, fs_extra, ghash, hybrid-array, inout, jobserver, keccak, kem, ml-kem, module-lattice, num-traits, pkg-config, proc-macro2, quote, rand_core, rustc_version, semver, sha3, shake, shlex, signature, sponge-cursor, subtle, syn, typenum, unicode-ident, universal-hash, untrusted, untrusted, x25519-dalek.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive.

## prims-native — `prims-bench` --features rc-fast

65 crates: 2 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 5 inline asm, 6 SIMD intrinsics, 50 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `aws-lc-sys` | 0.47.0 | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. |
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `aes` | 0.9.4 | pure, SIMD intrinsics | 99 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.9.1 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `polyval` | 0.7.3 | pure, SIMD intrinsics | 27 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (49): prims-bench, aead, aes-gcm, autocfg, aws-lc-rs, block-buffer, cc, cfg-if, chacha20poly1305, cipher, cmake, cpubits, crypto-common, ctr, ctutils, digest, dunce, ed25519-dalek, ed25519, find-msvc-tools, fs_extra, ghash, hybrid-array, inout, jobserver, keccak, kem, ml-kem, module-lattice, num-traits, pkg-config, proc-macro2, quote, rand_core, rustc_version, semver, sha3, shake, shlex, signature, sponge-cursor, subtle, syn, typenum, unicode-ident, universal-hash, untrusted, untrusted, x25519-dalek.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive.

## prims-slow-native — `prims-bench`

65 crates: 2 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 5 inline asm, 6 SIMD intrinsics, 50 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `aws-lc-sys` | 0.47.0 | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. |
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `aes` | 0.9.4 | pure, SIMD intrinsics | 99 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.9.1 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `polyval` | 0.7.3 | pure, SIMD intrinsics | 27 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (49): prims-bench, aead, aes-gcm, autocfg, aws-lc-rs, block-buffer, cc, cfg-if, chacha20poly1305, cipher, cmake, cpubits, crypto-common, ctr, ctutils, digest, dunce, ed25519-dalek, ed25519, find-msvc-tools, fs_extra, ghash, hybrid-array, inout, jobserver, keccak, kem, ml-kem, module-lattice, num-traits, pkg-config, proc-macro2, quote, rand_core, rustc_version, semver, sha3, shake, shlex, signature, sponge-cursor, subtle, syn, typenum, unicode-ident, universal-hash, untrusted, untrusted, x25519-dalek.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive.

## keys-rustcrypto — `families/keys-rustcrypto`

58 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 5 inline asm, 4 SIMD intrinsics, 47 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.9.1 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (45): f-keys-rustcrypto, aead, autocfg, base16ct, base64ct, block-buffer, cfg-if, chacha20poly1305, cipher, const-oid, crypto-common, ctutils, der, digest, ed25519-dalek, ed25519, hybrid-array, inout, keccak, kem, ml-kem, module-lattice, num-traits, pem-rfc7468, pkcs8, proc-macro2, quote, rand_core, rustc_version, sec1, semver, sha3, shake, signature, spki, sponge-cursor, ssh-cipher, ssh-encoding, ssh-key, subtle, syn, typenum, unicode-ident, universal-hash, x25519-dalek.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive, ssh-derive.

## ssh-ring — `ssh-bench` --features ring

81 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 3 libc declarations, 6 inline asm, 4 SIMD intrinsics, 67 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `russh-cryptovec` | 0.66.0 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | Rust; an inline `asm!` barrier so the compiler cannot optimise away zeroising. |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (61): ssh-bench, base16ct, base64ct, bitflags, block-buffer, byteorder, bytes, cc, cfg-if, cfg_aliases, cipher, const-oid, crypto-common, ctutils, data-encoding, der, digest, ed25519-dalek, ed25519, find-msvc-tools, futures-channel, futures-core, futures-executor, futures-io, futures-sink, futures-task, futures-util, futures, hex-literal, hybrid-array, inout, log, mio, nix, once_cell, pem-rfc7468, pin-project-lite, pkcs8, proc-macro2, quote, rand_core, russh-util, russh, rustc_version, sec1, semver, shlex, signature, slab, socket2, spki, ssh-cipher, ssh-encoding, ssh-key, subtle, syn, thiserror, tokio, typenum, unicode-ident, untrusted.

Proc macros (6; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive, delegate, enum_dispatch, futures-macro, thiserror-impl, tokio-macros.

## ssh-aws-lc-rs — `ssh-bench` --features aws-lc-rs

85 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 6 inline asm, 4 SIMD intrinsics, 72 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `aws-lc-sys` | 0.47.0 | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `russh-cryptovec` | 0.66.0 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | Rust; an inline `asm!` barrier so the compiler cannot optimise away zeroising. |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (66): ssh-bench, aws-lc-rs, base16ct, base64ct, bitflags, block-buffer, byteorder, bytes, cc, cfg-if, cfg_aliases, cipher, cmake, const-oid, crypto-common, ctutils, data-encoding, der, digest, dunce, ed25519-dalek, ed25519, find-msvc-tools, fs_extra, futures-channel, futures-core, futures-executor, futures-io, futures-sink, futures-task, futures-util, futures, hex-literal, hybrid-array, inout, jobserver, log, mio, nix, once_cell, pem-rfc7468, pin-project-lite, pkcs8, pkg-config, proc-macro2, quote, rand_core, russh-util, russh, rustc_version, sec1, semver, shlex, signature, slab, socket2, spki, ssh-cipher, ssh-encoding, ssh-key, subtle, syn, thiserror, tokio, typenum, unicode-ident.

Proc macros (6; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive, delegate, enum_dispatch, futures-macro, thiserror-impl, tokio-macros.

## rmcp — `families/rmcp`

76 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 4 inline asm, 3 SIMD intrinsics, 67 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (57): f-rmcp, autocfg, block-buffer, bytes, cfg-if, chrono, const-oid, crypto-common, darling, darling_core, digest, dyn-clone, equivalent, futures-channel, futures-core, futures-executor, futures-io, futures-sink, futures-task, futures-util, futures, hybrid-array, ident_case, indexmap, itoa, jiff-core, jiff, mio, num-traits, once_cell, percent-encoding, pin-project-lite, proc-macro2, quote, ref-cast, rmcp, schemars, serde, serde_core, serde_derive_internals, serde_json, slab, socket2, strsim, syn, thiserror, tinyvec, tokio-stream, tokio-util, tokio, tracing-core, tracing, typenum, unicode-general-category, unicode-ident, unicode-normalization, uuid.

Proc macros (10; compiled for the build machine, run at compile time, never in the binary): darling_macro, futures-macro, pastey, ref-cast-impl, rmcp-macros, schemars_derive, serde_derive, thiserror-impl, tokio-macros, tracing-attributes.

## gix — `families/gix`

132 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 4 inline asm, 9 SIMD intrinsics, 116 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `signal-hook` | 0.4.6 | compiles C/C++/asm | 57 lines of C/C++ in 1 file; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | a few dozen lines of C to forward a signal into a pipe safely (gix and alacritty_terminal pull it in). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `zlib-rs` | 0.6.9 | inline asm | 8 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 4 `extern "C" { }` declaration blocks | zlib reimplemented in pure Rust; flate2's Rust backend since 2025. Nothing non-Rust. |
| `bstr` | 1.14.0 | pure, SIMD intrinsics | 18 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `faster-hex` | 2.1.0 | pure, SIMD intrinsics | 356 CPU-intrinsic calls |  |
| `hashbrown` | 0.14.5 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.16.1 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `sha1dc` | 0.1.5 | pure, SIMD intrinsics | 392 CPU-intrinsic calls |  |

Pure Rust (114): f-gix, allocator-api2, arc-swap, arrayvec, bitflags, bytes, bytesize, cfg-if, clru, crossbeam-channel, crossbeam-deque, crossbeam-epoch, crossbeam-queue, crossbeam-utils, crossbeam, dashmap, dua-core, equivalent, errno, fastrand, filetime, fnv, foldhash, gix-actor, gix-archive, gix-attributes, gix-bitmap, gix-blame, gix-chunk, gix-command, gix-commitgraph, gix-config-value, gix-config, gix-credentials, gix-date, gix-diff, gix-dir, gix-discover, gix-encoding, gix-error, gix-filter, gix-fs, gix-glob, gix-hash, gix-hashtable, gix-ignore, gix-imara-diff, gix-index, gix-lock, gix-mailmap, gix-merge, gix-negotiate, gix-note, gix-object, gix-odb, gix-pack, gix-packetline, gix-parallel, gix-path, gix-pathspec, gix-prompt, gix-protocol, gix-quote, gix-ref, gix-refspec, gix-revision, gix-revwalk, gix-sec, gix-shallow, gix-status, gix-submodule, gix-tempfile, gix-trace, gix-transport, gix-traverse, gix-url, gix-utils, gix-validate, gix-worktree-state, gix-worktree-stream, gix-worktree, gix-zlib, gix, human_format, io-close, itoa, jiff-core, jiff, lock_api, lock_api, memmap2, nonempty, once_cell, parking_lot, parking_lot_core, parking_lot_core, percent-encoding, proc-macro2, prodash, quote, regex-automata, regex-syntax, regex, same-file, scopeguard, signal-hook-registry, smallvec, tempfile, tinyvec, uluru, unicode-bom, unicode-ident, unicode-normalization, walkdir.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): gix-macros, rustversion.

## md-diff — `families/md-diff`

9 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 0 libc declarations, 0 inline asm, 3 SIMD intrinsics, 6 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `pulldown-cmark` | 0.13.6 | pure, SIMD intrinsics | 11 CPU-intrinsic calls |  |
| `pulldown-cmark-escape` | 0.11.0 | pure, SIMD intrinsics | 5 CPU-intrinsic calls |  |

Pure Rust (6): f-md-diff, bitflags, getopts, similar, unicase, unicode-width.

## highlight-onig — `families/highlight-onig`

47 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 1 inline asm, 5 SIMD intrinsics, 39 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `onig_sys` | 69.9.3 | compiles C/C++/asm | 96380 lines of C/C++ in 87 files; build needs: a C compiler (cc crate), bindgen (libclang), pkg-config; links the system libraries onig (via `links`); 196 `extern "C" { }` declaration blocks | Oniguruma, the regular-expression engine in C that syntect uses by default. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `simd-adler32` | 0.3.10 | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  |

Pure Rust (37): f-highlight-onig, adler2, bincode, bitflags, cc, cfg-if, deranged, equivalent, find-msvc-tools, flate2, fnv, indexmap, itoa, linked-hash-map, miniz_oxide, num-conv, once_cell, onig, pkg-config, plist, powerfmt, proc-macro2, quick-xml, quote, regex-syntax, same-file, serde, serde_core, serde_json, shlex, syntect, thiserror, time-core, time, unicode-ident, walkdir, yaml-rust.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): serde_derive, thiserror-impl.

## highlight-fancy — `families/highlight-fancy`

45 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 1 inline asm, 6 SIMD intrinsics, 37 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `simd-adler32` | 0.3.10 | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  |

Pure Rust (35): f-highlight-fancy, adler2, bincode, bit-set, bit-vec, cfg-if, deranged, equivalent, fancy-regex, flate2, fnv, indexmap, itoa, linked-hash-map, miniz_oxide, num-conv, once_cell, plist, powerfmt, proc-macro2, quick-xml, quote, regex-automata, regex-syntax, same-file, serde, serde_core, serde_json, syntect, thiserror, time-core, time, unicode-ident, walkdir, yaml-rust.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): serde_derive, thiserror-impl.

## highlight-tree-sitter — `families/highlight-tree-sitter`

28 crates: 3 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 1 inline asm, 3 SIMD intrinsics, 20 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `tree-sitter` | 0.27.2 | compiles C/C++/asm | 24172 lines of C/C++ in 75 files; build needs: a C compiler (cc crate), bindgen (libclang); links the system libraries tree-sitter (via `links`); 154 `extern "C" { }` declaration blocks | the tree-sitter parser runtime in C (generated from grammar.js). |
| `tree-sitter-language` | 0.1.9 | compiles C/C++/asm | 267 lines of C/C++ in 13 files; links the system libraries tree-sitter-language (via `links`) | C glue for a tree-sitter grammar's ABI. |
| `tree-sitter-rust` | 0.24.2 | compiles C/C++/asm | 206979 lines of C/C++ in 5 files; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | the Rust grammar for tree-sitter: a parser table generated into C. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (19): f-highlight-tree-sitter, cc, equivalent, find-msvc-tools, foldhash, indexmap, itoa, proc-macro2, quote, regex-automata, regex-syntax, regex, serde_core, serde_json, shlex, streaming-iterator, thiserror, tree-sitter-highlight, unicode-ident.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): thiserror-impl.

## compress-lz4 — `families/compress-lz4`

3 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 0 libc declarations, 1 inline asm, 0 SIMD intrinsics, 2 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `twox-hash` | 2.1.5 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |

Pure Rust (2): f-compress-lz4, lz4_flex.

## compress-zstd — `families/compress-zstd`

10 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 0 inline asm, 0 SIMD intrinsics, 8 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `zstd-sys` | 2.2.0+zstd.1.6.0 | compiles C/C++/asm | 81522 lines of C/C++ in 101 files; 766 lines of assembly in 1 file; build needs: a C compiler (cc crate), bindgen (libclang), cmake, pkg-config; links the system libraries zstd (via `links`); 479 `extern "C" { }` declaration blocks; build script names a URL | the zstd compression library in C (Facebook), vendored and compiled. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |

Pure Rust (8): f-compress-zstd, cc, find-msvc-tools, jobserver, pkg-config, shlex, zstd-safe, zstd.

## compress-ruzstd — `families/compress-ruzstd`

3 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 0 libc declarations, 1 inline asm, 0 SIMD intrinsics, 2 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `twox-hash` | 2.1.5 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |

Pure Rust (2): f-compress-ruzstd, ruzstd.

## tests — `families/tests`

77 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 5 inline asm, 4 SIMD intrinsics, 65 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `alloca` | 0.4.0 | compiles C/C++/asm | 16 lines of C/C++ in 1 file; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | 16 lines of C for stack allocation; a dependency of proptest (test code only). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `half` | 2.7.1 | inline asm | 12 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |

Pure Rust (63): f-tests, anes, anstyle, autocfg, bit-set, bit-vec, bitflags, cast, cc, cfg-if, ciborium-io, ciborium-ll, ciborium, clap, clap_builder, clap_lex, console, core_detect, criterion-plot, criterion, crossbeam-deque, crossbeam-epoch, crossbeam-utils, either, fastrand, find-msvc-tools, fnv, insta, itertools, itoa, num-traits, once_cell, oorandom, page_size, plotters-backend, plotters-svg, plotters, proc-macro2, proptest, quick-error, quote, rand_core, rand_xorshift, rayon-core, rayon, regex-automata, regex-syntax, regex, rusty-fork, same-file, serde, serde_core, serde_json, shlex, similar, syn, tempfile, tinytemplate, unarray, unicode-ident, wait-timeout, walkdir, zerocopy.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): serde_derive, zerocopy-derive.

## lib-compress — `lib-bench` --features zstd,lz4,ruzstd

13 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 1 libc declarations, 1 inline asm, 0 SIMD intrinsics, 10 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `zstd-sys` | 2.2.0+zstd.1.6.0 | compiles C/C++/asm | 81522 lines of C/C++ in 101 files; 766 lines of assembly in 1 file; build needs: a C compiler (cc crate), bindgen (libclang), cmake, pkg-config; links the system libraries zstd (via `links`); 479 `extern "C" { }` declaration blocks; build script names a URL | the zstd compression library in C (Facebook), vendored and compiled. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `twox-hash` | 2.1.5 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |

Pure Rust (10): lib-bench, cc, find-msvc-tools, jobserver, lz4_flex, pkg-config, ruzstd, shlex, zstd-safe, zstd.

## lib-highlight-onig — `lib-bench` --features onig

48 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 1 inline asm, 5 SIMD intrinsics, 39 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `onig_sys` | 69.9.3 | compiles C/C++/asm | 96380 lines of C/C++ in 87 files; build needs: a C compiler (cc crate), bindgen (libclang), pkg-config; links the system libraries onig (via `links`); 196 `extern "C" { }` declaration blocks | Oniguruma, the regular-expression engine in C that syntect uses by default. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `simd-adler32` | 0.3.10 | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  |

Pure Rust (37): lib-bench, adler2, bincode, bitflags, cc, cfg-if, deranged, equivalent, find-msvc-tools, flate2, fnv, indexmap, itoa, linked-hash-map, miniz_oxide, num-conv, once_cell, onig, pkg-config, plist, powerfmt, proc-macro2, quick-xml, quote, regex-syntax, same-file, serde, serde_core, serde_json, shlex, syntect, thiserror, time-core, time, unicode-ident, walkdir, yaml-rust.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): serde_derive, thiserror-impl.

## lib-highlight-fancy — `lib-bench` --features fancy

46 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 1 inline asm, 6 SIMD intrinsics, 37 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `simd-adler32` | 0.3.10 | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  |

Pure Rust (35): lib-bench, adler2, bincode, bit-set, bit-vec, cfg-if, deranged, equivalent, fancy-regex, flate2, fnv, indexmap, itoa, linked-hash-map, miniz_oxide, num-conv, once_cell, plist, powerfmt, proc-macro2, quick-xml, quote, regex-automata, regex-syntax, same-file, serde, serde_core, serde_json, syntect, thiserror, time-core, time, unicode-ident, walkdir, yaml-rust.

Proc macros (2; compiled for the build machine, run at compile time, never in the binary): serde_derive, thiserror-impl.

## lib-highlight-ts — `lib-bench` --features ts

29 crates: 3 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 1 inline asm, 3 SIMD intrinsics, 20 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `tree-sitter` | 0.27.2 | compiles C/C++/asm | 24172 lines of C/C++ in 75 files; build needs: a C compiler (cc crate), bindgen (libclang); links the system libraries tree-sitter (via `links`); 154 `extern "C" { }` declaration blocks | the tree-sitter parser runtime in C (generated from grammar.js). |
| `tree-sitter-language` | 0.1.9 | compiles C/C++/asm | 267 lines of C/C++ in 13 files; links the system libraries tree-sitter-language (via `links`) | C glue for a tree-sitter grammar's ABI. |
| `tree-sitter-rust` | 0.24.2 | compiles C/C++/asm | 206979 lines of C/C++ in 5 files; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | the Rust grammar for tree-sitter: a parser table generated into C. |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (19): lib-bench, cc, equivalent, find-msvc-tools, foldhash, indexmap, itoa, proc-macro2, quote, regex-automata, regex-syntax, regex, serde_core, serde_json, shlex, streaming-iterator, thiserror, tree-sitter-highlight, unicode-ident.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): thiserror-impl.

## gui-egui — `families/gui-egui`

282 crates: 1 compiled C/C++/asm, 3 bindings to system libraries, 4 libc declarations, 8 inline asm, 15 SIMD intrinsics, 251 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `wayland-backend` | 0.3.17 | compiles C/C++/asm | 38 lines of C/C++ in 2 files; build needs: a C compiler (cc crate); 2 `extern "C" { }` declaration blocks | a small C shim to call into libwayland; used by the GUI toolkits on Wayland. |
| `khronos-egl` | 6.0.0 | system library bindings | build needs: pkg-config; links the system libraries EGL, GLESv2; 1 `extern "C" { }` declaration blocks | loads the GL / EGL / X11 C libraries of the machine at run time (dlopen). |
| `x11rb` | 0.13.2 | system library bindings | links the system libraries xcb; 1 `extern "C" { }` declaration blocks | the X11 protocol reimplemented in Rust (no libX11). |
| `yeslogic-fontconfig-sys` | 6.0.2 | system library bindings | build needs: pkg-config; links the system libraries fontconfig (via `links`) | bindings to fontconfig (C). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `wgpu` | 30.0.2 | libc declarations | 97 `extern "C" { }` declaration blocks | graphics abstraction in pure Rust (the `extern "C"` blocks are WebAssembly imports, compiled out on Linux); the GPU work happens in the driver's C/C++ through wgpu-hal. |
| `winit` | 0.30.13 | libc declarations | other `#[link]` names (other platforms, or libc): ApplicationServices, Carbon, CoreGraphics, CoreVideo; 22 `extern "C" { }` declaration blocks | window handling in Rust; on Linux it speaks X11 and Wayland through the bindings above. Its `extern "C"` blocks are WebAssembly imports, compiled out on Linux. |
| `concurrent-queue` | 2.5.0 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `event-listener` | 5.4.2 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `half` | 2.7.1 | inline asm | 12 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `libm` | 0.2.16 | inline asm | 17 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 0.38.44 | inline asm | 2 `global_asm!`; 180 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `ahash` | 0.8.16 | pure, SIMD intrinsics | 22 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `fearless_simd` | 1.3.0 | pure, SIMD intrinsics | 8431 CPU-intrinsic calls |  |
| `fixedbitset` | 0.5.9 | pure, SIMD intrinsics | 37 CPU-intrinsic calls |  |
| `hashbrown` | 0.15.5 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.16.1 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `linux-raw-sys` | 0.4.15 | pure, SIMD intrinsics | 18 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `moxcms` | 0.8.1 | pure, SIMD intrinsics | 595 CPU-intrinsic calls |  |
| `read-fonts` | 0.46.0 | pure, SIMD intrinsics | 9 CPU-intrinsic calls |  |
| `simd-adler32` | 0.3.10 | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  |
| `tiny-skia` | 0.11.4 | pure, SIMD intrinsics | 90 CPU-intrinsic calls |  |
| `vello_common` | 0.4.0 | pure, SIMD intrinsics | 1 CPU-intrinsic calls |  |

Pure Rust (229): f-gui-egui, ab_glyph, ab_glyph_rasterizer, accesskit, accesskit_atspi_common, accesskit_consumer, accesskit_unix, accesskit_winit, adler2, allocator-api2, arboard, arrayref, arrayvec, as-raw-xcb-connection, ash, async-broadcast, async-channel, async-executor, async-io, async-lock, async-process, async-signal, async-task, atomic-waker, atspi-common, atspi-proxies, atspi, autocfg, bit-set, bit-vec, bitflags, blocking, bytemuck, byteorder-lite, calloop-wayland-source, calloop-wayland-source, calloop, calloop, cc, cfg-if, cfg_aliases, codespan-reporting, color, crossbeam-utils, cursor-icon, dlib, downcast-rs, dpi, ecolor, eframe, egui-wgpu, egui-winit, egui, egui_system_font_provider, either, emath, endi, enumflags2, epaint, epaint_default_fonts, equivalent, errno, euclid, event-listener-strategy, fastrand, fdeflate, find-msvc-tools, flate2, foldhash, foldhash, font-types, fontique, form_urlencoded, futures-core, futures-io, futures-lite, futures-task, futures-util, gethostname, glifo, glow, gpu-allocator, guillotiere, harfrust, hex, icu_collections, icu_locale_core, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, idna, idna_adapter, image, indexmap, itertools, kurbo, libloading, linebender_resource_handle, litemap, litrs, lock_api, log, memmap2, miniz_oxide, miniz_oxide, naga-types, naga, nohash-hasher, nom, num-traits, once_cell, ordered-float, ordered-stream, os_pipe, owned_ttf_parser, parking, parking_lot_core, parlance, peniko, percent-encoding, petgraph, phf, phf_generator, phf_shared, pin-project-lite, piper, pkg-config, png, poll-promise, polling, pollster, polycool, potential_utf, presser, proc-macro-crate, proc-macro2, profiling, pxfm, quick-xml, quote, raw-window-handle, renderdoc-sys, rustc-hash, rustc-hash, scoped-tls, scopeguard, sctk-adwaita, self_cell, serde, serde_core, shlex, signal-hook-registry, siphasher, skrifa, slab, smallvec, smithay-client-toolkit, smithay-client-toolkit, smithay-clipboard, smol_str, spirv, stable_deref_trait, static_assertions, strict-num, syn, synstructure, sys-locale, thiserror, thiserror, tiny-skia-path, tinystr, toml_datetime, toml_edit, toml_parser, tracing-core, tracing, tree_magic_mini, ttf-parser, type-map, unicode-general-category, unicode-ident, unicode-properties, unicode-script, unicode-segmentation, unicode-width, url, utf8_iter, utf_types, uuid, vello_cpu, version_check, wayland-client, wayland-csd-frame, wayland-cursor, wayland-protocols-experimental, wayland-protocols-misc, wayland-protocols-plasma, wayland-protocols-wlr, wayland-protocols, wayland-sys, web-time, webbrowser, wgpu-core-deps-windows-linux-android, wgpu-core, wgpu-hal, wgpu-naga-bridge, wgpu-types, winnow, wl-clipboard-rs, writeable, x11-dl, x11rb-protocol, xcursor, xkbcommon-dl, xkeysym, yoke, zbus-lockstep, zbus, zbus_names, zbus_xml, zcheapstr, zerocopy, zerofrom, zerotrie, zerovec, zvariant, zvariant_utils.

Proc macros (22; compiled for the build machine, run at compile time, never in the binary): async-recursion, async-trait, bytemuck_derive, displaydoc, document-features, enumflags2_derive, fearless_simd_macros, futures-macro, phf_macros, serde_derive, serde_repr, thiserror-impl, thiserror-impl, tracing-attributes, wayland-scanner, yoke-derive, zbus-lockstep-macros, zbus_macros, zerocopy-derive, zerofrom-derive, zerovec-derive, zvariant_derive.

## gui-iced — `families/gui-iced`

238 crates: 1 compiled C/C++/asm, 3 bindings to system libraries, 5 libc declarations, 8 inline asm, 10 SIMD intrinsics, 211 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `wayland-backend` | 0.3.17 | compiles C/C++/asm | 38 lines of C/C++ in 2 files; build needs: a C compiler (cc crate); 2 `extern "C" { }` declaration blocks | a small C shim to call into libwayland; used by the GUI toolkits on Wayland. |
| `khronos-egl` | 6.0.0 | system library bindings | build needs: pkg-config; links the system libraries EGL, GLESv2; 1 `extern "C" { }` declaration blocks | loads the GL / EGL / X11 C libraries of the machine at run time (dlopen). |
| `tiny-xlib` | 0.2.5 | system library bindings | build needs: pkg-config; links the system libraries X11, X11-xcb; 2 `extern "C" { }` declaration blocks | loads the GL / EGL / X11 C libraries of the machine at run time (dlopen). |
| `x11rb` | 0.13.2 | system library bindings | links the system libraries xcb; 1 `extern "C" { }` declaration blocks | the X11 protocol reimplemented in Rust (no libX11). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `wgpu` | 27.0.1 | libc declarations | 95 `extern "C" { }` declaration blocks | graphics abstraction in pure Rust (the `extern "C"` blocks are WebAssembly imports, compiled out on Linux); the GPU work happens in the driver's C/C++ through wgpu-hal. |
| `wgpu-hal` | 27.0.4 | libc declarations | other `#[link]` names (other platforms, or libc): Foundation, QuartzCore; 5 `extern "C" { }` declaration blocks | graphics abstraction in Rust; talks to the Vulkan loader (C), Direct3D or Metal through bindings. |
| `winit` | 0.30.13 | libc declarations | other `#[link]` names (other platforms, or libc): ApplicationServices, Carbon, CoreGraphics, CoreVideo; 22 `extern "C" { }` declaration blocks | window handling in Rust; on Linux it speaks X11 and Wayland through the bindings above. Its `extern "C"` blocks are WebAssembly imports, compiled out on Linux. |
| `concurrent-queue` | 2.5.0 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `event-listener` | 5.4.2 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `half` | 2.7.1 | inline asm | 12 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `libm` | 0.2.16 | inline asm | 17 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 0.38.44 | inline asm | 2 `global_asm!`; 180 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `ahash` | 0.8.16 | pure, SIMD intrinsics | 22 CPU-intrinsic calls |  |
| `glam` | 0.25.0 | pure, SIMD intrinsics | 848 CPU-intrinsic calls |  |
| `hashbrown` | 0.15.5 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.16.1 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `linux-raw-sys` | 0.4.15 | pure, SIMD intrinsics | 18 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `read-fonts` | 0.41.0 | pure, SIMD intrinsics | 2 CPU-intrinsic calls |  |
| `tiny-skia` | 0.11.4 | pure, SIMD intrinsics | 90 CPU-intrinsic calls |  |

Pure Rust (196): f-gui-iced, ab_glyph, ab_glyph_rasterizer, android-build, arrayref, arrayvec, as-raw-xcb-connection, ash, async-broadcast, async-channel, async-executor, async-io, async-lock, async-process, async-signal, async-task, atomic-waker, autocfg, bit-set, bit-vec, bitflags, blocking, bytemuck, bytes, calloop-wayland-source, calloop-wayland-source, calloop, calloop, cc, cfg-if, cfg_aliases, clipboard_wayland, clipboard_x11, codespan-reporting, core_maths, cosmic-text, crossbeam-utils, cryoglyph, ctor, cursor-icon, dlib, downcast-rs, dpi, endi, enumflags2, equivalent, errno, etagere, euclid, event-listener-strategy, fastrand, find-msvc-tools, foldhash, foldhash, font-types, font-types, fontconfig-parser, fontdb, futures-channel, futures-core, futures-executor, futures-io, futures-lite, futures-sink, futures-task, futures-util, futures, gethostname, glow, gpu-alloc-types, gpu-alloc, gpu-descriptor-types, gpu-descriptor, guillotiere, harfrust, hex, hexf-parse, iced, iced_core, iced_debug, iced_futures, iced_graphics, iced_program, iced_renderer, iced_runtime, iced_tiny_skia, iced_wgpu, iced_widget, iced_winit, indexmap, kurbo, libloading, lilt, linebender_resource_handle, litrs, lock_api, log, lru, memmap2, mundy, naga, num-traits, once_cell, ordered-float, ordered-stream, owned_ttf_parser, parking, parking_lot_core, percent-encoding, pin-project-lite, piper, pkg-config, polling, proc-macro-crate, proc-macro2, profiling, quick-xml, quote, rangemap, raw-window-handle, read-fonts, renderdoc-sys, roxmltree, rustc-hash, rustc-hash, scoped-tls, scopeguard, sctk-adwaita, self_cell, serde, serde_core, shlex, signal-hook-registry, skrifa, skrifa, slab, slotmap, smallvec, smithay-client-toolkit, smithay-client-toolkit, smithay-clipboard, smol_str, softbuffer, spirv, static_assertions, strict-num, svg_fmt, swash, syn, sys-locale, thiserror, thiserror, tiny-skia-path, tinyvec, toml_datetime, toml_edit, toml_parser, tracing-core, tracing, ttf-parser, unicode-bidi, unicode-ident, unicode-linebreak, unicode-script, unicode-segmentation, unicode-width, uuid, version_check, wayland-client, wayland-csd-frame, wayland-cursor, wayland-protocols-experimental, wayland-protocols-misc, wayland-protocols-plasma, wayland-protocols-wlr, wayland-protocols, wayland-sys, web-time, wgpu-core-deps-windows-linux-android, wgpu-core, wgpu-types, window_clipboard, winnow, x11-dl, x11rb-protocol, xcursor, xkbcommon-dl, xkeysym, yazi, zbus, zbus_names, zcheapstr, zeno, zerocopy, zvariant, zvariant_utils.

Proc macros (15; compiled for the build machine, run at compile time, never in the binary): async-recursion, async-trait, bytemuck_derive, document-features, enumflags2_derive, futures-macro, serde_derive, serde_repr, thiserror-impl, thiserror-impl, tracing-attributes, wayland-scanner, zbus_macros, zerocopy-derive, zvariant_derive.

## gui-gpui — `families/gui-gpui`

523 crates: 8 compiled C/C++/asm, 3 bindings to system libraries, 4 libc declarations, 18 inline asm, 22 SIMD intrinsics, 468 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `av-scenechange` | 0.14.1 | compiles C/C++/asm | 86841 lines of assembly in 27 files; build needs: a C compiler (cc crate); 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 10 `extern "C" { }` declaration blocks; build script names a URL | AV1 video encoding in Rust with large amounts of hand-written assembly for SIMD; pulled in by the image features the GUI toolkits enable by default. Not needed by Seam. |
| `freetype-sys` | 0.20.1 | compiles C/C++/asm | 243733 lines of C/C++ in 490 files; build needs: a C compiler (cc crate), pkg-config; links the system libraries freetype (via `links`); 2 `extern "C" { }` declaration blocks | FreeType, the font rasteriser in C, vendored and compiled; gpui uses it on Linux to enumerate and render fonts. |
| `gpui` | 0.2.1 | compiles C/C++/asm | 2 lines of C/C++ in 1 file; build needs: bindgen (libclang); other `#[link]` names (other platforms, or libc): AppKit, ApplicationServices, Carbon, CoreFoundation, CoreGraphics, CoreText, CoreVideo, Security; 7 `extern "C" { }` declaration blocks |  |
| `psm` | 0.1.32 | compiles C/C++/asm | 10 lines of C/C++ in 1 file; 1846 lines of assembly in 25 files; build needs: a C compiler (cc crate); build script names a URL | portable stack manipulation (C and assembly) used by `stacker` to grow the stack on demand; pulled in for deep recursion. |
| `rav1e` | 0.8.1 | compiles C/C++/asm | 218613 lines of assembly in 94 files; build needs: a C compiler (cc crate); build script names a URL | AV1 video encoding in Rust with large amounts of hand-written assembly for SIMD; pulled in by the image features the GUI toolkits enable by default. Not needed by Seam. |
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `stacker` | 0.1.25 | compiles C/C++/asm | 10 lines of C/C++ in 2 files; build needs: a C compiler (cc crate); links the system libraries stacker; 1 `extern "C" { }` declaration blocks | stack growth on demand; uses psm (C/asm). |
| `wayland-backend` | 0.3.17 | compiles C/C++/asm | 38 lines of C/C++ in 2 files; build needs: a C compiler (cc crate); 2 `extern "C" { }` declaration blocks | a small C shim to call into libwayland; used by the GUI toolkits on Wayland. |
| `x11rb` | 0.13.2 | system library bindings | links the system libraries xcb; 1 `extern "C" { }` declaration blocks | the X11 protocol reimplemented in Rust (no libX11). |
| `xkbcommon` | 0.8.0 | system library bindings | links the system libraries xkbcommon, xkbcommon-x11; 3 `extern "C" { }` declaration blocks | Rust bindings to libxkbcommon (C). |
| `yeslogic-fontconfig-sys` | 6.0.2 | system library bindings | build needs: pkg-config; links the system libraries fontconfig (via `links`) | bindings to fontconfig (C). |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `xattr` | 0.2.3 | libc declarations | 12 `extern "C" { }` declaration blocks |  |
| `aes` | 0.8.4 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `concurrent-queue` | 2.5.0 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `encoding_rs` | 0.8.44 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `event-listener` | 5.4.2 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.3.4 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 11 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `half` | 2.7.1 | inline asm | 12 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `libm` | 0.2.16 | inline asm | 17 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `md-5` | 0.10.6 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `num-bigint` | 0.4.8 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 0.38.44 | inline asm | 2 `global_asm!`; 180 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `sha2` | 0.10.9 | inline asm | 10 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `ahash` | 0.8.16 | pure, SIMD intrinsics | 22 CPU-intrinsic calls |  |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `bstr` | 1.14.0 | pure, SIMD intrinsics | 18 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.14.5 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.15.5 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `httparse` | 1.10.1 | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  |
| `image-webp` | 0.2.5 | pure, SIMD intrinsics | 1 CPU-intrinsic calls |  |
| `lebe` | 0.5.3 | pure, SIMD intrinsics | 7 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `linux-raw-sys` | 0.4.15 | pure, SIMD intrinsics | 18 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `moxcms` | 0.8.1 | pure, SIMD intrinsics | 595 CPU-intrinsic calls |  |
| `pathfinder_simd` | 0.5.7 | pure, SIMD intrinsics | 1088 CPU-intrinsic calls; build script names a URL |  |
| `ppv-lite86` | 0.2.21 | pure, SIMD intrinsics | 184 CPU-intrinsic calls |  |
| `rand` | 0.9.5 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |
| `read-fonts` | 0.41.0 | pure, SIMD intrinsics | 2 CPU-intrinsic calls |  |
| `simd-adler32` | 0.3.10 | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  |
| `simdutf8` | 0.1.5 | pure, SIMD intrinsics | 100 CPU-intrinsic calls |  |
| `tiny-skia` | 0.11.4 | pure, SIMD intrinsics | 90 CPU-intrinsic calls |  |
| `zune-jpeg` | 0.5.15 | pure, SIMD intrinsics | 206 CPU-intrinsic calls |  |

Pure Rust (421): f-gui-gpui, adler2, aligned-vec, aligned, anyhow, ar_archive_writer, arrayref, arrayvec, as-raw-xcb-connection, as-slice, ash-window, ash, ashpd, ashpd, async-broadcast, async-channel, async-channel, async-compression, async-executor, async-fs, async-global-executor, async-io, async-lock, async-net, async-process, async-signal, async-std, async-task, async_zip, atomic-waker, atomic, autocfg, av1-grain, avif-serialize, base64, bit-set, bit-vec, bit_field, bitflags, bitflags, bitstream-io, blade-graphics, blade-util, block-buffer, block-buffer, block-padding, blocking, built, bytemuck, byteorder-lite, byteorder, bytes, calloop-wayland-source, calloop, cbc, cc, cfg-if, cfg_aliases, cipher, codespan-reporting, color_quant, command-fds, compression-codecs, compression-core, const-oid, const-random, convert_case, core_detect, core_maths, cosmic-text, cpufeatures, crossbeam-deque, crossbeam-epoch, crossbeam-queue, crossbeam-utils, crunchy, crypto-common, crypto-common, ctor, data-url, deflate64, digest, digest, dirs-sys, dirs-sys, dirs, dirs, dlib, downcast-rs, dtor, dunce, dyn-clone, either, endi, enumflags2, equator, equivalent, erased-serde, errno, etagere, euclid, event-listener-strategy, event-listener, exr, fastrand, fastrand, fax, fdeflate, filedescriptor, filetime, find-msvc-tools, flate2, float-cmp, float-ord, float_next_after, flume, fnv, foldhash, foldhash, font-types, fontconfig-parser, fontdb, fontdb, form_urlencoded, futures-channel, futures-core, futures-executor, futures-io, futures-lite, futures-lite, futures-sink, futures-task, futures-util, futures, generic-array, gethostname, gif, globset, gpu-alloc-ash, gpu-alloc-types, gpu-alloc, gpui_collections, gpui_http_client, gpui_perf, gpui_refineable, gpui_semantic_version, gpui_sum_tree, gpui_util, grid, h2, heck, hex, hexf-parse, hkdf, hmac, home, http-body-util, http-body, http, hybrid-array, hyper-rustls, hyper-util, hyper, icu_collections, icu_locale_core, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, idna, idna_adapter, image, imagesize, imgref, indexmap, inout, inventory, ipnet, is-docker, is-wsl, itertools, itoa, kurbo, kv-log-macro, lazy_static, libloading, litemap, lock_api, log, loop9, lyon, lyon_algorithms, lyon_geom, lyon_path, lyon_tessellation, maybe-rayon, memmap2, mime, mime_guess, miniz_oxide, miniz_oxide, mint, mio, multiversion, naga, nanorand, new_debug_unreachable, nix, nix, no_std_io2, nom, num-bigint-dig, num-complex, num-integer, num-iter, num-rational, num-traits, num, num_cpus, object, once_cell, oo7, open, openssl-probe, option-ext, ordered-stream, parking, parking_lot_core, pathfinder_geometry, pbkdf2, percent-encoding, pico-args, pin-project-lite, pin-project, pin-utils, piper, pkg-config, png, png, polling, pollster, postage, potential_utf, proc-macro-crate, proc-macro-error2, proc-macro2, profiling, pxfm, qoi, quick-error, quick-xml, quote, rand, rand_chacha, rand_chacha, rand_core, rand_core, rangemap, ravif, raw-window-handle, rayon-core, rayon, ref-cast, regex-automata, regex-syntax, regex, resvg, rgb, roxmltree, roxmltree, rust-embed-utils, rust-embed, rustc-hash, rustc-hash, rustc_version, rustls-native-certs, rustls-pemfile, rustls-pki-types, rustls-webpki, rustls, rustybuzz, rustybuzz, ryu, same-file, schemars, scoped-tls, scopeguard, seahash, self_cell, semver, serde, serde_core, serde_derive_internals, serde_fmt, serde_json, serde_json_lenient, serde_urlencoded, sha1_smol, shlex, shlex, signal-hook-registry, simplecss, siphasher, skrifa, slab, slotmap, smallvec, smol, smol_str, socket2, spin, spirv, stable_deref_trait, stacksafe, static_assertions, strict-num, strum, strum, subtle, svg_fmt, svgtypes, swash, syn, syn, sync_wrapper, synstructure, sys-locale, taffy, take-until, target-features, tempfile, termcolor, thiserror, thiserror, tiff, tiny-keccak, tiny-skia-path, tinystr, tinyvec, tokio-rustls, tokio-socks, tokio-util, tokio, toml_datetime, toml_edit, toml_parser, tower-layer, tower-service, tower, tracing-core, tracing, try-lock, ttf-parser, ttf-parser, ttf-parser, typeid, typenum, unicase, unicode-bidi-mirroring, unicode-bidi-mirroring, unicode-bidi, unicode-ccc, unicode-ccc, unicode-ident, unicode-linebreak, unicode-properties, unicode-script, unicode-segmentation, unicode-vo, unicode-width, untrusted, url, usvg, utf8_iter, utf_types, uuid, v_frame, value-bag-serde1, value-bag, version_check, waker-fn, walkdir, want, wayland-client, wayland-cursor, wayland-protocols-plasma, wayland-protocols, wayland-protocols, wayland-sys, weezl, which, winnow, workspace-hack, writeable, x11-clipboard, x11rb-protocol, xcursor, xim-ctext, xim-parser, xkeysym, xmlwriter, y4m, yazi, yoke, zbus, zbus_names, zcheapstr, zed-async-tar, zed-font-kit, zed-reqwest, zed-xim, zeno, zerocopy, zerofrom, zerotrie, zerovec, zune-core, zune-inflate, zvariant, zvariant_utils.

Proc macros (47; compiled for the build machine, run at compile time, never in the binary): arg_enum_proc_macro, async-recursion, async-trait, blade-macros, bytemuck_derive, const-random-macro, ctor-proc-macro, derive_more, displaydoc, dtor-proc-macro, enumflags2_derive, equator-macro, futures-macro, gpui-macros, gpui_derive_refineable, gpui_util_macros, hidden-trait, multiversion-macros, multiversion_no_op, noop_proc_macro, num-derive, paste, pastey, pin-project-internal, proc-macro-error-attr2, profiling-procmacros, ref-cast-impl, rust-embed-impl, rustversion, schemars_derive, serde_derive, serde_repr, simd_helpers, stacksafe-macro, strum_macros, strum_macros, thiserror-impl, thiserror-impl, tracing-attributes, wayland-scanner, yoke-derive, zbus_macros, zerocopy-derive, zerofrom-derive, zeroize_derive, zerovec-derive, zvariant_derive.

## gui-gpui-kit — `families/gui-gpui-kit`

380 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 4 libc declarations, 13 inline asm, 19 SIMD intrinsics, 344 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `backtrace` | 0.3.77 | libc declarations | 11 `extern "C" { }` declaration blocks | Rust; declares the unwinding functions of libgcc (part of the platform's toolchain). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `normpath` | 1.5.2 | libc declarations | other `#[link]` names (other platforms, or libc): Foundation; 12 `extern "C" { }` declaration blocks |  |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `concurrent-queue` | 2.5.0 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `encoding_rs` | 0.8.44 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `event-listener` | 5.4.2 | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.3.4 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 11 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `half` | 2.7.1 | inline asm | 12 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `heapless` | 0.9.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 1 `extern "C" { }` declaration blocks; build script names a URL |  |
| `libm` | 0.2.16 | inline asm | 17 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zmij` | 1.0.23 | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `bstr` | 1.14.0 | pure, SIMD intrinsics | 18 CPU-intrinsic calls |  |
| `crc32fast` | 1.5.6 | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `image-webp` | 0.2.5 | pure, SIMD intrinsics | 1 CPU-intrinsic calls |  |
| `lebe` | 0.5.3 | pure, SIMD intrinsics | 7 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `moxcms` | 0.8.1 | pure, SIMD intrinsics | 595 CPU-intrinsic calls |  |
| `ppv-lite86` | 0.2.21 | pure, SIMD intrinsics | 184 CPU-intrinsic calls |  |
| `rand` | 0.9.5 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |
| `read-fonts` | 0.41.0 | pure, SIMD intrinsics | 2 CPU-intrinsic calls |  |
| `simd-adler32` | 0.3.10 | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  |
| `simdutf8` | 0.1.5 | pure, SIMD intrinsics | 100 CPU-intrinsic calls |  |
| `str_indices` | 0.4.4 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `tiny-skia` | 0.12.0 | pure, SIMD intrinsics | 93 CPU-intrinsic calls |  |
| `xxhash-rust` | 0.8.21 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `zune-jpeg` | 0.5.15 | pure, SIMD intrinsics | 206 CPU-intrinsic calls |  |

Pure Rust (310): f-gui-gpui-kit, accesskit, addr2line, adler2, annotate-snippets, anstyle, anyhow, arc-swap, arraydeque, arrayref, arrayvec, ashpd, async-broadcast, async-channel, async-executor, async-fs, async-io, async-lock, async-net, async-process, async-signal, async-task, atomic-waker, autocfg, base62, bit_field, bitflags, bitflags, block-buffer, blocking, bytemuck, byteorder-lite, byteorder, bytes, cc, cfg-if, chrono, color_quant, const-oid, convert_case, core_detect, crossbeam-deque, crossbeam-epoch, crossbeam-utils, crypto-common, data-url, derive_more, digest, dirs-sys, dirs, dyn-clone, either, embed-resource, encoding_rs_io, endi, enum-iterator, enumflags2, equivalent, errno, etagere, euclid, event-listener-strategy, exr, fastrand, fax, fdeflate, find-msvc-tools, flate2, float-cmp, fluent-uri, flume, foldhash, font-types, fontconfig-parser, fontdb, form_urlencoded, futf, futures-channel, futures-core, futures-executor, futures-io, futures-lite, futures-sink, futures-task, futures-util, futures, gif, gimli, glob, globset, globwalk, gpui-base, gpui-component, gpui-kit-assets, gpui-pre-collections, gpui-pre-http-client, gpui-pre-refineable, gpui-pre-scheduler, gpui-pre-shared-string, gpui-pre-sum-tree, gpui-pre-util, gpui-pre-ztracing, gpui-pre, granit-parser, harfrust, hash32, heck, hex, html5ever, http-body, http, hybrid-array, iana-time-zone, icu_collections, icu_locale_core, icu_locale_fallback, icu_locale_fallback_data, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, icu_segmenter, icu_segmenter_data, idna, idna_adapter, ignore, image, imagesize, indexmap, inotify-sys, inotify, instant, inventory, itertools, itertools, itoa, jiff-core, jiff, kurbo, litemap, lock_api, log, lsp-types, lyon_geom, lyon_path, mac, markdown, markup5ever, markup5ever_rcdom, memmap2, mime, mime_guess, miniz_oxide, miniz_oxide, mio, multiversion, new_debug_unreachable, nohash-hasher, notify-types, notify, num-traits, num_cpus, object, once_cell, option-ext, ordered-stream, parking, parking_lot_core, percent-encoding, phf, phf_codegen, phf_generator, phf_shared, pico-args, pin-project-lite, pin-project, piper, png, polling, pollster, polycool, potential_utf, precomputed-hash, proc-macro-crate, proc-macro2, profiling, pxfm, qoi, quick-error, quote, rand, rand_chacha, rand_core, rand_core, raw-window-handle, rayon-core, rayon, ref-cast, regex-automata, regex-syntax, regex, resvg, rgb, ropey, roxmltree, rust-embed-utils, rust-embed, rust-i18n-support, rust-i18n, rustc-demangle, rustc-hash, rustc_version, ryu, same-file, schemars, scopeguard, seahash, semver, serde-saphyr, serde, serde_core, serde_derive_internals, serde_json, serde_spanned, serde_spanned, serde_urlencoded, shellexpand, shlex, signal-hook-registry, similar, simplecss, siphasher, skrifa, slab, slotmap, smallvec, smol, smol_str, spin, spin, stable_deref_trait, strict-num, string_cache, string_cache_codegen, strum, svg_fmt, svgtypes, syn, synstructure, sys-locale, taffy, target-features, tendril, thiserror, tiff, tiny-skia-path, tinystr, tinyvec, toml, toml, toml_datetime, toml_datetime, toml_edit, toml_edit, toml_parser, toml_write, toml_writer, tracing-core, tracing, triomphe, ttf-parser, typenum, unicase, unicode-bidi, unicode-id, unicode-ident, unicode-linebreak, unicode-script, unicode-segmentation, unicode-vo, unicode-width, url, usvg, utf-8, utf8_iter, utf_types, uuid, version_check, waker-fn, walkdir, web-time, weezl, winnow, winnow, writeable, xml5ever, xmlwriter, yoke, zbus, zbus_names, zcheapstr, zerocopy, zerofrom, zerotrie, zerovec, zune-core, zune-inflate, zvariant, zvariant_utils.

Proc macros (34; compiled for the build machine, run at compile time, never in the binary): async-recursion, async-trait, bytemuck_derive, derive_more-impl, displaydoc, enum-iterator-derive, enumflags2_derive, enumn, futures-macro, gpui-component-macros, gpui-pre-derive-refineable, gpui-pre-macros, gpui-pre-ztracing-macro, multiversion-macros, multiversion_no_op, paste, pin-project-internal, profiling-procmacros, ref-cast-impl, rust-embed-impl, rust-i18n-macro, rustversion, schemars_derive, serde_derive, serde_repr, strum_macros, thiserror-impl, tracing-attributes, yoke-derive, zbus_macros, zerocopy-derive, zerofrom-derive, zerovec-derive, zvariant_derive.

## ref-iroh — `families/ref-iroh`

237 crates: 2 compiled C/C++/asm, 0 bindings to system libraries, 4 libc declarations, 8 inline asm, 11 SIMD intrinsics, 212 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `blake3` | 1.8.9 | compiles C/C++/asm | 5065 lines of C/C++ in 14 files; 28694 lines of assembly in 12 files; build needs: a C compiler (cc crate); 5 `extern "C" { }` declaration blocks; build script names a URL | hash function in Rust with assembly and C paths for several CPUs; on x86-64 it uses Rust intrinsics. |
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `netdev` | 0.48.1 | libc declarations | other `#[link]` names (other platforms, or libc): Network, resolv; 5 `extern "C" { }` declaration blocks |  |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `aes` | 0.8.4 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `cmov` | 0.5.4 | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `constant_time_eq` | 0.6.2 | inline asm | 16 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `cpufeatures` | 0.3.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `getrandom` | 0.4.3 | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `portable-atomic` | 1.15.0 | inline asm | other `#[link]` names (other platforms, or libc): zircon; 133 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 10 `extern "C" { }` declaration blocks; build script names a URL | atomics in Rust with inline-asm fallbacks for CPUs that lack native ones. |
| `sha2` | 0.11.3 | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `base64` | 0.23.1 | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  |
| `chacha20` | 0.10.2 | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 5.1.0 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `fixedbitset` | 0.5.9 | pure, SIMD intrinsics | 37 CPU-intrinsic calls |  |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `httparse` | 1.10.1 | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |
| `polyval` | 0.6.2 | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  |
| `rand` | 0.10.4 | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  |
| `simdutf8` | 0.1.5 | pure, SIMD intrinsics | 100 CPU-intrinsic calls |  |
| `tokio-websockets` | 0.13.3 | pure, SIMD intrinsics | 18 CPU-intrinsic calls |  |

Pure Rust (189): f-ref-iroh, aead, aes-gcm, arc-swap, arrayvec, atomic-waker, backon, base16ct, base64, base64ct, bitflags, block-buffer, bytes, cc, cfg-if, cfg_aliases, cipher, cobs, const-oid, convert_case, cordyceps, cpufeatures, crypto-common, crypto-common, ctr, ctutils, data-encoding-macro, data-encoding, der, derive_more, diatomic-waker, digest, ed25519-dalek, ed25519, equivalent, fastrand, find-msvc-tools, fnv, foldhash, form_urlencoded, futures-buffered, futures-channel, futures-core, futures-executor, futures-io, futures-lite, futures-sink, futures-task, futures-util, futures, generic-array, ghash, h2, heck, http-body-util, http-body, http, httpdate, hybrid-array, hyper-rustls, hyper-util, hyper, icu_collections, icu_locale_core, icu_normalizer, icu_normalizer_data, icu_properties, icu_properties_data, icu_provider, identity-hash, idna, idna_adapter, igd-next, indexmap, inout, ipnet, iroh-base, iroh-dns, iroh-metrics, iroh-relay, iroh, itoa, litemap, log, lru-slab, lru, lru, mac-addr, mio, n0-dns-resolver, n0-error, n0-future, n0-watcher, netlink-packet-core, netlink-packet-route, netlink-proto, netlink-sys, netwatch, noq-proto, noq-udp, noq, num_enum, once_cell, opaque-debug, openssl-probe, papaya, parking, pem-rfc7468, percent-encoding, pin-project-lite, pin-project, pkcs8, portmapper, postcard, potential_utf, proc-macro-crate, proc-macro2, quote, rand_core, rand_pcg, reqwest, rustc-hash, rustc_version, rustls-native-certs, rustls-pki-types, rustls-platform-verifier, rustls-webpki, rustls, ryu, seize, semver, serde, serde_bytes, serde_core, serdect, sha1_smol, shlex, signature, simple-dns, slab, slotmap, smallvec, socket2, spin, spki, stable_deref_trait, strum, subtle, syn, sync_wrapper, synstructure, thiserror, tinystr, tinyvec, tokio-rustls, tokio-stream, tokio-util, tokio, toml_datetime, toml_edit, toml_parser, tower-http, tower-layer, tower-service, tower, tracing-core, tracing, try-lock, typenum, unicode-ident, unicode-segmentation, unicode-xid, universal-hash, untrusted, url, utf8_iter, utf_types, version_check, want, webpki-roots, winnow, writeable, xml-rs, xmltree, yoke, zerocopy, zerofrom, zerotrie, zerovec.

Proc macros (23; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive, data-encoding-macro-internal, derive_more-impl, displaydoc, enum-assoc, futures-macro, iroh-metrics-derive, n0-error-macros, num_enum_derive, pin-project-internal, postcard-derive, rustversion, serde_derive, spez, strum_macros, thiserror-impl, tokio-macros, tracing-attributes, yoke-derive, zerocopy-derive, zerofrom-derive, zeroize_derive, zerovec-derive.

## ref-boringtun — `families/ref-boringtun`

59 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 4 inline asm, 3 SIMD intrinsics, 49 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `ring` | 0.17.14 | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. |
| `getrandom` | 0.2.17 | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `blake2` | 0.10.6 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `portable-atomic` | 1.15.0 | inline asm | other `#[link]` names (other platforms, or libc): zircon; 133 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 10 `extern "C" { }` declaration blocks; build script names a URL | atomics in Rust with inline-asm fallbacks for CPUs that lack native ones. |
| `zeroize` | 1.9.2 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `chacha20` | 0.9.1 | pure, SIMD intrinsics | 82 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |
| `curve25519-dalek` | 4.1.3 | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  |
| `poly1305` | 0.8.0 | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. |

Pure Rust (46): f-ref-boringtun, aead, base64, bitflags, block-buffer, boringtun, cc, cfg-if, cfg_aliases, chacha20poly1305, cipher, cpufeatures, crypto-common, digest, find-msvc-tools, generic-array, hex, hmac, inout, ip_network, ip_network_table-deps-treebitmap, ip_network_table, lock_api, nix, once_cell, opaque-debug, parking_lot_core, pin-project-lite, proc-macro2, quote, rand_core, rustc_version, scopeguard, semver, shlex, smallvec, subtle, syn, tracing-core, tracing, typenum, unicode-ident, universal-hash, untrusted, version_check, x25519-dalek.

Proc macros (3; compiled for the build machine, run at compile time, never in the binary): curve25519-dalek-derive, tracing-attributes, zeroize_derive.

## ref-alacritty — `families/ref-alacritty`

35 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 2 inline asm, 3 SIMD intrinsics, 27 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `signal-hook` | 0.4.6 | compiles C/C++/asm | 57 lines of C/C++ in 1 file; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | a few dozen lines of C to forward a signal into a pipe safely (gix and alacritty_terminal pull it in). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `aho-corasick` | 1.1.5 | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (26): f-ref-alacritty, alacritty_terminal, arrayvec, base64, bitflags, cfg-if, cursor-icon, errno, home, lock_api, log, parking_lot_core, polling, proc-macro2, quote, regex-automata, regex-syntax, rustix-openpty, scopeguard, serde, serde_core, signal-hook-registry, smallvec, unicode-ident, unicode-width, vte.

Proc macros (1; compiled for the build machine, run at compile time, never in the binary): serde_derive.

## ref-ratatui — `families/ref-ratatui`

72 crates: 1 compiled C/C++/asm, 0 bindings to system libraries, 2 libc declarations, 3 inline asm, 2 SIMD intrinsics, 64 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `signal-hook` | 0.3.18 | compiles C/C++/asm | 57 lines of C/C++ in 1 file; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | a few dozen lines of C to forward a signal into a pipe safely (gix and alacritty_terminal pull it in). |
| `libc` | 0.2.191 | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. |
| `syn` | 3.0.10 | libc declarations | 5 `extern "C" { }` declaration blocks |  |
| `compact_str` | 0.9.1 | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `parking_lot` | 0.12.5 | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  |
| `rustix` | 1.1.6 | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. |
| `hashbrown` | 0.17.2 | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  |
| `linux-raw-sys` | 0.12.1 | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. |

Pure Rust (56): f-ref-ratatui, allocator-api2, bitflags, castaway, cfg-if, convert_case, critical-section, crossterm, darling, darling_core, deranged, derive_more, either, equivalent, errno, foldhash, heck, ident_case, itertools, itoa, kasuari, line-clipping, litrs, lock_api, log, lru, mio, num-conv, num_threads, parking_lot_core, powerfmt, proc-macro2, quote, ratatui-core, ratatui-crossterm, ratatui-macros, ratatui-widgets, ratatui, rustc_version, ryu, scopeguard, semver, signal-hook-mio, signal-hook-registry, smallvec, static_assertions, strsim, strum, syn, thiserror, time-core, time, unicode-ident, unicode-segmentation, unicode-truncate, unicode-width.

Proc macros (8; compiled for the build machine, run at compile time, never in the binary): darling_macro, derive_more-impl, document-features, indoc, instability, rustversion, strum_macros, thiserror-impl.

## ref-vt100 — `families/ref-vt100`

7 crates: 0 compiled C/C++/asm, 0 bindings to system libraries, 0 libc declarations, 0 inline asm, 1 SIMD intrinsics, 6 pure.

| crate | version | class | what is in it | what it is for |
|---|---|---|---|---|
| `memchr` | 2.8.3 | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  |

Pure Rust (6): f-ref-vt100, arrayvec, itoa, unicode-width, vt100, vte.

# Every crate that is not pure Rust, and where it comes from

| crate | class | what is in it | what it is for | pulled in by |
|---|---|---|---|---|
| `av-scenechange@0.14.1` | compiles C/C++/asm | 86841 lines of assembly in 27 files; build needs: a C compiler (cc crate); 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 10 `extern "C" { }` declaration blocks; build script names a URL | AV1 video encoding in Rust with large amounts of hand-written assembly for SIMD; pulled in by the image features the GUI toolkits enable by default. Not needed by Seam. | gui-gpui |
| `rav1e@0.8.1` | compiles C/C++/asm | 218613 lines of assembly in 94 files; build needs: a C compiler (cc crate); build script names a URL | AV1 video encoding in Rust with large amounts of hand-written assembly for SIMD; pulled in by the image features the GUI toolkits enable by default. Not needed by Seam. | gui-gpui |
| `gpui@0.2.1` | compiles C/C++/asm | 2 lines of C/C++ in 1 file; build needs: bindgen (libclang); other `#[link]` names (other platforms, or libc): AppKit, ApplicationServices, Carbon, CoreFoundation, CoreGraphics, CoreText, CoreVideo, Security; 7 `extern "C" { }` declaration blocks |  | gui-gpui |
| `psm@0.1.32` | compiles C/C++/asm | 10 lines of C/C++ in 1 file; 1846 lines of assembly in 25 files; build needs: a C compiler (cc crate); build script names a URL | portable stack manipulation (C and assembly) used by `stacker` to grow the stack on demand; pulled in for deep recursion. | gui-gpui |
| `stacker@0.1.25` | compiles C/C++/asm | 10 lines of C/C++ in 2 files; build needs: a C compiler (cc crate); links the system libraries stacker; 1 `extern "C" { }` declaration blocks | stack growth on demand; uses psm (C/asm). | gui-gpui |
| `alloca@0.4.0` | compiles C/C++/asm | 16 lines of C/C++ in 1 file; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | 16 lines of C for stack allocation; a dependency of proptest (test code only). | tests |
| `wayland-backend@0.3.17` | compiles C/C++/asm | 38 lines of C/C++ in 2 files; build needs: a C compiler (cc crate); 2 `extern "C" { }` declaration blocks | a small C shim to call into libwayland; used by the GUI toolkits on Wayland. | gui-egui, gui-gpui, gui-iced |
| `signal-hook@0.3.18` | compiles C/C++/asm | 57 lines of C/C++ in 1 file; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | a few dozen lines of C to forward a signal into a pipe safely (gix and alacritty_terminal pull it in). | ref-ratatui |
| `signal-hook@0.4.6` | compiles C/C++/asm | 57 lines of C/C++ in 1 file; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | a few dozen lines of C to forward a signal into a pipe safely (gix and alacritty_terminal pull it in). | gix, ref-alacritty |
| `tree-sitter-language@0.1.9` | compiles C/C++/asm | 267 lines of C/C++ in 13 files; links the system libraries tree-sitter-language (via `links`) | C glue for a tree-sitter grammar's ABI. | highlight-tree-sitter, lib-highlight-ts |
| `blake3@1.8.9` | compiles C/C++/asm | 5065 lines of C/C++ in 14 files; 28694 lines of assembly in 12 files; build needs: a C compiler (cc crate); 5 `extern "C" { }` declaration blocks; build script names a URL | hash function in Rust with assembly and C paths for several CPUs; on x86-64 it uses Rust intrinsics. | ref-iroh |
| `tree-sitter@0.27.2` | compiles C/C++/asm | 24172 lines of C/C++ in 75 files; build needs: a C compiler (cc crate), bindgen (libclang); links the system libraries tree-sitter (via `links`); 154 `extern "C" { }` declaration blocks | the tree-sitter parser runtime in C (generated from grammar.js). | highlight-tree-sitter, lib-highlight-ts |
| `ring@0.17.14` | compiles C/C++/asm | 30875 lines of C/C++ in 45 files; 156641 lines of assembly in 90 files; build needs: a C compiler (cc crate), nasm, perl; other `#[link]` names (other platforms, or libc): zircon; 5 `extern "C" { }` declaration blocks | TLS cryptography: hand-written assembly (AES, ChaCha20, Poly1305, GHASH, Curve25519, Ed25519, ...) and generated C (p256/p384 arithmetic). It is there for speed and constant time. | gui-gpui, http-hyper-rustls-ring, http-reqwest-ring, prims, prims-native, prims-slow, prims-slow-native, ref-boringtun, ref-iroh, ssh-ring, tls-ring, tls-rustcrypto |
| `zstd-sys@2.2.0+zstd.1.6.0` | compiles C/C++/asm | 81522 lines of C/C++ in 101 files; 766 lines of assembly in 1 file; build needs: a C compiler (cc crate), bindgen (libclang), cmake, pkg-config; links the system libraries zstd (via `links`); 479 `extern "C" { }` declaration blocks; build script names a URL | the zstd compression library in C (Facebook), vendored and compiled. | compress-zstd, lib-compress, tantivy |
| `onig_sys@69.9.3` | compiles C/C++/asm | 96380 lines of C/C++ in 87 files; build needs: a C compiler (cc crate), bindgen (libclang), pkg-config; links the system libraries onig (via `links`); 196 `extern "C" { }` declaration blocks | Oniguruma, the regular-expression engine in C that syntect uses by default. | highlight-onig, lib-highlight-onig |
| `tree-sitter-rust@0.24.2` | compiles C/C++/asm | 206979 lines of C/C++ in 5 files; build needs: a C compiler (cc crate); 1 `extern "C" { }` declaration blocks | the Rust grammar for tree-sitter: a parser table generated into C. | highlight-tree-sitter, lib-highlight-ts |
| `freetype-sys@0.20.1` | compiles C/C++/asm | 243733 lines of C/C++ in 490 files; build needs: a C compiler (cc crate), pkg-config; links the system libraries freetype (via `links`); 2 `extern "C" { }` declaration blocks | FreeType, the font rasteriser in C, vendored and compiled; gpui uses it on Linux to enumerate and render fonts. | gui-gpui |
| `aws-lc-sys@0.47.0` | compiles C/C++/asm | 447994 lines of C/C++ in 838 files; 1137905 lines of assembly in 980 files; 36053 `extern "C" { }` declaration blocks | aws-lc (a BoringSSL fork): C and assembly for TLS cryptography (AES-GCM with AVX-512/VAES paths, ChaCha20, X25519, ML-KEM, ECDSA ...). It is there for speed and constant time; it is also the library aws-lc-rs wraps. | http-reqwest-default, prims, prims-native, prims-slow, prims-slow-native, ssh-aws-lc-rs, tls-aws-lc-rs |
| `khronos-egl@6.0.0` | system library bindings | build needs: pkg-config; links the system libraries EGL, GLESv2; 1 `extern "C" { }` declaration blocks | loads the GL / EGL / X11 C libraries of the machine at run time (dlopen). | gui-egui, gui-iced |
| `tiny-xlib@0.2.5` | system library bindings | build needs: pkg-config; links the system libraries X11, X11-xcb; 2 `extern "C" { }` declaration blocks | loads the GL / EGL / X11 C libraries of the machine at run time (dlopen). | gui-iced |
| `x11rb@0.13.2` | system library bindings | links the system libraries xcb; 1 `extern "C" { }` declaration blocks | the X11 protocol reimplemented in Rust (no libX11). | gui-egui, gui-gpui, gui-iced |
| `xkbcommon@0.8.0` | system library bindings | links the system libraries xkbcommon, xkbcommon-x11; 3 `extern "C" { }` declaration blocks | Rust bindings to libxkbcommon (C). | gui-gpui |
| `yeslogic-fontconfig-sys@6.0.2` | system library bindings | build needs: pkg-config; links the system libraries fontconfig (via `links`) | bindings to fontconfig (C). | gui-egui, gui-gpui |
| `backtrace@0.3.77` | libc declarations | 11 `extern "C" { }` declaration blocks | Rust; declares the unwinding functions of libgcc (part of the platform's toolchain). | gui-gpui-kit |
| `getrandom@0.2.17` | libc declarations | other `#[link]` names (other platforms, or libc): advapi32, bcrypt, zircon; 9 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). | gui-gpui, http-hyper-rustls-ring, http-reqwest-ring, prims, prims-native, prims-slow, prims-slow-native, ref-boringtun, ref-iroh, ssh-ring, tls-ring, tls-rustcrypto |
| `libc@0.2.191` | libc declarations | build needs: a C compiler (cc crate); other `#[link]` names (other platforms, or libc): bsd, c, devstat, dl, execinfo, fdio, gcc, gcc_eh, gnu, iconv, kvm, lgrp, libcmt, m, memstat, msvcrt, network, procstat, pthread, root, rt, sendfile, socket, thread, util; 199 `extern "C" { }` declaration blocks | the function table of the platform's C library (glibc or musl): no code of its own. Every Rust program on Linux calls into that library through these declarations. | base, compress-zstd, fjall, gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, http-hyper-rustls-ring, http-reqwest-default, http-reqwest-ring, keys-rustcrypto, landlock-seccompiler, lib-compress, lib-highlight-fancy, lib-highlight-onig, lib-highlight-ts, portable-pty, prims, prims-native, prims-slow, prims-slow-native, redb, ref-alacritty, ref-boringtun, ref-iroh, ref-ratatui, rmcp, rustix-libc, ssh-aws-lc-rs, ssh-ring, tantivy, tantivy-pure, tests, tls-aws-lc-rs, tls-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `netdev@0.48.1` | libc declarations | other `#[link]` names (other platforms, or libc): Network, resolv; 5 `extern "C" { }` declaration blocks |  | ref-iroh |
| `normpath@1.5.2` | libc declarations | other `#[link]` names (other platforms, or libc): Foundation; 12 `extern "C" { }` declaration blocks |  | gui-gpui-kit |
| `syn@3.0.10` | libc declarations | 5 `extern "C" { }` declaration blocks |  | base, gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, highlight-fancy, highlight-onig, highlight-tree-sitter, http-hyper-rustls-ring, http-reqwest-default, http-reqwest-ring, keys-rustcrypto, landlock-seccompiler, lib-highlight-fancy, lib-highlight-onig, lib-highlight-ts, postcard, ref-alacritty, ref-iroh, ref-ratatui, rmcp, rmp, schemars, ssh-aws-lc-rs, ssh-ring, tantivy, tantivy-pure, tests, tls-aws-lc-rs, tls-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `wgpu-hal@27.0.4` | libc declarations | other `#[link]` names (other platforms, or libc): Foundation, QuartzCore; 5 `extern "C" { }` declaration blocks | graphics abstraction in Rust; talks to the Vulkan loader (C), Direct3D or Metal through bindings. | gui-iced |
| `wgpu@27.0.1` | libc declarations | 95 `extern "C" { }` declaration blocks | graphics abstraction in pure Rust (the `extern "C"` blocks are WebAssembly imports, compiled out on Linux); the GPU work happens in the driver's C/C++ through wgpu-hal. | gui-iced |
| `wgpu@30.0.2` | libc declarations | 97 `extern "C" { }` declaration blocks | graphics abstraction in pure Rust (the `extern "C"` blocks are WebAssembly imports, compiled out on Linux); the GPU work happens in the driver's C/C++ through wgpu-hal. | gui-egui |
| `winit@0.30.13` | libc declarations | other `#[link]` names (other platforms, or libc): ApplicationServices, Carbon, CoreGraphics, CoreVideo; 22 `extern "C" { }` declaration blocks | window handling in Rust; on Linux it speaks X11 and Wayland through the bindings above. Its `extern "C"` blocks are WebAssembly imports, compiled out on Linux. | gui-egui, gui-iced |
| `xattr@0.2.3` | libc declarations | 12 `extern "C" { }` declaration blocks |  | gui-gpui |
| `aes@0.8.4` | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. | gui-gpui, ref-iroh |
| `blake2@0.10.6` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. | ref-boringtun |
| `cmov@0.5.4` | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-iroh, ssh-aws-lc-rs, ssh-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `compact_str@0.9.1` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | ref-ratatui |
| `concurrent-queue@2.5.0` | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-egui, gui-gpui, gui-gpui-kit, gui-iced |
| `constant_time_eq@0.6.2` | inline asm | 16 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | ref-iroh |
| `cpufeatures@0.3.1` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-gpui, gui-gpui-kit, keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-iroh, rmcp, ssh-aws-lc-rs, ssh-ring, tests, tls-aws-lc-rs, tls-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `encoding_rs@0.8.44` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-gpui, gui-gpui-kit, http-reqwest-default, http-reqwest-ring |
| `event-listener@5.4.2` | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-egui, gui-gpui, gui-gpui-kit, gui-iced |
| `getrandom@0.3.4` | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 11 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). | gui-gpui, gui-gpui-kit, tantivy, tantivy-pure |
| `getrandom@0.4.3` | inline asm | other `#[link]` names (other platforms, or libc): advapi32, zircon; 9 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks | random bytes from the operating system (a syscall or a libc call). | fjall, gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-iroh, rmcp, ssh-aws-lc-rs, ssh-ring, tantivy, tantivy-pure, tests, tls-aws-lc-rs, tls-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `half@2.7.1` | inline asm | 12 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-egui, gui-gpui, gui-gpui-kit, gui-iced, tests |
| `heapless@0.9.4` | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 1 `extern "C" { }` declaration blocks; build script names a URL |  | gui-gpui-kit |
| `libm@0.2.16` | inline asm | 17 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-egui, gui-gpui, gui-gpui-kit, gui-iced |
| `md-5@0.10.6` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. | gui-gpui |
| `minimal-lexical@0.2.1` | inline asm | 2 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | tantivy, tantivy-pure |
| `num-bigint@0.4.8` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-gpui |
| `parking_lot@0.12.5` | inline asm | 4 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | base, gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, ref-alacritty, ref-boringtun, ref-ratatui |
| `portable-atomic@1.15.0` | inline asm | other `#[link]` names (other platforms, or libc): zircon; 133 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 10 `extern "C" { }` declaration blocks; build script names a URL | atomics in Rust with inline-asm fallbacks for CPUs that lack native ones. | ref-boringtun, ref-iroh |
| `russh-cryptovec@0.66.0` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | Rust; an inline `asm!` barrier so the compiler cannot optimise away zeroising. | ssh-aws-lc-rs, ssh-ring |
| `rustix@0.38.44` | inline asm | 2 `global_asm!`; 180 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 12 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. | gui-egui, gui-gpui, gui-iced |
| `rustix@1.1.6` | inline asm | 1 `global_asm!`; 194 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 13 `extern "C" { }` declaration blocks; build script names a URL | system calls: the raw-syscall backend uses the `syscall` instruction through `asm!`; no C compiled. | fjall, gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, ref-alacritty, ref-ratatui, rustix-default, rustix-libc, tantivy, tantivy-pure, tests |
| `sha2@0.10.9` | inline asm | 10 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. | gui-gpui |
| `sha2@0.11.3` | inline asm | 6 `asm!` in Rust (any CPU architecture; compiled only where the target matches) | hash function in Rust; assembly or intrinsics on some CPUs, for speed. | gui-gpui, gui-gpui-kit, keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-iroh, rmcp, ssh-aws-lc-rs, ssh-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `tantivy-bitpacker@0.27.0` | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | tantivy, tantivy-pure |
| `twox-hash@2.1.5` | inline asm | 3 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | compress-lz4, compress-ruzstd, fjall, lib-compress |
| `zeroize@1.9.2` | inline asm | 1 `asm!` in Rust (any CPU architecture; compiled only where the target matches) |  | gui-gpui, http-hyper-rustls-ring, http-reqwest-default, http-reqwest-ring, keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-boringtun, ref-iroh, ssh-aws-lc-rs, ssh-ring, tls-aws-lc-rs, tls-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `zlib-rs@0.6.9` | inline asm | 8 `asm!` in Rust (any CPU architecture; compiled only where the target matches); 4 `extern "C" { }` declaration blocks | zlib reimplemented in pure Rust; flate2's Rust backend since 2025. Nothing non-Rust. | gix |
| `zmij@1.0.23` | inline asm | 7 `asm!` in Rust (any CPU architecture; compiled only where the target matches); build script names a URL | float parsing in Rust. | base, gui-gpui, gui-gpui-kit, highlight-fancy, highlight-onig, highlight-tree-sitter, lib-highlight-fancy, lib-highlight-onig, lib-highlight-ts, rmcp, schemars, tantivy, tantivy-pure, tests |
| `aes@0.9.4` | pure, SIMD intrinsics | 99 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. | prims, prims-native, prims-slow, prims-slow-native, tls-rustcrypto, tls-rustcrypto-tls-only |
| `ahash@0.8.16` | pure, SIMD intrinsics | 22 CPU-intrinsic calls |  | gui-egui, gui-gpui, gui-iced |
| `aho-corasick@1.1.5` | pure, SIMD intrinsics | 92 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit, highlight-fancy, highlight-tree-sitter, lib-highlight-fancy, lib-highlight-ts, ref-alacritty, tantivy, tantivy-pure |
| `base64@0.23.1` | pure, SIMD intrinsics | 61 CPU-intrinsic calls |  | gui-gpui-kit, highlight-fancy, highlight-onig, http-reqwest-default, http-reqwest-ring, lib-highlight-fancy, lib-highlight-onig, ref-iroh, rmcp, tantivy, tantivy-pure |
| `bitpacking@0.9.3` | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  | tantivy, tantivy-pure |
| `bstr@1.14.0` | pure, SIMD intrinsics | 18 CPU-intrinsic calls |  | gix, gui-gpui, gui-gpui-kit |
| `chacha20@0.10.2` | pure, SIMD intrinsics | 232 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. | keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-iroh, ssh-aws-lc-rs, ssh-ring, tests, tls-aws-lc-rs, tls-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `chacha20@0.9.1` | pure, SIMD intrinsics | 82 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. | ref-boringtun |
| `crc32fast@1.5.6` | pure, SIMD intrinsics | 74 CPU-intrinsic calls; build script names a URL | CRC32 with SSE4.2/CLMUL intrinsics; pure Rust. | gix, gui-egui, gui-gpui, gui-gpui-kit, highlight-fancy, highlight-onig, lib-highlight-fancy, lib-highlight-onig, tantivy, tantivy-pure |
| `curve25519-dalek@4.1.3` | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  | ref-boringtun |
| `curve25519-dalek@5.1.0` | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  | keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-iroh, ssh-aws-lc-rs, ssh-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `faster-hex@2.1.0` | pure, SIMD intrinsics | 356 CPU-intrinsic calls |  | gix |
| `fearless_simd@1.3.0` | pure, SIMD intrinsics | 8431 CPU-intrinsic calls |  | gui-egui |
| `fixedbitset@0.5.9` | pure, SIMD intrinsics | 37 CPU-intrinsic calls |  | gui-egui, ref-iroh |
| `glam@0.25.0` | pure, SIMD intrinsics | 848 CPU-intrinsic calls |  | gui-iced |
| `hashbrown@0.14.5` | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  | fjall, gix, gui-gpui |
| `hashbrown@0.15.5` | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  | gui-egui, gui-gpui, gui-iced |
| `hashbrown@0.16.1` | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  | fjall, gix, gui-egui, gui-iced |
| `hashbrown@0.17.2` | pure, SIMD intrinsics | 13 CPU-intrinsic calls |  | gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, highlight-fancy, highlight-onig, highlight-tree-sitter, http-reqwest-default, http-reqwest-ring, lib-highlight-fancy, lib-highlight-onig, lib-highlight-ts, ref-iroh, ref-ratatui, rmcp, tantivy, tantivy-pure |
| `httparse@1.10.1` | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  | gui-gpui, http-hyper-rustls-ring, http-reqwest-default, http-reqwest-ring, ref-iroh |
| `image-webp@0.2.5` | pure, SIMD intrinsics | 1 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit |
| `lebe@0.5.3` | pure, SIMD intrinsics | 7 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit |
| `linux-raw-sys@0.12.1` | pure, SIMD intrinsics | 2 `extern "C" { }` declaration blocks; 20 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. | fjall, gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, ref-alacritty, ref-ratatui, rustix-default, rustix-libc, tantivy, tantivy-pure, tests |
| `linux-raw-sys@0.4.15` | pure, SIMD intrinsics | 18 CPU-intrinsic calls | Linux syscall numbers and types in Rust; no code. | gui-egui, gui-gpui, gui-iced |
| `memchr@2.8.3` | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  | base, gix, gui-egui, gui-gpui, gui-gpui-kit, gui-iced, highlight-fancy, highlight-onig, highlight-tree-sitter, lib-highlight-fancy, lib-highlight-onig, lib-highlight-ts, md-diff, ref-alacritty, ref-iroh, ref-vt100, rmcp, schemars, ssh-aws-lc-rs, ssh-ring, tantivy, tantivy-pure, tests, vte |
| `moxcms@0.8.1` | pure, SIMD intrinsics | 595 CPU-intrinsic calls |  | gui-egui, gui-gpui, gui-gpui-kit |
| `pathfinder_simd@0.5.7` | pure, SIMD intrinsics | 1088 CPU-intrinsic calls; build script names a URL |  | gui-gpui |
| `poly1305@0.8.0` | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. | ref-boringtun |
| `poly1305@0.9.1` | pure, SIMD intrinsics | 426 CPU-intrinsic calls | RustCrypto cipher primitives using AES-NI, AVX2 and CLMUL intrinsics: pure Rust, CPU-specific. | keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, tls-rustcrypto, tls-rustcrypto-tls-only |
| `polyval@0.6.2` | pure, SIMD intrinsics | 41 CPU-intrinsic calls |  | ref-iroh |
| `polyval@0.7.3` | pure, SIMD intrinsics | 27 CPU-intrinsic calls |  | prims, prims-native, prims-slow, prims-slow-native, tls-rustcrypto, tls-rustcrypto-tls-only |
| `ppv-lite86@0.2.21` | pure, SIMD intrinsics | 184 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit, tantivy, tantivy-pure |
| `pulldown-cmark-escape@0.11.0` | pure, SIMD intrinsics | 5 CPU-intrinsic calls |  | md-diff |
| `pulldown-cmark@0.13.6` | pure, SIMD intrinsics | 11 CPU-intrinsic calls |  | md-diff |
| `rand@0.10.4` | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  | keys-rustcrypto, prims, prims-native, prims-slow, prims-slow-native, ref-iroh, ssh-aws-lc-rs, ssh-ring, tests, tls-aws-lc-rs, tls-ring, tls-rustcrypto, tls-rustcrypto-tls-only |
| `rand@0.9.5` | pure, SIMD intrinsics | 10 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit, tantivy, tantivy-pure |
| `read-fonts@0.41.0` | pure, SIMD intrinsics | 2 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit, gui-iced |
| `read-fonts@0.46.0` | pure, SIMD intrinsics | 9 CPU-intrinsic calls |  | gui-egui |
| `redb@5.0.1` | pure, SIMD intrinsics | other `#[link]` names (other platforms, or libc): kernel32; 1 `extern "C" { }` declaration blocks; 42 CPU-intrinsic calls |  | redb |
| `sha1dc@0.1.5` | pure, SIMD intrinsics | 392 CPU-intrinsic calls |  | gix |
| `simd-adler32@0.3.10` | pure, SIMD intrinsics | 104 CPU-intrinsic calls |  | gui-egui, gui-gpui, gui-gpui-kit, highlight-fancy, highlight-onig, lib-highlight-fancy, lib-highlight-onig |
| `simdutf8@0.1.5` | pure, SIMD intrinsics | 100 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit, http-reqwest-default, http-reqwest-ring, ref-iroh |
| `str_indices@0.4.4` | pure, SIMD intrinsics | 24 CPU-intrinsic calls |  | gui-gpui-kit |
| `tiny-skia@0.11.4` | pure, SIMD intrinsics | 90 CPU-intrinsic calls |  | gui-egui, gui-gpui, gui-iced |
| `tiny-skia@0.12.0` | pure, SIMD intrinsics | 93 CPU-intrinsic calls |  | gui-gpui-kit |
| `tokio-websockets@0.13.3` | pure, SIMD intrinsics | 18 CPU-intrinsic calls |  | ref-iroh |
| `vello_common@0.4.0` | pure, SIMD intrinsics | 1 CPU-intrinsic calls |  | gui-egui |
| `xxhash-rust@0.8.21` | pure, SIMD intrinsics | 63 CPU-intrinsic calls |  | fjall, gui-gpui-kit |
| `zune-jpeg@0.5.15` | pure, SIMD intrinsics | 206 CPU-intrinsic calls |  | gui-gpui, gui-gpui-kit |
