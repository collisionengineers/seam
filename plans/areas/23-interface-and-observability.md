# 23 · What a person sees: interface and observability

The owner asked what we can show once every layer is ours. This area owns the answer as a whole: which views exist, what each shows, where the data comes from, and what the node must record for them. The drawing is done by the terminal client ([areas/13](13-terminal-client.md)) and the desktop app ([areas/22](22-desktop-app.md)); how a person operates them (menus, mouse, the overview, commands) is [areas/26](26-interaction-design.md); the view models are shared in `seam-client`. When this area is finished, a person can answer "what is everyone doing, what needs me, what did it cost, what went wrong and when" from either client without reading a single scrollback.

## Scope

| In version 1 | Later (M8) | Never |
|---|---|---|
| Status line and pane borders fed by node state | Timeline across a team with replay of panes and threads at a chosen moment | Decoration that costs redraws when nothing changed |
| Views as panes: approval inbox, team tree, task board, mail, jobs and runs, usage, nodes and links, worktrees, node log | Search across all transcripts and scrollback on all nodes | A view that needs data only one client has |
| "Needs you" as one concept: approvals, questions, failures, finished work | Digest: "what happened while I was away", written by a model from the event range | |
| Presence: who is attached, who is looking at what | Recording limits raised, export of a session as a shareable file | |
| Command blocks in terminal panes: jump, fold, copy output, rerun, exit status | Metrics export for outside dashboards | |
| Links between things: a tool call ↔ its pane and block; mail ↔ the turn that caused it; a task ↔ its agent and branch | | |
| Per-pane recording within a size limit; replay of one pane | | |
| Notifications with rules (what interrupts, what waits) | | |

## Design

### One source: the bus and the projections

Every view is a subscription to node state ([areas/10](10-protocol.md), attach) or a query over projections ([areas/11](11-node-and-store.md)). No view scrapes a pane or keeps its own bookkeeping. The same view model in `seam-client` feeds both clients, so the terminal client's task board and the desktop app's are the same data with different drawing.

### Attention: "needs you"

Today the lead learns that something needs a person from a notice in its inbox and the person from a pane border. Here there is one list, built by the node, of things waiting for a person, in order of urgency:

| Kind | From | Cleared when |
|---|---|---|
| approval | [areas/17](17-safety.md) | answered or expired |
| question | an agent's `ask` tool (`14/A12`): one entry per `ask`, however many questions it holds, with `n/m` answered, where answered means sent (an artifact's 78 questions are one entry reading `3/78`, [32](32-artifacts.md)); on a board it shows its ticket | all questions sent, declined, withdrawn or cancelled; when the asker is gone it reads *answers waiting* until acknowledged |
| failure | an agent in `failed`, a job or run that failed, a node or link down, a ticket whose owner was interrupted (`31/A5`) | acknowledged or recovered; for an interrupted ticket, when the owner resumes or the ticket is reassigned |
| finished | a turn that ended with a report addressed to the person; a ticket that entered `review` (`31/A5`) | read; for a ticket, accepted or sent back |
| retained work (added by `18/W2a`, not by V3) | a worktree that is `retained` and can only be resolved by a person or a lead (preserve it, name its evidence, or authorise a discard after the preview), and a review that is `interrupted` (resume on the same SHA, replace the reviewer, or cancel). From [18](18-orchestration.md#release-preservation-and-safe-removal) (`W2a`, `W2b`) | resolved by the action named, or the tree is removed, or the round is settled |
| stuck | time since the last *observed* progress, with its source named. Measured exactly: a model request open too long, a tool call running past its usual time. A guess, shown as one ("possibly waiting, quiet for 4 min"): a terminal program that has printed nothing; a quiet screen cannot prove a program waits for input | resolved or dismissed |

Entries that come from a board carry its board and ticket, so each entry shows what it is about ([31](31-work-and-context.md)). It shows as a count in the status line, a view pane, the desktop's inbox, and notifications. **Presence** decides how loudly: the node knows which clients are attached and which pane each is looking at, so something a person is looking at does not also ring *for that person* (another person's focus never silences it for you, and focus older than a minute without input does not count). Each person acknowledges for themselves, per device. With no client attached, the item is kept and delivered when one attaches; a push to a phone whose app is closed comes at M5 (`28/R11`, owner N18); until then an entry waits for the next attach, and the client says so (a running desktop app in the background is attached and does get it).

