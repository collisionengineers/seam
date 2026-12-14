# 22 · The desktop app

A native window onto a node. When this area is finished, a person on Windows opens `seam-desktop`, sees the sessions of a Linux node (their WSL machine, or a server anywhere on the mesh), watches terminal panes live, reads agents' transcripts as formatted text, types into any agent's composer or any terminal, answers approvals, and sees the team, the tasks, the costs and the network at a glance. Nothing runs in the app: closing it changes nothing on the node.

It is one more client of the protocol. It has no private interface to the node.

## Scope

| In version 1 (Windows) | Later | Never |
|---|---|---|
| Connect to a node: local (WSL on the same PC) and over the mesh; pairing; several nodes | Linux and macOS builds (the code is portable; we test Windows first) | The app never renders HTML; it may serve an artifact to the system browser ([32](32-artifacts.md)) |
| Terminal panes: GPU-drawn grid, input, mouse, selection, copy/paste, scrollback | Local panes on the Windows machine itself (needs the Windows node: [areas/24](24-windows.md)) | The app holding state the node needs |
| Agent panes: transcript as formatted text, tool calls, diffs, images; composer with Windows input methods | Embedded web preview of a named port; a web view for artifacts: looked at again after M6, only if leaving the window hurts ([32](32-artifacts.md), N25) | |
| Layout: sessions, windows, splits, tabs, zoom, the pane wall (live thumbnails) | Voice input; a phone app | |
| Views: approval inbox, team tree, task board, mail, jobs and workflow runs, usage and cost, network map, node list; boards, tickets and their threads (`D-b1`, `D-b2`: drag and drop included); the artifact card and its question panel with *Open* (`22/D13`) | Session and team timeline with replay (`23/V10`, M8) | |
| Notifications (Windows toasts) for approvals, finished turns, failures | Editing files in the app | |
| Command palette, key bindings shared with the terminal client where they make sense | | |
| Installer, auto-update with rollback, key in the Windows credential store | | |

## Design

### What it is made of

```
seam-desktop
├─ shell          windows, tabs, docking, command palette, settings, notifications   ← GUI toolkit
├─ terminal view  glyph atlas, cell quads, cursor, selection, scrollback fetch       ← our GPU code
├─ agent view     blocks from seam-client: markdown, code, diffs, images; composer    ← toolkit text + our blocks
├─ views          inbox, tree, board, mail, jobs, usage, map                         ← toolkit widgets
└─ seam-client     connection, mirrors of node state, view models   (shared with seam-tui)
   └─ seam-net     this app is a mesh member with its own key        (areas/20)
```

Everything below `shell` that is not drawing is in `seam-client` and shared with the terminal client: the connection, reconnect and resync, the mirror of each attached object, and the **view models**. For an agent pane the view model turns items into blocks (paragraphs of styled text, code blocks, a diff, a tool call with a fold state, an approval with its buttons); `seam-tui` draws blocks as cells and `seam-desktop` draws them with real fonts. Each kind of item is laid out once.

### How the display reaches it

"The display is streamed from the node" means, exactly:

- **Terminal panes**: the node sends grid snapshots and acknowledged diffs ([areas/10](10-protocol.md)); the app keeps a copy of the grid and draws it. The app sets a rate and detail level per pane: the focused pane at full rate, visible panes at a lower one, thumbnails on the wall at one or two frames a second, hidden panes nothing. Over a relayed or slow link the node skips frames, so the app shows the newest picture it could get and never a backlog, and never slows the program. When nothing arrives (the link is down or blocked) the pane is marked stale with its age, and resyncs when the link is back.
- **Agent panes**: the app attaches to the thread and receives items and text deltas; it attaches a pane only when it wants the picture of a terminal.
- **Views**: subscriptions to node state (roster, tasks, approvals, usage, mesh map).

### How typing reaches an agent

The owner's picture: "the desktop app sends a message into the server, which lands in an agent's composer; the agents still run in interactive mode." Both kinds of agent work that way:

- **A native agent**: the composer in the app is a real Windows text field (input methods, spell check, paste of images and files). Enter sends `turn/start` (or `turn/steer` while the agent works). The node commits it to the thread's queue and every other client watching that agent sees it appear. The draft is saved in the node per person, so half-typed text follows the person from the app to a terminal.
- **A guest** (Claude Code, Codex, pi… in a terminal pane): typing in the pane goes to the PTY as key events and lands in the vendor's own composer. A "send to agent" box above a guest pane uses the same delivery path as team mail (paste and submit through the adapter), so a long message is not typed key by key.

In both cases the agent is a live interactive session in the node; the app is one of possibly several people looking at it. The layout, the menu, the composer's `/`, `@` and `!`, the mouse actions and the connect flow are specified once for both clients in [areas/26](26-interaction-design.md); this plan builds them for the window.

