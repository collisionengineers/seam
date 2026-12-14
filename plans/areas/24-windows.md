# 24 · Windows: the full Seam on Windows

Version 1 puts the node on Linux and only the desktop app on Windows. Nothing here has been run on Windows; it is a design with the spikes that must prove it. This plan is for what comes after: a **node that runs on Windows itself**, so panes, agents, teams and the mesh work on a Windows machine with no WSL. It is written now so that nothing in version 1 makes it hard, and so the work can start the day version 1 is stable. When this area is finished, `seam.exe` on Windows does what `seam` does on Linux, a Windows node is a full member of the mesh, and the desktop app can show local panes.

## Scope

| In the Windows release | Later | Never |
|---|---|---|
| The node as a per-user background process; start on demand; named-pipe or unix-socket endpoint | Run as a Windows service for machines nobody is logged in to | A kernel driver |
| Terminal panes on the Windows pseudoconsole (ConPTY): PowerShell, cmd, any console program, vendor CLIs | WSL distributions as first-class pane targets with shell integration | Requiring administrator rights for ordinary use |
| The holder for pseudoconsole handles | IP mode of the mesh on Windows (needs a tunnel driver) | |
| Native agent with all tools; shell tool on PowerShell | | |
| Sandbox for tool commands: only the modes Windows can enforce (decided by the W4 spike; restricted tokens, access lists, job objects, firewall filters are the candidates), the rest refused | | |
| Mesh member (already true for the desktop app) | | |
| Terminal client in Windows Terminal and inside the desktop app | | |
| Guests that have Windows builds | | |
| Installer, update, `seam doctor` for Windows | | |

## What version 1 must do so this stays cheap

These are rules for M0 to M7, checked in review:

1. **No OS call outside `seam-sys`** in our crates. (A convention for portability, checked by a lint with listed exceptions. It is not a security boundary: `std` and dependencies call the OS too. Security is the broker's handles and the sandbox, on each system.) The traits there are written for both systems from the start: `Pty` (open, resize, read, write, child exit), `ProcessTree` (spawn with limits, usage, kill; `freeze` is optional in the trait, since Windows jobs have no general equivalent), `LocalEndpoint` (listen, connect, peer identity), `Sandbox` (profile in, confined spawn out, or a refusal), `Holder`, `SecretStore`, `Service`.
   The lint refuses constructs it cannot follow, and review checks intent under this portability convention.
   API exceptions name the exact API, source file and count.
   The lint checks workspace macro definitions and invocations across crates and scans built-in, tool and derive helper attributes, with file-specific named exceptions for third-party macros (including attribute macros and derives) outside the approved list.
2. **Paths** are our own type (`seam-base`), never string concatenation; no assumption of `/`, of case sensitivity, or of a home folder layout. Permission to touch a file is never decided from a path string on either system (on Windows: device names, UNC paths, reparse points, alternate data streams, short names); it is decided by opening relative to an allowed directory handle.
3. **No `fork`.** Child processes are always spawned from a description. (The holder design already assumes this.)
4. **No signals in the design.** Interrupt, terminate and "window size changed" are operations on `Pty` and `ProcessTree`; Linux implements them with signals, Windows with console control events and job objects.
5. **Shell is a setting.** The shell tool and command blocks do not assume POSIX syntax; the command parser in safety has a dialect.
6. **CI builds for Windows every portable crate from the day it exists** (`seam-base`, `seam-proto`, then `seam-vt`, `seam-client`, `seam-llm`, `seam-agent`, `seam-net` as they land; the desktop app needs most of them anyway), and runs their unit tests on the Windows machine.
7. **The Windows pieces the desktop app needs are built with the app, not with this plan**: the per-user key store and the authenticated client connection (`22/D5`).

## Design

| Linux (version 1) | Windows |
|---|---|
| PTY (`openpty`), `TIOCSWINSZ`, child in a session | ConPTY: `CreatePseudoConsole`, `ResizePseudoConsole`, pipes for input and output. The pseudoconsole translates console API calls into escape sequences, so `seam-vt` is mostly unchanged. Known differences: it repaints on resize, it filters some sequences, a few modes (mouse, bracketed paste) need recent Windows builds. Most are handled in `seam-sys`; where input, resize or close behave differently enough, the pane layer above gets a flag |
| unix socket in a private folder, peer uid | named pipe (or a unix socket, which Windows also has) in a per-user namespace. The access list keeps other *users* out; it does not tell the person's client from an agent's process, since both run as that user. So, as on Linux for sandboxed children: every agent, extension and guest gets its own scoped token, and the pipe's client token is only the first check. The server creates the pipe so that a name created earlier by someone else is refused, and rejects remote clients |
| namespaces, Landlock, seccomp | **per policy, only what can be enforced.** A restricted token, low integrity and a job object limit privileges and processes; by themselves they are *not* a file or network policy. File confinement needs access lists set on the allowed roots for a dedicated sandbox identity, plus handle inheritance switched off. Codex's Windows sandbox (`references/codex/codex-rs/windows-sandbox-rs`) is the reference: restricted tokens carrying capability identifiers, access lists on the allowed roots, job objects and firewall filters, with a one-time **elevated** setup for its stronger mode; it uses no AppContainer profile and no integrity label, and its unelevated backend refuses read-only and deny-read policies because it cannot enforce them (`src/lib.rs`). AppContainer is a second candidate to test, not a known answer. The Windows probe therefore maps each mode to "enforceable without setup", "enforceable after a one-time elevated setup", or "refused" |
| cgroup v2 per agent | one job object per agent: the process is created *inside* the job (a process attribute at creation, or created suspended, assigned, then resumed), with breakaway disabled, process and memory limits set, and kill-on-close; who holds the last handle (the holder, when in use) decides when that fires. Nested jobs and a host that already runs us inside a job are tested cases |
| network namespace + node proxy | proxy variables in the environment are a convenience, not confinement: a child can open sockets directly. Network `none` and `allow-list` are offered only where the OS enforces them for that sandbox identity (AppContainer without network capabilities; or firewall rules for the sandbox accounts, which need elevation to install and can be overridden by machine policy, so the probe checks they are really in effect). Otherwise the profile is refused |
| holder is the only reader and writer of each PTY ([areas/11](11-node-and-store.md)) | the same: the holder creates and keeps the pseudoconsole, its pipes, the process and job handles, is the only reader, and serves numbered bytes, input, resize and close to the node over its own authenticated pipe. Whether a pseudoconsole can be handed between processes at all is not assumed: the design does not need it |
| systemd user service | a per-user background process started at login (registry run key or scheduled task); a real service later |
| secrets in a 0600 folder, key from the keyring | Windows credential store / DPAPI for the current user |
| bash, zsh, fish integration | PowerShell integration (a prompt function that emits the same marks); cmd gets the fallback. The rule engine has a PowerShell dialect that recognises a small safe subset and asks for everything else |
| `git` program | Git for Windows; long paths and line endings handled in the worktree code |

The terminal client on Windows runs in Windows Terminal (it speaks the escape sequences we need) and is the same crate; its input layer needs the Windows console input mode with virtual terminal input enabled.

WSL: a Windows node can open a pane into a WSL distribution by running `wsl.exe` in a pseudoconsole. A better arrangement for a machine with WSL is two nodes, one in WSL and one on Windows, joined by the mesh; then each side's sandbox and paths are native.

### Added with the completion plan (2026-12-14)

The completion plan added five packages: two small ones at M0 that keep the Windows build honest early, and three at M8 that turn the sandbox spike into enforcement and set the macOS boundary.

**`24/W11`** and **`24/W12`** close two issues found during M0 (#77, #78). `W11` makes the journal boundary use portable path types, so a Unix byte path and a Windows wide path are both read on both systems and a conversion that would lose data fails before the path is used. It builds on `24/W0` and `11/S2`. `W12` extends the exception file of `24/W0`: a host-only helper may use an OS API, but only for the targets it declares, and a portable client fixture that imports it fails CI. Neither is a place to add Windows behaviour; they only keep the portable crates portable.

**`24/W13`** and **`24/W14`** build what `24/W4` only probes. `W4` records which modes can be enforced; `W13` implements file and process confinement for the modes it allows (access lists for the sandbox identity, handle inheritance off, the job object of `24/W3`), and `W14` adds private use, child creation, network confinement and Windows credential storage. After `W13`, the full `W4` escape suite runs again on the production enforcement, for ordinary and elevated users. A boundary that is missing refuses execution; the packages must not fall back to a weaker mode or to proxy variables as confinement. `24/W6` and `24/W8` wait for `W14`.

**`24/W15`** records what macOS support would need, as the last row of "Risks and open questions" says it will be written when wanted. It lists which PTY, signing, broker, sandbox and performance fixtures can run on a real host. Where no host is available it blocks support in writing. It must not infer that macOS works because Linux does, and it adds no macOS code.

## Better because the layers are one

A Windows machine today can only carry single guest panes over ssh (`research/tmc-today.md`, "Other machines"). As a node it runs teams, has an approval inbox and a sandbox, and its panes appear in any window on any other machine.

## Work packages

Ordered; started after version 1 unless a track is idle earlier.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| W0 (M0) | Portability rules enforced: a lint that our crates above `seam-sys` use no OS API (with a listed exception file), and Windows CI for each portable crate as it lands | xtask, CI | — | CI job red on a violation; runs on every pull request from M0 |
| W1 (M8) | `seam-sys` on Windows: `LocalEndpoint` with scoped tokens, paths, `Service` | sys | W0, 22/D5 | node starts, the person's client connects; adversarial tests: another user, a process of the same user without a token, a sandboxed child, a pipe name created beforehand, a remote client: all refused |
| W2 (M8) | `Pty` on ConPTY with resize and exit; the bench traces through a real pseudoconsole | sys, mux | W1, `12/M7` | PowerShell, vim (Windows build), and each vendor CLI with a Windows build run correctly in a pane; documented list of pseudoconsole differences and where each is handled |
| W3 (M8) | `ProcessTree` on job objects: creation inside the job, limits, usage, kill tree | sys | W1 | a child created during spawn cannot escape; breakaway is refused; nested-job hosts handled; a process bomb stops at its limit; no orphan after kill, also after a node or holder crash |
| 24/W4 (M8) | Windows sandbox spike for file, process and network policy without elevation and after one-time elevated setup. Fail closed. Build the qualified modes in `24/W13` and `24/W14` after the spike · 2 days | sys, safety | 24/W3, 24/W11, 17/F1, 17/F6 | Record the mode × enforcement table in `docs/src/decisions/`, including unsupported modes. The Windows escape suite must pass for every mode the probe allows, covering ordinary and elevated users, reparse points, inherited handles, job limits, direct IPv4 and IPv6 sockets, DNS, loopback and attempts to read the node’s keys. Test refusal of every other mode for both token types. Run no live agent in the probe. Repeat the file and process tests on the production broker in `24/W13` and the complete suite in `24/W14`. |
| W5 (M8) | Holder for pseudoconsoles as sole reader | sys | `W2`, `11/S12` | the take-back tests of 11/S12 on Windows: node killed mid-sequence, ring wrapped, holder crash (panes lost, reported), no deadlock on close |
| 24/W6 (M8) | Shell tool and command blocks on PowerShell. Rule-engine dialect · 3 days | tools, safety, mux | 24/W2, 24/W4, 24/W14 | The agent task suite passes on Windows. A PowerShell line outside the safe subset asks. A PowerShell command and native executable hit the same protected paths. A refused use never reaches either child. |
| W7 (M8) | Terminal client input on the Windows console | tui | W1, `13/T3` | key and mouse test matrix passes in Windows Terminal |
| 24/W8 (M8) | Guests with Windows builds, adapters checked · 2 days | guest | 24/W2, 19/G4, 19/G7, 19/G9, 19/G11, 19/G12, 19/G13, 24/W14, 19/G24 | Acceptance test per adapter on Windows. Revoke a running seat, replay an unknown delivery and report the actual tier. No fallback outside confinement. |
| 24/W9 (M8) | Desktop app shows local panes of a Windows node. Installer installs both · 2 days | desktop, xtask | 24/W5, 24/W6, 22/D10 | One install gives a working node and app. User-mode clean install, login restart and update leave one local node. A separate user cannot attach. Remote Linux work remains reachable. |
| W10 (M8) | `seam doctor` for Windows; docs | sys, seam | `W0`, `W1`, `W2`, `W3`, `W4`, `W5`, `W6`, `W7`, `W8`, `W9`, `11/S8` | a fresh Windows machine reaches a first agent turn following the guide |
| 24/W11 (M0) | Use portable path types at the journal boundary (#77) · 1 day | base, store | 24/W0, 11/S2, 10/P1 | Read a Unix byte path and a Windows wide path on both systems. A lossy conversion fails before use. |
| 24/W12 (M0) | Confine the host-tool build exception to its declared targets (#78) · 1 day | xtask | 24/W0 | An OS-only host helper builds where allowed. Its import by a portable client fixture fails CI. |
| 24/W13 (M8) | Implement qualified Windows file and process confinement · 3 days | sys, safety | 24/W4, 24/W3, 35/S6 | Repeat the G3 file and process fixtures with reparse points, renamed paths, inherited handles and surviving descendants. A missing boundary refuses execution. |
| 24/W14 (M8) | Windows private use and network confinement · 3 days | sys, safety | 24/W13, 17/F8, 35/S13 | Prove denial and scoped use across child creation, networking and Windows credential storage. Block any profile the host cannot enforce. After W13, run the complete `24/W4` Windows escape suite on production enforcement for ordinary and elevated users. Every enabled mode must pass and every unsupported mode must refuse launch. |
| 24/W15 (M8) | Publish macOS feasibility, blockers and qualification boundary · 2 days | sys, xtask | 24/W10 | Record which PTY, signing, broker, sandbox and performance fixtures can run on a real host. If none is available, explicitly block support. No inferred compatibility. |

## Tests

The same end-to-end suite as Linux, run on the Windows machine nightly from W1 on. The escape suite has a Windows variant. Pseudoconsole behaviour is checked against the trace corpus with a list of accepted differences.

## Documentation

`docs/src/guides/windows.md`, `docs/internals/platform-layer.md` (the `seam-sys` traits and what each OS guarantees), `docs/src/reference/sandbox-windows.md` (what is and is not enforced).

## Risks and open questions

| Question | Settled by |
|---|---|
| How much confinement does Windows give without administrator rights, and how many developer tools break inside AppContainer? | W4 spike, starting from Codex's implementation (which uses an elevated setup for its stronger mode: that is not an unelevated solution); the result decides which modes exist on Windows and whether a one-time elevated setup is offered |
| Pseudoconsole fidelity for full-screen agent CLIs | W2 with each vendor CLI; differences listed and handled in `seam-sys` where possible, behind a flag in the pane layer where not |
| Named pipe or unix socket for the local endpoint | W1 measures both; pi's p4 server does not run on Windows because of pipe access rules (`research/pi-server.md`), so the access list is tested adversarially |
| macOS | same shape as this plan (its own `seam-sys` implementation: PTYs are POSIX, sandbox is different); written when wanted |