Every list, count, preview and notification is filtered for the person asking, at the node that owns the object, when it is read and again when it is delivered: seeing a node does not mean seeing its approvals. Data from a node that cannot be reached is shown as unavailable with its age, never as empty; a node's "down" becomes "unknown" when the node that observed it is itself unreachable.

### The views

| View | Shows | Data |
|---|---|---|
| **Team tree** | lead → sub-leads → workers and guests; per agent: state with duration, model and level, current tool, tokens and cost this turn and in total, unread mail, branch, node. Keys: open pane, message, interrupt, stop | roster, thread state, usage |
| **Approval inbox** | every pending approval on every node the client can see: exact request, diff or command, the agent's reason, who may answer; answer in place | approvals |
| **Task board** | tickets by state (Ideas, Open, Active, Review, Done) with owner, dependencies, checklist, age, badges, links to plan file and result; the ticket view with its thread, attachments, open questions and facts; the board thread; "since I last looked" (all of it is [31](31-work-and-context.md), built by `31/A7` and `31/A8`) | boards, tasks, posts |
| **Mail** | threads of messages between agents and people; which turn each caused | mail, thread links |
| **Jobs and runs** | one-shot jobs and workflow runs: steps, state, time active against time waiting for approval, outputs | jobs, runs |
| **Usage** | tokens and cost by agent, team, model, day; budgets and how full; rate-limit waits. Each figure is marked as reported by the provider, estimated by us, or missing; cost is tokens times the price table of that day and is an estimate of the bill, not the bill | usage projection |
| **Worktrees** (`/worktrees`) | every leased checkout and every external Git registration on this node: project, path, owner or unknown, purpose, branch or pinned commit, possible writers, the cleanup assessment with its blockers or the reason it is unknown, and the history of what was removed and when. A detail pane previews a release, a cleanup or a discard exactly as the command does and offers the action only to someone who may take it; a stale revision removes nothing. At M5 it lists every authorised configured node with the age of its last report, an unreachable node as unknown and never as empty or safe | worktree inventory (`18/W1a`, `W2a`, `W5` in M3; `W4` in M5) |
| **Nodes and links** | each node: load, memory, agents, panes, version; each link: direct or relayed, latency, last change; forwards and named ports | mesh map, node reports |
| **Activity** | the node's recent events as a readable feed with filters (this team, this agent, errors only) | bus |
| **Node log and doctor** | the node's own log; health checks with fixes | node |

In the terminal client these are view panes (they sit in the layout like any pane, can be split, floated, zoomed). In the desktop app they are panels and can also be docked as panes.

### Status line and borders

