# Generate the protocol reference

`cargo xtask schema` writes the JSON Schema of every public protocol type of `seam-proto`, and the
reference pages made from the types' doc comments, into `docs/src/reference/protocol/`: one file
`schema/<Type>.json` per type and one page `types-<group>.md` per group of types. Commit the result.

`cargo xtask schema --check` changes nothing and fails, naming each file and the command that
fixes it, when a type or a doc comment changed and the files were not generated again. It is the
first thing `cargo xtask check` does after the plan check, and `cargo test -p seam-proto` makes the
same comparison on every platform.

To add a type to the reference, add it to the one list in `crates/seam-proto/src/schema.rs`. A test
fails for a public type with a schema that is not in the list.

```text
cargo xtask schema [--check]
```