**Attachments** (a pasted image, a dropped file) are uploaded to the node as blobs before the message is sent: checked against the person's permission on that thread, limited in size (setting; default 20 MB each) and in total per thread, cancellable, shown with progress, and kept as long as the item that names them. Whether a model can take the file type is the model layer's answer (areas/15), shown before sending.

### The toolkit

A Rust GUI toolkit draws the shell and the text; our own GPU code draws terminal grids (a glyph atlas and one quad per cell: a few hundred lines on `wgpu`, the same on every toolkit). The choice is made by a spike, not here. What the spike must show on Windows:

| Must show | Why |
|---|---|
| Japanese and Chinese input into the composer, emoji, right-to-left text | the composer is where people type; this is the classic failure of Rust toolkits |
| A 10 000-item transcript scrolling at full frame rate, with text selection across blocks | agent panes are long formatted documents |
| 24 terminal panes updating at once | the pane wall |
| Docking: tabs, splits, drag a pane to another window | the layout is the product |
| High-DPI and mixed-DPI monitors, system dark mode, a screen reader reading the transcript | Windows basics |
| Binary size, cold start time, idle memory, clean build time | the "light" requirement |

Candidates (versions on crates.io, 2026-12-05):

| Toolkit | For | Against |
|---|---|---|
| `gpui` 0.2 with `gpui-component` 0.12 | built for exactly this (an editor with a terminal and an agent panel); best text; fast | young as a public crate; API moves with its parent project; heavy build; Windows support is the newest of its platforms |
| `iced` 0.14 | stable architecture; a full terminal app has been built on it; good text through `cosmic-text` | docking and rich selectable documents are ours to build |
| `egui` 0.38 | fastest to build with; docking exists; easy custom GPU drawing | input methods and rich selectable text are its weak side; immediate mode redraws need care for idle cost |
| `slint` 1.19 | strong input methods and accessibility | its own markup language (is that "all Rust"?); custom GPU views are harder |

The partner proposed `egui` with input methods as the risk to test first; my expectation is `gpui` or `iced`. The spike builds the same small app three times (one terminal pane from a real node, one transcript, one composer, one docked split) and fills in the table with measurements. Because connection, state and view models are in `seam-client`, replacing the toolkit later costs the drawing, layout and input layer of the app (most of `seam-desktop`), not the product's logic.

### Connection, identity, install

- **First run**: the app creates its device key, kept in the Windows credential store for the current user, and pairs with a node. M2 `22/D5` uses the one-node identity, grants and pairing of [area 20](20-mesh-network.md) (`20/N1a`, `20/N2a`, `20/N5a`). M5 `20/N1`, `20/N2` and `20/N5` extend them to mesh membership. In the [pairing flow](26-interaction-design.md) the node shows a single-use code that expires in minutes and allows only a few guesses. The password-authenticated key exchange uses the code without sending it or allowing offline guesses. Someone who learns the code in time could still race the real device, which is why the code alone admits nothing: both sides show three words derived from the whole exchange, and the person compares them and confirms on the node, with the device's name, before picking what the device may do. The node records the device with those permissions; revoking is one command on any node and takes effect on open connections.
- **Local node on the same PC (WSL)**: before the mesh's links exist, the app reaches the node over TCP with TLS, both ends authenticated by device key (`10/P5a`). The node listens only when this is turned on, on loopback inside WSL; WSL forwards that port to Windows. The app finds it by asking WSL for its distributions and reading the node's published port. The same pairing applies: being on the same PC is not treated as proof of being the same person. This is what lets a first desktop build follow M2 instead of waiting for M5.
- **Several nodes**: the app lists the mesh's nodes; a window can show panes from several.
- **Install and update**: one installer. The app updates itself only from releases signed with our release key ([05](../05-decisions.md) O10): it checks the signature and the version (never installs an older one unless the person asks for a rollback), keeps the previous version, and goes back to it if the new one fails to start or to connect. An app and a node work together within the protocol's compatibility range ([areas/10](10-protocol.md)); outside it the app says which side must be updated and offers to do it.

### What it shows that a terminal cannot

1. **The approval inbox** with the full command, the diff rendered, the agent's reason, its place in the team, and one click to allow once, allow for the session, or deny with a message. An answer always names the approval's revision, so a stale, duplicate or no-longer-entitled answer is refused by the node.
2. **The team as a live tree or graph**: state, model, current tool, tokens, cost; click to open that agent's pane.
3. **The pane wall**: every pane of a team as a live thumbnail.
4. **A diff view** of an agent's worktree beside its transcript, updating as it edits.
5. **Rich transcripts**: formatted text, tables, images, folded tool output, links to the pane and command block a tool call ran in ("show me this command's terminal").
6. **The network map**: nodes, direct or relayed links, latency, what runs where.
7. **Usage**: tokens and cost per agent, team, model and day, with budgets.
8. **Windows notifications.** A finished turn shows its answer. An approval shows what is asked; small ones (the whole request fits in the notification) can be answered there, anything with a diff, anything long, and every `fresh human` checkpoint opens the full card first.
9. **Drag and drop**: a file or screenshot onto a composer uploads it to the node and attaches it.
10. **Search** across transcripts and scrollback (as far as the node offers it in that milestone).

