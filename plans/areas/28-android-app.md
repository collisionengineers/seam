# 28 · The Android app

The owner's choice for the first real project built on Seam (O13, BRIEF item 20): an Android controller for Seam, built by Seam's own teams during the two weeks in which Seam and tmux-controller 0.2.0 run side by side. It is two things at once: the proof that the cutover works on real work, and a client the owner wants. When its first version is finished, the owner pairs a phone with a node by scanning a code, sees everything that is running, is told when something needs them, approves or denies with the whole command in front of them, and types to any agent.

## Scope

| First version (the cutover project) | After the mesh and the desktop app | Not planned |
|---|---|---|
| Pair with a node by QR code; reconnect by itself | A full member of the mesh: relay, hole punching, no other VPN app needed | A node running on the phone |
| The overview as the home screen: machines, sessions, agents, "needs you" first | Terminal panes with a key bar; the pane wall | Editing code on the phone |
| The approval inbox: whole command or diff, Allow / Deny / a reply | Push notifications when the app is closed (`R11`, `R11b`: M5, owner N18) | A Play Store release |
| Agent panes: read the conversation, send a message, steer, interrupt, `/` and `@` | Attachments from the phone: a photo, a file, a share from another app | |
| The team tree and task board, read only; then the board, tickets, threads with posting, and the question sheet (`R5a`, `R5b`) | Widgets, a quick-reply from the notification | |
| A notification while the app holds a connection | iOS (a plan of its own if wanted) | |
| An artifact's card, and its questions in the one question sheet (`R12`, [32](32-artifacts.md)); the page itself opens on a PC, not in the app | | |

## Design

**Structure.** A crate `seam-mobile` on top of `seam-client`, exactly as the desktop app is: the connection, the mirrors of node state, the view models and the action registry are shared ([13](13-terminal-client.md), [22](22-desktop-app.md), [26](26-interaction-design.md)); the app adds drawing, touch input and the Android lifecycle. Nothing important is stored on the phone except its device key and what it last saw.

