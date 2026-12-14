# 37 · The editor bridge: bringing boards, overlaps, approvals and threads into external editors

Many developers read and edit code inside Neovim, Helix, Zed, Emacs or VS Code even when their agents, panes and boards live in Seam. When this area is finished, any external editor can attach to the running node through one pure-Rust subcommand (`seam ide`, built over `seam-client`): stock multi-LSP editors (`seam ide --lsp`) immediately show active teammate edit-overlap warnings ([27/K6](27-agent-collaboration.md)), stale-proof markers ([31/A11](31-work-and-context.md)) and CodeLens actions from Seam's shared action registry ([26/U1](26-interaction-design.md)) alongside the user's real language server (`rust-analyzer`, `clangd`, `pyright`, `tsserver`), while editors driving the stdio JSON-RPC bridge can send revision-checked `@file:start-end` selections into a thread, inspect live ticket and team status, answer pending approvals ([17/F5](17-safety.md)) and trigger exact file undo ([30/H6](30-history-and-automation.md)) without leaving the file they are reading. Seam parses no programming language of its own, runs no plugin inside `seam-node`, and keeps every approval and file check on the one protocol.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| `seam ide` pure-Rust stdio JSON-RPC client bridge over `seam-client`: workspace-to-board resolution, live active ticket & work-card mirror, `27/K6` file-overlap events, preimage-checked `@file:start-end` send/draft actions through `26/U1`, revision-guarded approval responses and `30/H6` turn undo (`37/E1`, M6) | Declarative VS Code / VSCodium extension wrapper (`cargo xtask dist-ide`, `37/E3`, M8), gated on the owner's "all Rust" exception decision in [05](../05-decisions.md) | Building a language server that parses, indexes or type-checks source code (R12; `../research/mcode-glm.md` `mcode-ide` post-mortem) |
| `seam ide --lsp` minimal zero-parsing overlay Language Server in pure Rust advertising only buffer open/save sync, `diagnostics` (for `27/K6` teammate overlaps and `31/A11` stale evidence), `codeLens` and `executeCommand` so stock multi-LSP editors work with zero editor plugin code (`37/E2`, M6) | Richer native side-panel integrations (inline multi-hunk diff review panes, voice/dictation hooks or JetBrains/ACP bridges) once v1 usage shows which editors warrant deeper host bindings | Running editor plugin code inside `seam-node`, introducing a second protocol beside `seam-proto`, or keeping a separate thread/task cache outside `seam-client` (R3) |
| Generated JSON-RPC schema reference and stock editor setup snippets verified in `03/X3` doc-tests (`37/E1`, `37/E2`, M6) | | Auto-trusting a repository (`16/C2`), auto-attaching `35/S4` sensitive files (`.env*`, private keys), or weakening `17/F5` `fresh-human` approval checks from an editor command |

## Design

### Why an overlay client instead of a custom IDE stack

`mcode` (`../research/mcode-glm.md`, `crates/mcode-ide` and `vscode-extension`) attempted to build both a custom code-parsing LSP server in Rust and a full TypeScript VS Code extension; neither was ever wired to the real agent runtime, leaving dead stub handlers and an unmaintained JavaScript build. Ruling R12 excludes our own language analysis permanently: developers already run mature language servers (`rust-analyzer`, `gopls`, `pyright`, `clangd`), and every modern editor supports attaching **multiple** LSP servers to one buffer.

Area 37 therefore treats the editor strictly as **one more `seam-client` surface** (`13/T1`, `23/V1`) running as a short-lived local child process (`seam ide`) started by the user's editor under the user's OS account:

```
  Editor (Neovim / Helix / Zed / Emacs / VS Code)
    ├── Language intelligence ──────► rust-analyzer / pyright / clangd (untouched)
    └── Seam collaboration & actions ► `seam ide [--lsp]` (seam-client in `seam`)
                                              │  seam-proto (Unix socket / named pipe / paired TLS)
                                              ▼
                                         `seam-node`
```

Because `seam ide` reuses `13/T1`'s connection and reconnect loop, `11/S21`'s joined attach barrier, `23/V1`–`V4`'s view-model projections and `26/U1`'s action registry, there is no second state owner (R3) and no drift between what the editor, the terminal (`13`), the desktop app (`22`) and the phone (`28`) display.

### Mode 1: `seam ide` typed stdio JSON-RPC bridge (`37/E1`)