### Added with the completion plan (2026-12-14)

**`22/D14`** tests the desktop views against a live node with data in them. It drives a seeded node from the installed Windows client and renders the `16/C12` extension views (vault-journal, usage-report and cloud-jobs). Each is compared with the terminal on the same node action, and each disabled state is checked. Move a ticket and compare its ID, state and failed integration result (`33/M14`) with independent node reads. Change an input to an earlier passing check and verify that the ticket marks the `31/A11` receipt stale. Compare the `22/D9` route with node diagnostics, partition the link and check that link health becomes unknown with the age of the last observation. It then restarts with stale state and one revoked grant. The read-only fallback shows the age of the data and refuses stale mutations until the client has resynced. Check that the current route and ticket return while revoked data stays hidden. `22/D12` waits on it, and it adds no view of its own.

## Better because the layers are one

- The app is a mesh member, so there is no VPN client to install, no ssh tunnel to keep open and no port to open on the machines being connected (machines on different networks need the relay to be reachable: [05](../05-decisions.md) O8).
- One protocol gives it terminals, agents, teams and the network in one connection; a "desktop app for tmux" could only show cells.
- The same view models drive the terminal client, so a feature built once appears in both.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| D0 (M1) | **Toolkit spike** (starts in M1), one small app per candidate, each its own package of one to three days: D0a `gpui`, D0b `iced`, D0c `egui` (D0d `slint` only if the "all Rust" answer allows its markup). Each: one terminal pane from a real node, one transcript, one composer, one docked split; the measurements and checks of the table above, on the Windows machine | spike branch | 10/P7 | a written comparison in `docs/src/decisions/` with the numbers; the owner picks with our recommendation. Record which candidates can build for Android and start a debug app there, and why any candidate is ruled out; R0 tests the surviving toolkits on the owner's phone |
| D1 (M2) | `seam-client` on Windows: reuses the connection, reconnect and mirrors of `13/T1`; builds and runs its tests on Windows in CI | client | 13/T1, 10/P4 | the same e2e suite passes with the client on Windows against a node on Linux |
| D2a (M6) | Terminal view, drawing: glyph atlas, cells, cursor, wide and combining characters, colour, rate control | desktop, vt | D0, 12/M10, `22/D5` | the bench traces replay with grids identical to the terminal client's, and rendered images match reference images within a tolerance (catches missing glyphs and wrong shaping, which grid equality cannot); 24 panes at once hold frame rate |
| D2b (M6) | Terminal view, input: keys, mouse, selection, copy and paste, scrollback by range | desktop, client | D2a | the key and mouse matrix of the terminal client passes through the app; selection across wrapped lines copies the right text |
| D3a (M6) | Agent view: block renderer, markdown, code highlight, diff, images, folds, selection across blocks | desktop, client | D0, 14/A9, `22/D5` | 10 000-item transcript scrolls at frame rate; reference images per block kind |
| D3b (M6) | Composer: real text field, input methods, `/` and `@` menus, attachments with upload, drafts | desktop, client | `D3a`, `26/U6`, `26/U7`, `26/U8` | scripted input-method test (Japanese, Chinese, an emoji picker, a dead-key layout) types the expected text; a draft made in the app appears in the terminal client |
| D4a (M6) | Shell: windows, tabs, docking with drop zones, zoom, sidebar and side panel | desktop | D2b, D3b | the mouse table of area 26 passes |
| D4b (M6) | The menu, settings form, key presets | desktop, client | `D4a`, `26/U1`, `26/U13` | a person can run a whole session without the terminal client |
| D5 (M2) | Create `seam-desktop` and its README for the pairing preview. The full shell follows at M6. Local connection to a WSL node over authenticated device TLS; one-node pairing flow, credential store and live revocation | desktop, net | `D1`, `10/P5a`, `20/N1a`, `20/N2a`, `20/N5a` | fresh PC: install, pair, attach in under a minute; a second Windows user on the same PC cannot use the first one's key; a revoked device is cut off while connected; a wrong, expired or replayed code is refused and attempts are limited |
| D6 (M6) | Views: inbox, team tree, task board, mail, jobs, usage | desktop, client | D4a, 23/V4 | each view matches the terminal client's data in a scripted team run; stale, duplicate and wrong-principal approval answers are refused |
| D7 (M6) | Pane wall and the diff view | desktop | D2a, D6 | 30 thumbnails cost the node under a measured budget (target: 5% of one core) |
| D8 (M6) | Notifications; drag and drop upload | desktop | D4a, D3b | a small approval can be answered from a notification; a `fresh human` one opens the card |
| D9 (M6) | Mesh connection, node list, network map, the connect view | desktop, net | `20/N4`, `20/N8`, `20/N9`, `20/N14`, `26/U12` | attach to a node on another network through the relay with UDP blocked; move between networks without restarting the app; link state shown truthfully throughout |
| 22/D10 (M6) | After the release-signing decision in [05](../05-decisions.md) O10, package the Windows installer and signed updater with rollback through the release verifier · 3 days | xtask, desktop | 22/D4b, 36/Q15 | Update, failed update and rollback tested on a clean Windows machine. An unsigned or older package is refused. Clean real Windows install and upgrade from previous package preserve pairing and drafts. An obsolete signature never runs. Test uninstall with and without explicit data removal. |
| D11 (M6) | Accessibility: keyboard reaches everything; a screen reader reads the transcript, the inbox and the menus; contrast in both themes | desktop | D6 | those three are met (they are the minimum, not "findings listed"); anything further found is fixed or decided with the owner |
| 22/D12 (M6) | Usability pass with the owner and a newcomer (feeds `26/U16e`) · 3 days | desktop | 22/D9, 22/D10, 22/D11, 22/D13, 22/D14, 35/S20, 29/MC15c, 33/M14, 33/M24 | The task list is completed without documentation. Start installed, pair, move a ticket, recover a failed command, answer and review without a terminal client. Compare results to independent node reads. |
| D13 (M6) | Artifacts: the card, the question panel in the app, *Open* showing the page in the separate browser; the desktop as the Windows "any PC" client ([32](32-artifacts.md); M6, 2 days) | desktop, client | D5, D6, `32/A3a`, `32/A3b`, `32/A3c`, `20/N17` | the scripted tests of `32/A3a` pass against the desktop's view models; *Open* starts the system browser through `seam-sys::open_url` (a fake opener in the default test); on the Windows runner, opt-in: the real opener and the real preview together serve the page to the browser, and a clean Windows PC paired with the artifacts grant lists an artifact and answers one question; a dependency check fails if `seam-desktop` links a web-view crate |
| 22/D14 (M6) | Test nonempty extension, task, evidence and link health views against a live node · 3 days | desktop, client | 16/C12, 22/D6, 22/D-b2, 33/M14, 22/D9, 22/D10, 31/A11 | Drive a seeded node from the installed Windows client. Render the `16/C12` views for vault-journal, usage-report and cloud-jobs. Compare each with the terminal on the same node action and verify each disabled state. Move a ticket. Compare its ID, state and failed integration result (`33/M14`) with independent node reads. Change an input to an earlier passing check and verify its `31/A11` receipt is marked stale. Compare the `22/D9` route with node diagnostics, partition the link and verify that health becomes unknown with the last observation’s age. Restart with stale state and one revoked grant. Read-only fallback shows age and refuses stale mutations until resync. Reconnect and verify the current route and ticket return while revoked data stays hidden. |
| D-b1 (M6) | Desktop board and ticket panels | desktop, client | `31/A7`, `31/A8`, D6, D8 | The desktop's board and ticket panels match the terminal's for the same node in a scripted run |
| D-b2 (M6) | Desktop thread panel; drag and drop of cards between columns | desktop, client | D-b1 | The thread panel matches the terminal's; a card dropped on another column changes the ticket's state through the same method |