**Layout for a small screen.** The desktop's three columns become three screens: the overview (26's sidebar and "needs you" list), one pane (an agent's conversation with the composer at the bottom, or a view), and a sheet that slides up for the pane's menu or an approval. The composer keeps `/` and `@` with the same menus; the hints line becomes a row of buttons above the keyboard (mode, interrupt, attach, queue). Every action is the same registry entry as in the terminal, so "what can I do here" has one answer on all three clients.

**Connecting.** The phone has its own device key. In M4 the app scans the QR code from the node's M2 `seam pair` command. Both sides show the same three words and the owner grants watch, type, approve or everything. The M5 connect view can display the same invitation. In the first version the link is the TLS transport with device keys (`10/P5a`) over a network that already works, which for the owner is the tailnet. `20/N5a` supplies the one-node pairing exchange and grants for this first version. Once [20](20-mesh-network.md) exists the phone joins the mesh itself and reaches nodes through our relay, without another VPN app.

**Being told.** While the app holds a connection (in front, or as an Android foreground service for a session the owner chose to watch) it raises a notification for each new "needs you" entry, with Allow and Deny for approvals whose whole text fits. Being told when the app is closed needs a push service, which means a server of ours talking to Google's, or an open alternative. The owner moved it from M8 to M5 on 2026-12-07 (N18): it is decided and built with the coordinator at M5 (`R11`) and is not in the first version.

**Toolkit.** The desktop spike ([22](22-desktop-app.md) `D0`) records for each candidate whether it builds and launches a debug app on Android; the app's own spike (`R0`) then tests the survivors on the owner's phone against what a phone needs: the on-screen keyboard with a text field that behaves, long lists that scroll smoothly, a terminal grid, the back gesture, rotation, being killed and restored. If the toolkit chosen for Windows passes, both apps share their widgets.

**All Rust?** The app's code is Rust. Android starts apps through its own runtime, and notifications, the keyboard, the camera for the QR code and the foreground service are reached through Android's Java interfaces. As far as we know these can be called from Rust through bindings without us writing Java, and an app package can be built without Android's own build system, but we have not proven each one. `R0` lists exactly what, if anything, cannot be Rust; the owner then decides as with O3 (owner question N4).

**Building it.** The Android tools (SDK and NDK) are installed on `rowan`, not here. A debug build is installed on the owner's phone over the tailnet; there is no store release, so the signing key is the owner's own.

### Added with the completion plan (2026-12-14)

The completion plan added one package, at M4.

**`28/R13`** gives the phone the MCP form and URL requests that the terminal client shows through `29/MC9`. Without it the phone could not answer an MCP server's question. A form is drawn with native controls, in the question sheet of `28/R5b`. A URL request opens in the system browser with a warning that names the origin, and when the app returns to the foreground it asks the node again, because a link cannot show that the work was done. An expired request is closed, and a replayed reply is accepted once. A form answer grants nothing and a link grants no use of a secret; secret approval stays a separate card (`35/S18`). A private reply must not show on the lock screen. `28/R8` includes this package in the owner's phone test.

## Why this is the right first project

- It uses every role: a lead, a planner, implementers in worktrees, reviewers of other model families, a tester on the build machine.
- It exercises [27](27-agent-collaboration.md) for real: review requests with branches, files passed between agents, work on two machines.
- It is built through the issue and pull-request procedure of [06](../06-build-process.md) from its first commit.
- It is small enough to finish and real enough to be missed if it fails.
- It makes "needs you" reachable from a pocket, which is what makes long-running teams comfortable to leave alone.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 28/R0 (M4) | Create `seam-mobile` and its README. Probe the Android toolkit and identify what cannot be Rust. An empty app built and installed from `rowan` (M4, first days) · 2 days | mobile | 22/D0 | A signed debug package runs on the owner's phone. The list for N4 is written. Record a Seam-built empty app on rowan and the N4 list. A rollback keeps the project with one allocator. No unapproved foreign-language code. |
| 28/R1 (M4) | Connection and pairing in M4 using the M2 one-node exchange in `20/N5a`, a device key in the Android keystore, QR scan, three words and reconnect · 3 days | mobile, client, seam | 28/R0, 10/P5a, 20/N5a | Scan the QR displayed by `seam pair` on a reachable node, compare the three words and confirm the chosen grant. Kill the app and reopen it. It reconnects without asking and retains only the approved grant. A revoked phone is refused. |
| R2 (M4) | The overview screen with "needs you" first (M4) | mobile, client | R1, 23/V1 | matches the terminal's overview item for item on the same node |
| R3 (M4) | The approval sheet: whole command or diff, Allow / Deny / reply, first valid answer wins (M4) | mobile, client | R2 | answered from the phone, every other client sees it resolve; a stale answer is refused |
| R4 (M4) | Agent pane: items drawn, composer with `/` and `@`, steer, queue, interrupt, drafts (M4) | mobile, client | R2, 26/U6 | the composer table of 26 passes as a scripted test on the touch front-end |
| R5 (M4) | Team tree and task board, read only (M4) | mobile, client | R2 | same content as the terminal's views |
| R5a (M4) | Board, ticket and thread with posting | mobile, client | `31/A3`, `31/A4`, `31/A8`, R3, R5 | the phone's board, ticket and thread views match the terminal's for the same node, and a post from the phone appears on the board |
| R5b (M4) | The one question sheet for every `ask` (a ticket's, an artifact's, a taskless one): options, the recommendation first and its reason | mobile, client | `31/A4`, `14/A12`, R3, R5 | a question with options and a recommendation is answered from the phone; the agent receives one answer; the same question answered on another client first shows `already answered` |
| R6 (M4) | Notifications while connected; the foreground service for a watched session (M4) | mobile | R3 | a new approval raises a notification within two seconds; Allow from it works |
| R7 (M4) | Lifecycle: killed and restored, rotation, bad network, the back gesture (M4) | mobile | R4 | the app comes back to the same pane and draft after being killed |
| 28/R8 (M4) | Usability pass with the owner on their phone (M4, end of the two weeks) · 3 days | mobile | 28/R2, 28/R3, 28/R4, 28/R5, 28/R5a, 28/R5b, 28/R6, 28/R7, 28/R12, 35/S18, 28/R13, 33/M14, 31/S2, 25/X7h, 33/M20 | The owner runs a team for a day from the phone alone over a network that already works. On the owner's device, exercise a lost app, ordinary question, use approval and interrupted work. Replay the recorded gaps before owner sign-off. Trial time is separate. |
| R8a (M6) | Phone and desktop together: repeat the cross-device day on the released desktop surface | mobile, desktop | `R8`, `22/D12`, `22/D-b2` | The owner runs a team for a day using only the phone and desktop, switches between them, and checks that approvals and board state agree. |
| R9 (M5) | Mesh membership on the phone (M5) | mobile, net | R1, 20/N9 | reaches a node on another network through our relay with no other VPN app |
| R10 (M6) | Terminal panes with a key bar; the pane wall (M6, shared with the desktop) | mobile, client | R4, 22/D2a | a full-screen program is usable with the key bar |
| R11 (M5) | Push when the app is closed (moved from M8): decide the route (a server of ours to Google's, or an open alternative) and build the coordinator's side | mobile, coord | R6, R9, `20/N6`, `20/N7` | the route is decided and written in `docs/src/decisions/`; an emulator with the push route faked in CI receives a push from the coordinator for a new approval and for a new board question; a revoked phone gets none; the payload carries no command, diff or question text |
| 28/R11b (M5) | The app's side of push, register, show a notification with the app closed, open the question sheet at that question · 2 days | mobile, client | 28/R11, 28/R5b, 23/V12 | With the app closed, a new approval and a new board question each raise a notification on the paired phone. Tapping the second opens `R5b` on it. The text carries no command, diff or question text. Close the app, send a remote question, then revoke the device. Push contains an opaque hint. Reconnect cannot disclose a stale question or answer twice. |
| R11a (M8) | Attachments from the phone: a photo, a file, a share from another app | mobile, client | R4, 27/K8 | a photo shared from another app arrives as an attachment on the agent's next message |
| R12 (M4) | The artifact card on the phone: title, maker, version, summary, the text fallback and `sent/m`, and opening its questions in the one question sheet (`R5b`, from [31](31-work-and-context.md); [32](32-artifacts.md); M4, 1 day) | mobile, client | `R5b`, `32/A1b`, `32/A2a` | on the touch front-end under the scripted driver: the card shows those fields and the text scrolls; the questions open in the `R5b` sheet bound to the version; a version published after the sheet opened makes the save `stale` and the sheet reloads on the new `ask`; 30 taps save 30 answers, counted on a second client at once; one Send delivers one item; the app killed with the link down loses the typed answers and says so on return; there is no page and no *Paste answers*, and no push with the app closed before `R11` and `R11b` (M5) |
| 28/R13 (M4) | Handle MCP forms and URL elicitation with native controls, origin warning and foreground recheck · 2 days | mobile, client | 28/R3, 28/R5b, 29/MC9 | Answer a form, switch apps during URL interaction, expire a request and replay a reply. The eligible answer arrives once. A link cannot certify success, grant secret use or expose a private reply on the lock screen. |

## Tests

View models are tested without a phone, as for the desktop. The touch front-end is driven by scripted input in an emulator in the nightly run on `rowan`; one real-phone check per release is done by hand with a short list.

## Documentation

`docs/src/guides/phone.md`: install, pair, what each permission is for, what the phone may do and how to revoke it.

## Risks and open questions

| Risk | What we do |
|---|---|
| Text input on Android is the hard part of any Rust toolkit | it is the first thing `R0` tests; if no candidate passes, the composer falls back to the system's own text field through bindings, and N4 is asked with that in it |
| Two weeks is short | the first version is the left column of the scope table and nothing else; terminal panes, push and attachments are later packages |
| A phone that can approve is a new way in | the phone's rights are chosen at pairing, shown in the nodes view and revocable from any client; approving can require the phone's own unlock |
| The app competes with M5 to M7 for attention | after R8 the mesh work is R9 and R11/R11b (M5), and R8a and R10 exercise the desktop integration (M6) |