Drawn by each client from subscriptions; nothing is written into a config file or evaluated as a format string (tmc's HUD today passes model text through tmux formats and a shell: `research/tmc-today.md` §6, "Pane sizing and visuals"). Default status line: session and window, the "needs you" count, team summary (`3 working · 1 waiting · 2 idle`), cost today, node and link state. A pane's border shows what it is (agent name and state, or the running command and its last exit status), who is typing in it, and whether its size is clipped for this client. All of it is themeable and can be turned off.

### Terminal panes people can navigate

With shell integration ([areas/12](12-multiplexer.md)) the node marks command blocks. That gives, in both clients: jump to previous or next command, fold a command's output, copy one command's output, a mark in the scrollbar for failures, and how long each command took. Marks come from the shell and can be missing or forged by a program, so a block is shown with how it was established (marks, or the node's own process for an agent's command), and "run again" is never inferred from screen text: it is offered only where the node itself started the command and knows its folder and input, and it is a new, checked action. When an agent ran the command, the block links back to the tool call in its transcript, and the tool call links to the block.

### Recording and replay

- **Threads** are kept in the journal: every committed item. Not kept: the tail of an answer that was streaming when the node died, and whatever a retention or redaction setting removed; both leave a visible mark.
- **Panes** are recorded as raw output with timing, sizes and marks, compressed, under O11 (50 MB and 14 days per pane by default, configurable). Evict oldest retained ranges first. Keep at most eight replay checkpoints and 5 MB of checkpoint bytes per pane within the same 50 MB. A selected start with no usable state shows a gap. Any separate live take-back state for a non-recording pane is unavailable to history.
- **Replay of one pane** (version 1): scrub through what the recording still holds, in either client; the replay shows where it starts (from a saved screen state, or from nothing), every gap, and every resize. Replay uses a separate emulator and does not issue terminal replies, clipboard writes, notifications or live rule events. Export in the asciicast format for sharing.
- **Timeline** (M8): one time axis for a team with turns, tool calls, messages, approvals and failures as marks; pick a moment and each open pane and transcript shows that moment. Keep bounded retained session checkpoints separately from start-up snapshots. Index each historical moment by node incarnation and journal sequence, with pane epoch and byte offset anchors. Across nodes show causal order where there is a link, and label wall time as approximate otherwise. Partitioned nodes and evicted ranges are visible. Apply current grants and redactions per object.
- **Privacy**: recording can be turned off per pane, per session or entirely; panes running under `ask`/password prompts are not special-cased (we cannot know), so the setting and the limit are the control. Recordings never leave the node unless exported.

### Search (M8, with a small version 1)

Version 1: search within one thread and within one pane's history and recording. M8: an index over all transcripts, mail and pane text on a node, and a fan-out query to the nodes a person can see.

### Digest (M8)

The deterministic part comes earlier: "since I last looked" on a board (`31/A8`, M3a) lists the tickets and posts that changed since this person's last presence, with no model call. What follows is the model-written account for everything else (M8).

"What happened since I detached": the node takes the event range since that client's last presence, and a small model writes a short account with links (which tasks finished, what was approved by whom, what failed, what is waiting). Without a model it is the activity feed filtered to that range.

### Added with the completion plan (2026-12-14)

**`23/V12`** gathers the "needs you" lists of several nodes into one view and sends each answer to the node that owns the entry. It extends the single list in "Attention" and the rule that data from a node that cannot be reached is shown as unavailable with its age. Entries are addressed through `20/N18`, so equal local IDs from two hosts stay distinct. During a partition the entries are labelled stale and irreversible answers are disabled. When the link returns and two clients race to answer, only the accepted decision is delivered. It does not make the aggregating client the owner of any entry.

## Better because the layers are one

Every row above uses at least two of the layers that are separate tools today: the team tree needs agent state and usage; the inbox needs approvals as objects and clients as node members; command blocks linked to tool calls need the multiplexer and the agent; the nodes view needs the mesh; presence-aware notification needs the node to know its clients. None of them is possible by scraping.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| V1 (M1) | View-model framework in `seam-client`: subscription → model → change set; snapshot tests | client | 10/P4, `13/T1` | a scripted event stream yields identical models on Linux and Windows builds, including across a queue overflow and resync, and after a permission is removed mid-stream |
| V2 (M1) | Status line and border models; presence in the node (who is attached, focused object) | client, node | `V1`, `12/M8`, `11/S1` | two clients on one pane each see the other; idle clients cause no redraws |
| V3 (M2) | "Needs you" list in the node with the five kinds, clear rules and urgency, filtered per person; a question entry counts `n/m` answered per `ask`. `18/W2a` adds the sixth kind, `retained work`, with its own test (M3a). `31/A5` amends it: entries carry board and ticket, `finished` on review, `failure` on an interrupted ticket | node, safety | 17/F5, 14/A9, 14/A12 | scripted run: every case appears once and clears on its condition, across a node restart, a client disconnect and two people answering at once (the test of `31/A5` extends this with the entries of a board); a question set of 78 shows `0/78`, then `3/78`; saved answers that are not sent do not count and do not clear it; it clears when all 78 are sent (or declined, withdrawn or cancelled) |
| 23/V4 (M3a) | Show team tree, mail, job and run states and the build slot queue. Leave the task board in `31/A7`’s `/tasks` view · 3 days | client, seam | 23/V1, 18/T1, 18/T6, 18/T8, 31/B1, 18/T23, 18/W3a | Compare the views with `seam status` and `seam jobs` for the same principal and state. Seed distinct owners, failed jobs, one invisible child and an interrupted claim. Reattach with a stale cursor. Expected authorized IDs, states and counts match independently. A stalled build lists the correct holder and eligible waiters. A waiting-input task never appears idle. |
| 23/V5 (M3a) | Usage projection and view, with reported/estimated/missing · 2 days | store, client | 15/L4, 15/L8, 15/L27, 18/T8, 23/V1, 31/A1 | Sums equal the per-turn usage items. A provider that reports nothing shows as estimated. A missing node shows as unavailable. A fallback plus an unpriced call appears once in task and subtree totals with missing cost explicit. A private job is absent from an unrelated board. |
| `V6` (M2) | Command-block navigation and the two-way link to tool calls | client, mux, tools | 12/M7, 12/M11, 14/A5 | from a tool call, one key opens its block; from a block, one key opens the call; a block made from forged marks is labelled as unverified |
| V7 (M3a) | Pane recording budget including checkpoints, read-only per-pane replay, asciicast export | mux, store, client | `12/M13`, `12/M4`, `13/T1` | Replay a truncated vim trace with resize, a mid-escape checkpoint and a gap. Exceed the O11 checkpoint budget and verify visible eviction. No old query gets a reply and no live event, clipboard or notice fires. |
| `V8` (M3a) | Notification rules, per-person acknowledgement, delivery to attached clients, kept for later when none is | node, client | V3 | a thing one person looks at does not notify *that* person and does notify another; stale focus does not silence; with no client attached it is kept and delivered on attach; a viewer whose right was revoked gets nothing more |
| V9 (M5) | Nodes and links view | client, seam | 20/N14 | matches `seam net status`; a partitioned node shows as unknown with its age |
| V10 (M8) | Session and team timeline (M8), sparse retained projection checkpoints, causal merge across nodes | store, node, client | V7, `10/P8`, `11/S5`, `30/H8` | At one barrier show the then-layout, closed panes and then-thread state with current grants. A two-node partition and skew fixture shows causal order and flags missing ranges. Keep up to 16 projection checkpoints per session at 1,000-commit intervals beside the rebuildable index. Measure pick-to-first-page on a 100,000-event timeline against a 200 ms local target and name uncovered ranges. |
| V11 (M8) | Search index and fan-out, filtered by what the asker may see (M8); digest (M8) | store, node | V10 | a phrase typed in a pane yesterday on another node is found by its owner and not by a person without access to that pane |
| 23/V12 (M5b) | Aggregate remote attention and route answers to the owning node · 2 days | client, node | 20/N18, 23/V3, 14/A12 | Equal local IDs from two hosts remain distinct. During partition label stale and disable irreversible answers. On reconnection race two clients and deliver only the accepted decision. |

V1 and V2 are scheduled in M1 because the compositor's chrome and the headless client (`13/T4`, `13/T13a`) need them; this ends the M1/M3 ambiguity about their milestone. V3 is M2 and the other views are M3a, as the table says. The worktrees view is `18/W5` (M3a) over the local inventory, not over V9 or the nodes view of M5; `18/W4` adds the other nodes with their report age.

## Tests

View models are pure functions of event streams, so they are snapshot-tested without any UI. A "no change, no redraw" test counts frames in both clients while the node is idle. Recording replay is checked cell by cell against the live grid.

## Documentation

`docs/src/guides/watching-a-team.md`, `docs/src/reference/views.md`, `docs/src/reference/status-line.md`, `docs/src/guides/recording-and-replay.md`. Built-in skill for leads: how to read the team's state through tools instead of screens.

## Risks and open questions

| Question | Settled by |
|---|---|
| "Stuck" thresholds that are right often enough to be trusted | start with only the exact signals (open request age, tool time against its own history); tune during M3 use |
| Recording size on busy panes | measure in M1 on the bench traces and a day of real use; the limit is per pane and visible |
| How much of this belongs in version 1 | the table's first column is the proposal; the owner can move rows |
