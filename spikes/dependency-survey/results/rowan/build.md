# Clean release builds with `-j 4`: time and size

On `rowan`. Each family is built alone into an empty target directory after `cargo fetch`, with `-j 4`, one cargo command at a time. Wall time includes compiling every crate of the family's tree. Size is the stripped binary of the family's small program (the musl one is linked with rustc's own `rust-lld`). The 1-minute load average before the build is shown, because other agents build on this machine too (`uptime` when the run ended: 01:27:55 up 11 days,  5:06, 14 users,  load average: 7.02, 4.19, 4.64). Produced by `cargo run --release -p o3survey -- build`.

| family | crates | build wall s (load) | user s | stripped size (glibc) | shared libraries | static musl size | musl with no C compiler |
|---|---:|---:|---:|---:|---|---:|---|
| tantivy-pure | 0 | – | – | build failed: `error: cannot find macro `doc` in this scope /   --> families/tantivy-pure/src/main.rs:11:20 /    /` | – | – | – |
| vte | 4 | 1.1 (3.9) | 1.4 | 0.33 MiB | libgcc_s.so.1, libc.so.6, /lib64/ld-linux-x86-64.so.2 | – | – |
| tls-ring | 44 | 21.7 (3.9) | 67.1 | 3.17 MiB | libgcc_s.so.1, libc.so.6, /lib64/ld-linux-x86-64.so.2 | 3.28 MiB (not static) | fails: `error: failed to run custom build command for `ring v0.17.14` /  / Caused by:` |
| tls-rustcrypto | 101 | 35.4 (4.4) | 119.5 | 3.54 MiB | libgcc_s.so.1, libc.so.6, /lib64/ld-linux-x86-64.so.2 | 3.65 MiB (not static) | fails: `error: failed to run custom build command for `ring v0.17.14` /  / Caused by:` |