`seam ide` speaks newline-delimited / `Content-Length`-framed JSON-RPC 2.0 on `stdin`/`stdout` (schema generated and staleness-checked by `03/X2` and `10/P6`), translating editor UI requests directly into `seam-client` mirrors and `seam-proto` calls:

1. **Workspace binding without implicit trust:** Given the editor's open folder, `seam ide` queries `workspace/trust` (`16/C2`) and board folder rules (`31/A1`) read-only. If the folder is untrusted, `seam ide` reports `untrusted` status and offers a preview action; merely opening a repository in an editor **never** grants workspace trust, loads project hooks (`16/C6`) or runs `seam init` (`16/C16`–`C19`).
2. **Preimage-checked file and range references (`@file:start-end`):** When the user invokes an action on a selected range (*Ask about selection*, *Review this change*, *Send range to active thread*, *Link range to ticket*), the request carries `(path, start_line, end_line, buffer_dirty, expected_sha256)`.
   - If `buffer_dirty` is true or the on-disk file's digest differs from `expected_sha256` (the file moved or was concurrently edited by a worker), `seam ide` **refuses** silent line-number drift: it returns a structured `range_stale` / `unsaved_buffer` error so the user saves first or explicitly sends an inline snippet attachment (`27/K2`) labeled as unsaved draft text.
   - Before any path or snippet enters a thread or draft, it passes through `17/F3` and `35/S4`/`35/S11` sensitive-file and secret checks: `.env*`, credential files and secret-matching ranges are rejected locally with the offending rule named.
3. **Shared action registry (`26/U1`):** Actions exposed to editors are not a bespoke command set; they are `26/U1` `ActionId`s marked `scope: editor`, so keybindings, `/` commands, command-palette entries and dry-run previews behave identically across terminal, desktop and editor (`26/U17`).
4. **Live mirrors, approvals and undo:** `seam ide` streams incremental change sets from `23/V3` (`"needs you"` inbox), `23/V4` (team tree, build-slot queue, active workers), `31/A6` (active board and ticket work card) and `14/A9` (focused thread items). Answering an approval calls `approval/respond` (`17/F5`) with the exact `ApprovalId` and `rev` under the user's authenticated local socket principal (`11/S4`) — stale `rev`s fail cleanly if the phone or terminal answered first, and `secret_use` cards carry R4's full target and disclosure fields (`35/S12`). Triggering undo previews and applies `30/H4`–`H6` checked inverses, prompting the editor to reload affected buffers.

### Mode 2: `seam ide --lsp` zero-parsing overlay Language Server (`37/E2`)

For stock editors where installing a custom UI plugin is undesirable or requires a foreign runtime, `seam ide --lsp` wraps `37/E1`'s `seam-client` mirrors behind a minimal, standards-compliant Language Server Protocol endpoint in pure Rust. It advertises **only** four capabilities so it never collides with hover, completion, go-to-definition or formatting from the user's real language server:

- **`textDocumentSync` (open / change-dirty-flag / save / close):** Tracks which files the person currently has open and whether an open buffer has unsaved local edits (`dirty`), gating CodeLens range actions against stale line offsets without indexing syntax trees.
- **`textDocument/publishDiagnostics`:** Publishes non-intrusive `Information` / `Warning` diagnostics on open files from two live node facts:
  1. **`27/K6` worktree edit-overlap spans:** *"Teammate `worker-2` (ticket #14, branch `feat/store`) modified lines 84–112 (2m ago)"*, clearing automatically when the lease releases or merges (`18/W2b`).
  2. **`31/A11` / `33/M12` stale-evidence markers:** When an open file is cited by a ticket or mission check whose `ProofReceipt` went stale after a rule or dependency change.
  Diagnostics never include raw secret values or private sibling content outside the user's read grants (`27/K3`, `34/C3`).
- **`textDocument/codeLens` & `workspace/executeCommand`:** Places lightweight CodeLenses at the top of overlapped hunks or active-ticket files (*"Seam: #14 in progress · 1 approval waiting"*, *"Compare overlap diff"*, *"Start thread on selection"* where the editor passes selection ranges), dispatching directly through `26/U1` and `37/E1`. When no team, board or overlap applies to an open file, `codeLens` returns `[]` so clean buffers stay uncluttered.

### Optional VS Code package emitter (`37/E3`, M8)