## Tests

View models are tested in `seam-client` without a GUI (items in, blocks out: snapshot tests shared with the terminal client). The terminal view is tested twice: grids compared cell by cell, and off-screen renders compared with reference images within a tolerance. Input methods and the screen reader are tested with scripted real input on the Windows machine, because no model of them is good enough. A scripted node drives the app in CI on the Windows machine. Targets: cold start under 400 ms, idle under 80 MB, no redraw when nothing changes, input-to-glyph under one frame locally.

## Documentation

`docs/src/guides/desktop.md` (install, pair, daily use), `docs/src/reference/desktop-keys.md`, `docs/src/decisions/desktop-toolkit.md` (the spike's result), `docs/internals/client-view-models.md`.

## Risks and open questions

| Question | Settled by |
|---|---|
| Does any Rust toolkit pass the input-method and long-document tests on Windows today? | D0. If none does, the fallback is the toolkit with the best text plus native Windows text input for the composer only |
| How is the Windows build produced: on the Windows machine (cealex) as a CI runner, or cross-compiled from Linux? | M0 tries both; release builds should come from a real Windows machine so signing and the installer are tested there |
| Code signing certificate for the installer | the owner ([05](../05-decisions.md)) |
| How much of the terminal client's key scheme carries over | decided in D4 with the owner using both |