Neovim, Helix, Zed, Emacs and Kakoune attach to `seam ide --lsp` via plain configuration files with zero non-Rust code. VS Code requires an extension package (`.vsix`) containing a `package.json` manifest and a thin activation entrypoint to spawn a stdio language client. Because `AGENTS.md` and [02](../02-repo-and-toolchain.md) enforce **All Rust**, `37/E3` is scheduled in **M8** behind the owner's explicit exception question in [05](../05-decisions.md) (analogous to N4 for Android's thin platform binding): if approved, `cargo xtask dist-ide` generates the minimal declarative manifest and wrapper launching `seam ide --lsp` without adding Node/npm to the default `cargo xtask check` build; if declined, v1 and M8 ship `37/E1` and `37/E2` in 100% pure Rust for all native-LSP editors.

### Protocol methods, CLI, and crates

- **CLI (`seam` binary):** `seam ide` (JSON-RPC stdio bridge), `seam ide --lsp` (overlay LSP stdio server), `seam ide config <neovim|helix|zed|emacs>` (prints exact read-only editor configuration snippet).
- **Node protocol (`seam-proto`):** Adds **no** editor-only authority methods to `seam-node`; consumes existing `hello`, `workspace/trust`, `thread/*`, `turn/*`, `approval/respond`, `task/*`, `worktree/*` and `undo/*` methods over `seam-client`. `seam ide`'s own stdio JSON-RPC method catalogue (`ide/status`, `ide/open_thread`, `ide/send_range`, `ide/respond_approval`, `ide/undo_preview`, `ide/undo_apply`, notifications `ide/inbox_changed`, `ide/overlap_changed`, `ide/thread_item`) is schema-generated from Rust types in `seam-client`.
- **Crates:** `seam-client` (`ide` module: JSON-RPC + minimal LSP wire framing over existing view models `23/V1`–`V4` and `26/U1` action descriptors), `seam` (CLI entrypoint), `xtask` (schema doc generator in `37/E1`; conditional `.vsix` packager in `37/E3`). No heavy third-party LSP framework is required if its transitive tree bloats build time — LSP framing is `Content-Length` JSON-RPC over the four message shapes above, audited under `02/B2`.

## Better because the layers are one

- **Live multi-worktree overlap warnings inside the buffer you are typing in.** A standalone coding-agent plugin knows only its own chat tab; because Seam's node tracks every native and guest worker's leased worktree edits (`18/W1b`, `27/K6`), `seam ide --lsp` warns the person in Neovim or Zed the second a background worker on `rowan` edits the same lines on another branch.
- **One approval inbox across editor, terminal, desktop and phone.** Answering a `17/F5` approval from `seam ide` commits against the exact same `rev` in `11/S2`'s journal as tapping Allow on the Android phone (`28/R3`), immediately clearing the card everywhere.
- **Exact brokered undo and secret safety for free.** Sending `@file:40-75` from an editor or undoing an agent's edit (`30/H6`) runs through the exact same `35/S4` sensitive-file floor, `35/S11` scrubber and `30/H4` conflict checker as the terminal composer — zero duplicated safety logic.

## Work packages

Ordered. Each package is sized for one agent in one worktree for one to three days, touches a stated set of crates, and has a check that proves it is done. Mark its milestone and list it in the roadmap using the [package table format](../README.md#package-tables-and-milestone-lists).

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 37/E1 (M6) | Expose board context, overlap, range mentions, diff decisions and undo over the Rust `seam ide` stdio JSON-RPC bridge with generated schemas · 2.5 days | client, seam, xtask | 13/T1, 23/V1, 23/V3, 27/K6, 30/H6, 31/A6, 17/F5, 10/P6, 03/X2, 16/C2, 26/U8, 23/V4, 27/K2, 11/S21, 03/X3, 26/U1, 23/V2 | Attach to a running node from a scripted client. Observe a ticket and an overlapping edit within one delivered frame. Send the selected revision to a draft, reject a moved or unsaved range, approve a diff under the actual principal, undo the turn and confirm disk state. Reject a forged principal. |
| 37/E2 (M6) | Offer Seam diagnostics, CodeLens and commands through `seam ide --lsp` alongside the user’s language server · 2 days | client, seam | 37/E1, 31/A11, 33/M12, 03/X3 | Run both servers under a headless multi-server client. Show an overlap at the right range and a stale proof. Claim a ticket and open the diff through CodeLens. Revocation removes private results. No parsing service or periodic wake is added. |
| 37/E3 (M8) | Gate the VS Code and VSCodium launcher on the owner’s language decision. On approval build the command palette and status integration with `cargo xtask dist-ide` · 2 days | xtask, seam | 37/E2 | A recorded refusal leaves no shipped extension or support claim. On approval compare two independently produced VSIX payloads, validate the manifest, launch the installed extension in a real host and exercise an E2 command. Default checks need no Node or npm. No publication. |

## Tests

- **Default offline suite (`cargo xtask check`):**
  - *`37/E1` real-node JSON-RPC integration:* Drive `seam ide` over stdio pipes against a real in-process `seam-node` + fake provider (`15/L2`, never a mock node): attach in an untrusted repo (verifying zero auto-trust), trust explicitly, start a thread from a file range, mutate the file on disk and verify `range_stale` refusal, mark buffer `dirty` and verify `unsaved_buffer` refusal, attempt to send `.env:1-5` and verify `35/S4` denial, race an approval answer against a second terminal client (`stale` on the loser), and execute `30/H6` undo.
  - *`37/E2` dual-LSP coexistence & negative-control harness (`36/Q1`):* Run a scripted multi-LSP client connected simultaneously to a fake primary language server (serving completions/hover) and `seam ide --lsp`: trigger a `27/K6` overlapping edit in a sibling worktree and assert an LSP `publishDiagnostics` warning arrives on the exact range within one event frame, clears on worktree release, never interferes with primary LSP responses, and fails under a `36/Q1` dropped-event negative control.
  - *Schema & doc-test freshness:* `03/X2` verifies `seam ide` JSON-RPC reference docs match Rust types; `03/X3` validates `seam ide config` snippets.
- **Opt-in real-editor interop (`tests/interop/`):** Headless stock editor test (e.g., `nvim --headless` driving `vim.lsp.buf.code_action` / `execute_command` against a live `seam` binary in a temporary home, plus headless VS Code host run in `37/E3` if M8 exception is approved) so "handshake passes" cannot mask an unusable stock editor binding.
- **Budgets:** Idle `seam ide --lsp` with 20 open buffers uses `< 5 MB` RSS and **zero** periodic wakeup timers (`10/P4` push events only); overlap event to LSP `publishDiagnostics` frame `< 5 ms` median on localhost.

## Documentation

- **Operator book (`03`):** *"Using Seam from your editor"* — 2-minute setup snippets for Neovim, Helix, Zed and Emacs (`seam ide config`), how teammate overlap diagnostics and CodeLenses work, why unsaved buffers ask before sending line ranges, and how approvals and undo stay synchronized with terminal, desktop and phone.
- **Generated reference (`03/X2`):** `seam ide` CLI flags, `seam ide` stdio JSON-RPC method/notification reference, and `26/U1` `scope: editor` actions table.
- **Decision record (`03/X5`, `05`):** Owner ruling on `37/E3` (whether a minimal declarative `.vsix` manifest/launcher is permitted as a packaging exception to "All Rust" in M8).

## Risks and open questions

| Risk or question | What settles it |
|---|---|
| An LSP handshake unit test passes while a real stock editor rejects `codeLens` / `executeCommand` payloads or stalls on shutdown | `37/E2` includes an opt-in headless stock-editor interop run (`nvim --headless` / stock LSP client) exercising real buffer open, diagnostic receipt, command invocation and clean EOF exit. |
| Visual noise in editors from unwanted CodeLenses or diagnostics on every file | `seam ide --lsp` emits diagnostics *only* on active `27/K6` overlaps or `31/A11` stale proofs, emits `[]` CodeLenses on files with no active ticket/overlap unless enabled in `16/C1` settings (`ide.codelens = "active" \| "all" \| "off"`), and is checked in M6's `26/U16e` usability pass. |
| Whether VS Code's `.vsix` manifest/activation shim is permitted under "All Rust" (`37/E3`) | Owner question recorded in [05](../05-decisions.md) (`completion-4.md` "For the owner"); `37/E1` and `37/E2` ship in M6 in 100% pure Rust regardless of the answer, and `37/E3` runs in M8 only if approved. |
| Unsaved editor buffers drifting out of sync with on-disk line numbers read by agents | `37/E1` and `37/E2` track `textDocument/didChange` dirty state and verify `expected_sha256` preimages before attaching `@file:start-end`, refusing drifted line numbers rather than feeding the model the wrong code. |
