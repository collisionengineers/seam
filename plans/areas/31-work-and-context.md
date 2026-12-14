# 31 · Work and context: boards, tickets, posts, questions

The owner asked for "tickets or something that contains tasks / todos for the agents and the operator to see and interact with", a message board and a way to attach files, notes and images, as shared context for agents (BRIEF 32). This area is that feature of Seam the product, for any operator running agents on any project: a code repository, a folder of mock-ups, an investigation, or no folder at all. Seam's own build is one workflow on top of it ([below](#seams-own-build-one-workflow-on-it)). The ideas of the owner's earlier tracker (Kanmer) come in; its stages, gates and required documents do not.

When the first slice is finished (the end of M3a), a person and their agents see the same board live. They make, take, tick and close tickets, post on a board thread and on ticket threads, attach files and images that agents can read and see, and answer questions that agents ask. One list shows what waits for the person, and nothing is lost to a restart. Everything is in the node's journal.

The design behind this file is [research/work-tracking-design.md](../research/work-tracking-design.md) (revision 3, after two review rounds). It is kept whole: its section 13 says, finding by finding, what each review changed, and its sections 7 and 8 say what was left out and why. The owner's decisions of 2026-12-07 are N15 to N24 in [05](../05-decisions.md#answered-on-2026-12-07). The design calls the first slice "the first version"; here it is the first slice, because "version 1" in these plans is M0 to M7.

## What the operator gets

The first slice runs on one machine, in the terminal client, with Seam's own agents. Each sentence names the package that delivers it. Package ids without an area are in this file; `14/A12`, `27/K1a` and `15/L25` are in their own areas and listed again below.

| # | What the operator gets | Built by |
|---|---|---|
| 1a | For any project Seam keeps a board, and you and your agents see the same board | A1 (records); A2 (the agent's tools) and A6 (its work card); A7 (the pane) |
| 1b | … live | A7; the read in under a second with no lead is measured by A10 |
| 2a | A ticket takes one line to make | A1; `/task add` in A8; the tool in A2 |
| 2b | It can have a description, a "done when", a checklist of todos that you and the agents tick, labels, and links to other tickets | A1 (fields, checklist lines, labels, links); A2 (tools and commands); A7 (keys) |
| 2c | Rough ideas sit apart until you decide they are real work | A1 (state `idea`); A8 (`/task idea`) |
| 3a | An agent takes a ticket with one action, and so can you | A1 (claim); A2 (`task_claim`); A7 (key) |
| 3b | From then on the board shows who has it, what has been ticked and posted | A1, A3, A7 |
| 3c | … and whether its owner is quiet, blocked or interrupted | A5 |
| 4a | The project has one running conversation, and every ticket has its own | A3 (records); A7 (the ticket thread); A8 (the board thread pane) |
| 4b | You and the agents post there | A2 (`post`); A8 (`/post`) |
| 4c | An agent is woken only when someone names it | A3 |
| 5a | Files, notes and images attach to tickets and posts | 27/K1a (the attachment); A3 (on posts and tickets); A4 (on questions); A8 (`/attach`) |
| 5b | An agent reads attached files | 27/K1a (`attachment_read`) |
| 5c | … and sees attached screenshots and mock-ups as images if its model accepts images | 15/L25 (the wire); A9 (the read path) |
| 6a | An agent asks you something with options and, if it has one, its recommendation | 14/A12 (the tool); 17/F5 (the question set and its answers) |
| 6b | The answer goes back to the agent that asked, also if it stopped in the meantime | 14/A12 (delivery as steering or a new turn, to a waiting or idle thread; a parked subagent is revived by `27/K13`, which comes after the first slice); A4 (on a ticket: posting, cancelling, reassignment) |
| 7 | What is waiting on you is one list: questions, finished work to look at, agents that stopped. Each entry shows its ticket | A5 (the list; amends 23/V3); A7 (the "waiting on me" filter and the status-line count) |
| 8 | The morning look shows what changed since you last looked | A8 |
| 9 | Nothing is lost to a restart, a closed terminal or a stopped lead: the board is in the node's journal | A1, A4, A5; checked by A10 |

What comes later, in version 1 (the milestone is in the package table):

| What comes later | Built by | When |
|---|---|---|
| Guest agents (Claude Code, Codex and others) use the board | B6 | M4 |
| The board on the phone: board, tickets, threads, the question sheet (one sheet for every `ask`) | 28/R5a, 28/R5b | M4 |
| Push to the phone with the app closed | 28/R11, 28/R11b | M5 (owner, N18) |
| The board shared across your machines; a home that sleeps; moving and promoting a home | B8a, B8b, B9a, B9b, B9c | M5 |
| The board on the desktop | 22/D-b1, 22/D-b2 | M6 |
| A board exported as Markdown, on demand only | B7 | M4 |
| Seam's own build runs on a board: import, read-only GitHub link, the review procedure of 06 | 02/S2, S1a, S1b, S2 | M4 |
| HTML pages made by agents, as artifacts with their own design | area 32 | per that area |

**What you do not get, on purpose:** stages to walk, documents to write before a card may move, priorities, due dates, sprints or estimates.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Boards for any project, with or without a folder or Git; members with roles | Rooms with topics: one board thread and ticket threads until a need is measured (`27/K12`) | Stages walked one at a time, gates on moving a card |
| Tickets: six states, `done_when`, checklist, labels, links and derived backlinks, order | The model-written digest of "what happened while I was away" (`23/V11`, M8); the first slice has the deterministic "since I last looked" | Required document types, required `done_when`, `recommend` or plan impact (a workflow may require them) |
| Posts on a board thread and on ticket threads; mentions that wake; pins; decisions | Search over several boards or nodes | Priority, due dates, estimates, sprints |
| Questions through one `ask`, saved per person and then sent | | A ticket's state changed by an observation (facts show; they never move state) |
| Attachments and images on tickets, posts and questions; agents see images | | A board kept on a Git branch, or Markdown as the source of truth |
| Derived badges and `next`; the work card; the terminal views | | Automatic failover of a board's home |
| Guests, the phone, replicas and a sleeping home, the desktop (M4 to M6) | | A new GitHub issue for Seam's own work after the M4 cutover (N15) |
| The read-only GitHub link, the import and the review workflow for Seam's own build (M4) | | |

## Design

### Boards

`Board { id, name, home node, members: [principal → role], folders: [(node, path)]?, settings }`

- **Why a new object.** Nothing planned held work that spans teams and outlives them. 18's task is team-scoped and archived with its team. The gap tmux-controller has today is exactly this ([design §1.1](../research/work-tracking-design.md)).
- **No Git needed.** A board has no folder, plain folders or repositories. Git identity is used only by worktree features (`18/W1a`, `18/W1b`), never as the board's identity.
- **Roles:** `person`, `lead`, `member`, `viewer`. Grants are checked on every read, including attachment bytes and post history. A native agent started in one of the board's folders, or with `--board`, is a `member` automatically, and so are the agents of a team created on the board (B1). A person can grant or revoke any role. Archiving a team revokes its agents' grants.
- **Home.** The one node that commits the board's records. It is configurable. The default is the owner's own machine (N19).
- **Settings** (defaults in brackets): `agents_close` [off], whether members may set `done` (a board that `B1` creates for a team sets it on; a board a person already uses keeps its own value); `members_tick` [off], whether members may tick checklist lines they do not own; the quiet threshold [20 min]; the question audience [the board's people]; the store budget for attachments [the node's default], which is charged to the board.

### Tickets

18's `Task`, moved onto a board and extended. The id is `t1, t2 …` per board and never changes. Across boards it is written `board/t42`.

| Field | Required | Notes |
|---|---|---|
| `id`, `board`, `creator`, `created` | set by the node | |
| `title` | **yes** | The only required field. |
| `brief`, `done_when` | optional | `done_when` is shown first when set, and never enforced. |
| `labels` | optional | Each label has an optional description that appears in the ticket's context view; a label can be archived. Groups and epics are labels. |
| `order` | optional | The queue. People drag cards; "up next" is the top of Open. |
| `needs` | optional | Blocking dependencies. The reverse is derived. |
| `links` | optional | Non-blocking: related, split from, follow-up. Writing `#t42` in a brief or post adds a derived backlink. |
| `checklist` | optional | The shared todos: lines `{line id, text, done, by, at}`, edited one line at a time (add, edit, tick, untick, move). Ticks on different lines never conflict; two edits to one line give one `conflict`. |
| `state` | people and agents | Below. |
| `owner`, `claim` | set by the node | `claim = {principal, attempt id, epoch? (team agents), node, workspace?, rev, at}`. Assigning sets `owner` and notifies; the ticket becomes `active` only on claim, as in 18. |
| `attachments` | optional | 27's attachments, including `Artifact {id, version}`. |
| `facts` | set by the node | Observations `{source, value, observed_at, revision}`, shown with their age. They never change `state`. |
| `revision` | set by the node | Per ticket; checklist lines and posts have their own. |

| State | Meaning | Moves out by |
|---|---|---|
| `idea` | captured, not yet work; cannot be claimed | a person or lead: to `open`, or `cancelled` with a reason |
| `open` | real work, unclaimed | a claim (to `active`), or cancel |
| `active` | claimed | the owner: to `review`, release (to `open`), or `done` when `agents_close` is on. A person or lead: anything |
| `review` | for someone to look at: mock-ups to pick, a report, code | a person or lead: **accept** (`done`), or back to `active`; a post saying why is optional, never a condition of the move |
| `done`, `cancelled` | closed | a person or lead may reopen; nothing re-closes it automatically |

There are no gates. Every move is a line in the ticket's thread. **Dependents do not stall:** entering `review` makes a *finished* entry in "needs you" for those who may close the ticket and wakes the board's lead if there is one; `accept` is one key, or a batch (select several cards in the Review column, one key; A7); with `agents_close` on, a member's `done` releases its dependents at once, which is tmc's behaviour that legacy `task done` keeps.

| Change | person | lead | member | viewer |
|---|---|---|---|---|
| create (`idea` or `open`) | ✓ | ✓ | ✓ | – |
| edit title, brief, `done_when`, labels, links | ✓ | ✓ | creator or owner | – |
| assign or reassign | ✓ | ✓ | – | – |
| claim, release | ✓ | ✓ | ✓ (open tasks) | – |
| tick checklist lines | ✓ | ✓ | owner (others: `members_tick`) | – |
| change state | ✓ | ✓ | owner, as in the table above | – |
| post, attach, ask | ✓ | ✓ | ✓ | post only |
| archive (delete only an untouched `idea`) | ✓ | ✓ | – | – |

**The agent's private plan and the shared checklist.** An agent's `todo` (`14/A12`) is its own plan. For a native agent the ticket page shows it read-only as "owner's current plan". Guests keep their own plan tools. The checklist changes only by explicit operations (`task_update {tick: [line ids]}`). If a guest never ticks, the board shows its posts and activity, not a false 0/6.

### Posts: the message board

`Post { id, board, task?, by, at, text, attach[], mentions[], pinned, decision, replaces? }`. Mail has recipients (`18/T4`); a board conversation has readers, which is why this is a new kind of record.

- A post with no `task` is on the **board thread**; with a `task`, on that ticket's thread.
- **Waking.** Only an `@mention` wakes an agent: one input item, delivered as follow-up (`14`), which starts a turn if the agent is idle. Until `27/K13`'s wake budget exists, the board applies a local limit: an agent can wake another agent through mentions at most once a minute; further mentions are delivered with the next wake. People are notified per `23/V8` when it exists; before that the post shows as unread.
- **Unread.** Each principal has a read cursor per thread.
- **Pinned posts** are shared context. A pin on the board thread is in the context of every ticket of the board; a pin on a ticket's thread is in that ticket's context. (A `Post` has no label, so a label carries no pin.) Unpinning or replacing one retires it.
- **`decision`** is an optional flag. Decision posts are listed on the ticket page and found by search.
- **No edits.** A correction `replaces` the old post; the author may mark one retracted. A note is a post, pinned or with an attachment. `.seam/shared/` stays for files (`27`), and `18/T14b`'s Markdown journal can be fed from posts.

### Questions: one `ask`, three owners

`ask` is defined once, in area 14 (`14/A12`), as an approval of kind `question` ([17](17-safety.md#approvals)) that holds a question set with per-question answers. It adds no approval state. Three packages own it and none builds what another owns: `17/F5` owns the kind (the question-set record, saving and sending through the committer, "the first sent answer wins", `already answered`, the cancel reason); `14/A12` owns the tool and its schema, the delivery of a sent answer into the asker's thread, `todo` and the card model; this area adds `task`, `audience` and `attach` (A4). Area 32 adds its display fields and `artifact`. The definition is in [section 12 of the design](../research/work-tracking-design.md) and in [14](14-agent-core.md#ask-and-todo). The one method a client calls to save and to send is `approval/respond` (`answers`, `send`); area 32 uses it and has none of its own.

- **Who answers.** An `ask` is answered by a person. A native agent that is the lead answers one only if the asker's profile says so (`lead_answers_questions`, off by default); a reviewer never does.
- **Audience.** Without a task, 17's routing applies. On a board the default is the board's people, so a paused lead never holds a question unseen. A board setting can send members' questions to their lead first, with a timeout after which they go to the people as well (B3). "Lead first" counts only when the lead is a person, or a native agent the asker's profile allows to answer; for any other lead the question goes to the people at once. The node forwards, not an agent: it shows the same approval (the same id) to the lead and, after the timeout, also to the people. The id names the one approval, so an answer from either place is an answer to the same question, and the first sent answer wins.
- **Answers are saved, then sent**, as in [14](14-agent-core.md#ask-and-todo). Each answer is saved at the node as the person's own as soon as it is given, counted `n/m` on every client, and revisable until Send; one question is answered in place with one action. Send delivers all of that person's unsent answers. The first *sent* answer wins, per question, between different people (17's rule at Send); later senders get `already answered`. A saved but unsent answer locks nothing. A revision after Send names the old answer and is one more item and one more wake.
- **When a set is answered.** When every question has a sent answer; a second person's Send on another question of the set counts for it and may complete the set. Until then a blocking asker keeps waiting, a partial Send is shown as `n/m`, and the asker gets one item, once, when the set is answered. A non-blocking question delivers each Send at once.
- **Delivery.** Into the asker's thread. If the turn ended waiting, it starts the next turn. If the asker is running (a non-blocking question), it arrives as steering, after the current tool call. If the question has a task, the answer is also posted on the task's thread. Delivery is committed together with the answer (`11/S2d`), so after a restart it happens once. A parked subagent is revived only once `27/K13` exists.
- **Outcomes** use 17's states only: `answered` (any option, including "decline"), `expired`, `cancelled {reason: withdrawn | task closed | asker gone}`. Closing a ticket cancels its open questions, with a post.
- **Reassigning a ticket.** The previous owner's open questions stay its own, labelled "from impl-1, previous owner", and become non-blocking. An answer goes to that asker if it still exists, and otherwise only to the ticket's thread. The new owner is not woken; it sees the answer in its context.
- **Badges** are per set. *Question open* shows for every open question set. *Waiting on you* shows only for blocking sets you may answer, and reads `n/m` when some questions are answered.
- **Questions for the owner are these questions**, in "needs you" on every client, not GitHub issues. Answers that change a plan still reach `plans/05-decisions.md` by pull request (N17).

### Attachments and images

- **Attachments** use 27's type on tickets, posts and questions. The first slice takes the type, store, limits, deny list, `attachment_read` (text), `attachment_save` and the rights check **without mail** as `27/K1a`. Mail attachments stay with `27/K1` and `K2`. A question carries them in `attach` on each of its questions (A4): a person asked to choose between two attached PNGs sees both on the card, and an option may name one.
- **What holds the blob.** The board does. A blob is stored once in the home node's content store, charged to the board's store budget (a setting; area 27's per-team ledger applies to mail), and kept as long as any ticket, post or question of the board refers to it. A board with no team therefore has no budget to find, and closing the author's thread, ticket or team does not remove it. Reading it is checked against the reader's rights every time.
- **Images to agents.** `attachment_read` on an image returns a `Block::Image` to models whose `Model.inputs` include images. Other models get the name, size, a saved path and the reason. The wire work is `15/L25`: per-family encoding, media and size checks, the image's token estimate in the reservation, and on `OpenAiChat` routes (which do not take images in tool results) the image moved into an adjacent user item of data origin. The read path is A9, and the same helper serves `14/A4a`'s `read`. Agents see images in the first slice (N21).
- **On screen.** The terminal shows an attached image as a chip that opens in the system viewer. `/attach <path>` uploads a file; a dropped file arrives as a path.

### Views in the terminal client

| View | Content |
|---|---|
| **`/tasks`** | Columns: Ideas · Open · Active · Review · Done (recent). Each card: id, title, owner (model and node), age in state, checklist n/m, unread, badges. Filters: mine, waiting on me, label, owner, since I last looked. |
| **Ticket view** | Everything above, the thread, attachments, open questions with answer buttons, facts with age, and the owner's current plan. |
| **Board thread** | Posts, pinned on top, unread marked. |
| **Since I last looked** | Deterministic, no model call: tickets created, moved, closed or reopened; answers given; new posts by thread, since this person's last presence (`23/V2`). It can be copied as Markdown. |
| **Needs you** (`23/V3`, amended by A5) | Entries carry board and ticket. |

Actions come from keys in the pane and from `/task` commands registered by `31/A8` on `26/U7`. This path works without the pane menu (`26/U2`) or the cross-node views (`13/T11`).

### Derived state

**Rule 1.** Stored `state` changes only by an explicit action of a person, an agent, or a workflow under its own principal. Observations are **facts** with a source and an age. They make badges and suggestions, never state changes. **Rule 2.** Every badge names its source and since when. Missing evidence shows as *unknown*.

| Badge | Source | Clears when |
|---|---|---|
| waiting on you | an open blocking question you may answer | it is no longer open |
| question open | any open question | the same |
| needs tN | a ticket in `needs` that is not `done` | that ticket is done. A cancelled dependency keeps its dependents blocked and shows "needs tN (cancelled)" until a person removes the need; it is also a `failure` entry in "needs you" for those who may edit the ticket (A5). This is the rule for legacy `task_*` too (area 18 follows it) |
| interrupted | the claim's attempt ended without release (agent failed, killed, epoch ended) | the owner resumes (`task_claim {resume}`), or a person or lead reassigns. An agent coming back does not clear it by itself |
| quiet | a native owner that has done nothing for the threshold, **not** while it is `waiting_approval` or `waiting_input`. For guests: "no output since …" | activity; never shown as "stuck" |
| in review | state `review` | accept, or back to `active` |

**`next`** is one derived line per ticket, with its source: "waiting on you: q12", "needs t7", "interrupted: impl-3 epoch 4 ended 02:10", "in review since 09:00, accept?". A workflow may add lines. **At start-up** the node folds its claims: each claim whose attempt ended is marked `interrupted` once.

| Failure sequence | What the operator sees |
|---|---|
| An agent dies mid-task and is respawned | `interrupted`, with the attempt, the time, and the workspace's dirty-file fact if there is a lease. The respawned agent's activity does not clear it |
| Handover while the old owner has a queued tick | Writes are accepted only under the current claim's attempt. A late tick is refused; a late post shows "from a previous owner" |
| Reassignment while the old owner's blocking question is open | The question is relabelled and becomes non-blocking. The new owner is not woken |
| A reviewer agent uses its own `todo` | The private plan; the checklist is untouched |
| A guest never ticks | The real ticks, its posts and its activity. No false progress |
| Reopen after something external closed | Reopen stands; facts never re-close the ticket |
| A chain t1 → t2 → t3 with nobody at the screen | With `agents_close` on, each `done` releases the next. Off, `review` wakes the lead, or waits for one accept by a person |
| Work outside Seam (hand edit, other clone, unlinked PR) | Nothing is inferred. A workflow may show an unlinked fact |
| Node restart mid-claim, or between answer and delivery | Claim and wake, and answer and delivery, commit together (`11/S2d`). Delivery happens once. A workspace being created shows its `18/W1b` lease state |
| Partition with a remote write at an old revision (M5) | That node shows the write as `pending`. On reconnect it is accepted, or becomes a visible `conflict` |
| Many short turns | One collapsed activity line per agent, linking to its thread. No automatic report posts |

### Where it lives and how it is shared

- **First slice.** One node is the board's home and the terminal client attaches to it. If a client cannot reach the home, it says so and keeps what the person typed, answers included, **in client memory** (built by `32/A2a`). It commits them once when the link returns, against their expected revisions (a changed question comes back `stale`). Nothing is queued on disk or promised.
- **Storage.** Records in the home's journal (`11/S2`), projections in redb (`11/S5`), attachments in the content store. Every write carries its expected revision.
- **M5, replicas (B8a, B8b).** Member nodes keep a read replica by subscription. Writes go to the home through the outbox (`18`) with their base revision and show as `pending` until accepted.
- **M5, a home that sleeps (B9a).** The default home may sleep (N19). While it does: others read their replica with its age; agents keep working inside the claims they hold, and their ticks, posts and questions queue as pending; new claims, assignments and answers wait, and the client says "delivered when the home is back". On return each queued write is proposed against its base: accepted, or a visible conflict.
- **M5, moving a home (B9b).** `board move --to <node>`, with both nodes online: fence the writes at one sequence, ship the records and blobs, start a new incarnation on the new node, redirect. A move killed at any step leaves at most one writable home, never two (it may leave none for a moment); after recovery there is exactly one.
- **M5, promoting a replica (B9c).** If the old home is lost, a person may promote a replica. That is an explicit fresh-human action; there is no automatic failover. Each board has a *home epoch*. Promotion raises it on the replica, after telling the person what may be missing and that the old home may still be accepting writes, and offering to stop it first. Every write names the epoch it was made under. A node that learns of a higher epoch, on reconnect or from any replica, stops accepting writes for the board; what it accepted after the promotion is kept and shown on both sides as a `conflict` for a person to resolve (take it into the new home, or discard it). Nothing is merged on its own. Between the promotion and that reconnect, two nodes can both accept writes: that is why a timeout never promotes, and what the notice says.

### The agent's side

| Tool | Status |
|---|---|
| `todo`, `ask` | Promised by 14, built in `14/A12` (M2) on `17/F5`. Registered by `seam-tools`; `ask` needs no task |
| `task_add`, `task_list`, `task_read`, `task_claim`, `task_update` | Existing names (18), with new fields: board, links, per-line checklist, `resume`, `view: context`. Registered by `seam-team` |
| `post` | New, registered by `seam-team` |
| `attachment_read`, `attachment_save` | 27's, built here without mail (`27/K1a`); the image branch in A9 |

Protocol methods: `board/*`, `task/archive`, `post/*`, `board/since`, `board/search`; later `board/move` and `board/export`. All are new, and each ships with its reference page ([06](../06-build-process.md)).

**Guests.** The legacy 36 tools are unchanged, and legacy `task_*` act on the team's board. The new `seam_task_*`, `seam_post` and `seam_ask` are listed in the board role's MCP manifest, so stock CLIs see them with `tools/list`. *The board role* is the seat of any principal that is a `member` or `lead` of the board; a `viewer` does not get the write tools. `29/MC3` is the mechanism (a role picks its tool lists from the manifest) and is tested with a fixture manifest; B6 registers the real board tools into it and tests the real lists. No negotiated extension is needed (B6, M4).

**The common paths, counted.**

| Path | Tracking calls |
|---|---|
| take a ticket | 1: `task_claim {id?}`; with no id, the top of Open |
| tick progress | 1 per update, several lines at once |
| post or attach | 1 |
| ask | 1, however many questions |
| hand over for review, or close | 1 |
| automatic | claim attempt, interruption, activity, workspace facts, unread counts |

A typical small ticket costs 3 to 5 tracking calls, against Kanmer's 35 to 48 (design §1.2). A10 counts this in a test.

**What an agent sees by default.** The **work card** is one system section (`14`), placed after the stable sections and marked as data from the node (origin class). It is 400 tokens by default. An agent started in a board's folder with no ticket gets one line: "Board *Portal* (cemattypc-1): 4 open, 2 pinned; `task_list` to see them." With a ticket, the card holds the ticket line, `done_when`, open blocking questions and the titles of pinned posts, none of which are cut; after them, newest first, unread posts addressed to the agent, then counts. When anything is cut, the card names `task_read {view: "context"}`, which returns the pinned posts, the descriptions of the ticket's labels, unread posts, the attachments and open questions, each with its revision. No provider cache hit is promised.

### Seam's own build: one workflow on it

Everything here is specific to Seam's repository. The core does not depend on it. It runs as the repository-owned workflow file of `31/S2` on area 18's generic runner at M4 ([04](../04-roadmap.md#m4--guests-and-cutover)). Until M4, Seam is built with tmc and GitHub as today ([06](../06-build-process.md#what-changes-with-boards-and-at-the-cutover) says what changes then).

| Element | How |
|---|---|
| Package → ticket | `cargo xtask tasks-import` (`02/S2`). It works through the board protocol, keyed by package id and idempotent, using the [package table format](../README.md#package-tables-and-milestone-lists). |
| GitHub link | Read-only. **What reads GitHub:** the node, through *the GitHub link of S1*: one authenticated, read-only provider connection, defined by S1a (its credentials stay in the node's secret store of [11](11-node-and-store.md), never in a ticket, a post or an agent's context). `18/W6` uses the same connection for squash-merge evidence and defines no second one. `31/S3` brokers Git pushes and draft pull requests separately and gains no write access through this link. The reducer that turns what it reads into facts is S1a, in `seam-team`; the default test run uses an offline fake provider and needs no network. It applies only to explicitly linked tickets: `task_update {link: pr#}`, or a `Seam-Task: board/t42` line in the PR body. Branch names are never used. Facts carry the head SHA and the time observed. A check or review on a SHA other than the workspace's head shows as "on old head A (head is B)". A merge never sets `done`: it raises a suggestion "PR #64 merged on 9f1c2e0: close t42?" on the ticket's `next` line (S1b), accepted (the ordinary `accept`) or dismissed (`task_update {dismiss}`, key `d` in the ticket pane) per (PR, merge SHA). A dismissal stays; a reopen dismisses open suggestions. The workflow's own merge step sets `done`, under the workflow's own principal, which holds the `lead` role on the board |
| Issues | No new GitHub issues after the M4 cutover (N15) |
| Reviews | Reviewers are not board members. The workflow (`31/S2`) gives each the diff, the ticket as the review brief (its title, `done_when` and the plan section it links) and the plan section. Verdicts are `27/K4` objects, held until **both reviewers have submitted** and then published together to the PR (N16), so neither sees the other first. The ticket shows "GLM ✓ GPT – final –" |
| Rulings | A decision post that names the PR changing the plan ([06](../06-build-process.md)); the ticket stays in `review` until that PR's merge suggestion is accepted |
| Owner questions | Core questions (above) |
| 5 to 6 December fixture | The workflow's cold-start test, from real histories |
| Authorisation | Under 06 and area 17, `31/S3` requires separate, fresh human approval for each Git push and each draft pull request, bound to the exact remote, ref and content. A changed head or fork is refused. Workers receive no credential, reusable socket or merge authority. |

### The interface with area 32 (artifacts)

1. `ask` is one definition ([14](14-agent-core.md#ask-and-todo)). `17/F5` owns the kind, `14/A12` the tool and the delivery (M2); this area adds `task`, `audience` and `attach` (A4); area 32 adds its display fields and `artifact`. Packages that need `ask` cite `14/A12`, plus A4 if they use tasks.
2. Answers are saved per person, then sent, through `approval/respond` (`answers`, `send`); area 32 has no method of its own. The first sent answer wins per question. A set is answered when every question has one. A revision after Send is one more item and one more wake.
3. Delivery to a running asker is steering; to a waiting or idle asker, a new turn; to a parked subagent, a revival once `27/K13` exists.
4. An artifact is an attachment `Artifact {id, version}`, with `belongs_to` naming a ticket when there is one. A ticket lists it with its version and open questions.
5. "Seen" is the needs-you acknowledgement. "Opened via share" changes no ticket state.
6. No sleeping-home behaviour before M5: before B8a, a client that cannot reach the home keeps typed answers in client memory, says so, and commits once on return with `expect`.

### Crates

There is no new crate beyond `seam-team`, and `31/A1` creates that one, with its README: `27/K1a`, A1 to A6 and A10 are team-track packages that run ahead of `18/T1` (K1a builds in no team crate; the rest build in `seam-team`); A7 and A8 are surface-track packages in the terminal client. Reducers and the board, task and post tools go in `seam-team`. `todo` and `ask` go in `seam-tools`, which depends only on `seam-agent`, so they need no team.

### Added with the completion plan (2026-12-14)

Three packages were added: a proof link on the work card, a remote claim, and a brokered push.

**`31/A11`** lets a ticket carry optional verification receipts, with their stale status and a reverify action, on the work card built by `31/A6`. The receipts come from the evidence of `33/M5`. A ticket that was closed stays `done` when its proof later fails; the card shows the check that is outstanding and the next action the caller may take. When a rule changes, reverify keeps the superseded result next to the new one. A board with no checks configured shows nothing extra, and the receipt never becomes a gate on a state move: the section on tickets says there are none.

**`31/B10`** extends `31/B4` across nodes. A worker on another host asks the board's home for a claim, and the home reserves it. The worker's node then creates an exclusive worktree lease at the intended base, using the transfer of `18/T15c` and the remote writes of `31/B8b`, and tells the home. Only a confirmed attempt may publish. A stale or mismatched base stays blocked, and an unconfirmed lease is reconciled or cleaned up before a successor may claim. It must not give a member node the right to claim without the home, and it does not change the single home epoch of `31/B9c`.

**`31/S3`** adds the write side of Seam's own build workflow, which `31/S1a` and `18/W6` keep read-only. The node brokers Git push and draft pull request operations as separate approved actions, each needing a fresh human decision for the exact remote, ref and content. A changed head or a fork fails. If the response is lost, the node reconciles before any retry. No worker receives a credential, a reusable socket or merge authority, and the read-only GitHub link stays as it is. The policy comes from `17/F5` and `17/F8`; this package does not add authorisation of its own.

## Better because the layers are one

- **A question is an approval in the journal.** The answer and the wake that delivers it commit together, so after a kill the asker gets it once. Kanmer's questions were text in a file; a separate tracker cannot wake the agent that asked.
- **The board is the node's own state.** "Who holds this, is the holder alive, is it waiting on me" are facts from the claim, the thread state and the approval, not inferred from a screen or from GitHub.
- **One list for the person.** Approvals, questions, finished tickets and interrupted agents arrive in the same "needs you" list on every client.
- **Attachments and images are the node's content store and the model layer.** A mock-up posted by one agent is seen as a picture by another, with the same rights check as every read.
- **Gives the other areas** a durable place for work that outlives a team (18), the question path for artifacts (32), a deterministic "since I last looked" for 23, and the stored side of what the phone and the desktop show (28, 22).

## Work packages

The first slice is **13 packages: one in M2 and twelve at the start of M3a.** It needs no `18/T` package, no M4 or M5 package and no pane menu (`26/U2`). It totals 25 to 33 agent-days by the rows below, about two weeks with three agents. The image part (`15/L25`, A9 and the read path of `27/K1a`) is 4 to 6 of them. It is built on two tracks: `27/K1a`, A1 to A6 and A10 on the team track, ahead of `18/T1`, and A7 and A8 on the surface track. `17/F5` (M2) is a need of `14/A12` and is not counted in the slice. The M1 registry `26/U1` supplies `13/T5` before `16/C7` adds live settings. `14/A12` tests `approval/respond` with a scripted client. `13/T9` implements the cards and `26/U9` tests their interactions for A7. A8 adds board commands on `26/U7`.

### The first slice (14/A12 in M2, the rest M3a)

The two rows marked with another area's id are written in full in that area; they are repeated here so that this table is the whole slice.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 14/A12 (M2) | `todo` (the agent's plan, shown in its pane) and the `ask` tool with its schema (the definition above, with no task) on 17's approval of kind `question`. Delivery of a sent answer into the asker's thread as steering or a new turn. The card model. Saving and sending is `17/F5`'s, through `approval/respond`. The card is drawn by `13/T9` and `26/U9` later · 3 days | tools, agent, proto, client | 14/A4, 14/A9, 17/F5, 23/V1, 14/A4a | A worker asks three questions, blocking, and a scripted client (against `approval/respond`, not the transcript) answers the set. The node restarts between the answer and its delivery. One answer item arrives and the turn continues. A non-blocking answer arrives as steering. A revision after Send arrives as one more item. The `todo` shows in the pane. The race between senders is `17/F5`'s test and is not repeated here. Keep a blocking set unanswered for an hour of fake time with no client. On reconnect resume once with the sent answers. |
| 27/K1a (M3a) | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, origin marks, rights check on every read. **no mail**, it serves tickets, posts and questions of a board · 2 days | proto, store, safety, tools | 11/S2a, 17/F3, 14/A4, 35/S4, 35/S9, 14/A4a | A file changed after attaching is read as attached. A denied path names its rule. A principal without the grant cannot read the bytes. A crash between copy and commit leaves no record. A denied path and a marker in an innocent file both fail before a reference or deduplication result is returned. |
| A1 (M3a) | Creates `seam-team` and its README. Board and ticket records: board, members, the folder rule, settings; fields; six states; links and derived backlinks; labels with description and archive; per-line checklist; claim with attempt, release, resume, assign, accept, archive; a cancelled dependency keeps its dependents blocked until the edge is removed · 3 days | proto, team, store, node | 11/S2d, 11/S5, 10/P4, 17/F3 | Two lines ticked at once both commit; a race on one line gives one `conflict`. A tick under an old attempt is refused. An `idea` cannot be claimed. An agent started in the folder is a member. A ticket that needs a cancelled one stays blocked, shown as `needs tN (cancelled)`, until the edge is removed. Projections equal a fresh fold after restart |
| A2 (M3a) | `seam board` and `seam task` commands; native `task_*` (new fields) and `post`, in `seam-team` · 2 days | team, proto, node, seam | A1, A3, 14/A12 | A scripted agent claims, ticks two lines, keeps a `todo` that leaves the checklist alone, posts, and moves to `review`. The CLI shows the same |
| A3 (M3a) | Posts: board thread and ticket threads; mentions as follow-up, with the local wake limit; read cursors; attachments on posts and tickets; pin, replace, retract · 2–3 days | team, proto, node, store, safety | A1, 27/K1a, 14/A9 | Ten unaddressed posts cause no wakes. One mention gives exactly one input item. Two agents mentioning each other wake at most once a minute each. Unread counts survive a restart. A former member reads no new post or blob |
| A4 (M3a) | `ask` on boards: `task`, `audience` and `attach`; answer posted on the ticket, cancel on close, relabel on reassign, the two badges per set · 2–2.5 days | team, proto, node, client | A3, 14/A12, 17/F5, 27/K1a | Restart between answer and delivery: one delivery. Closing the ticket cancels its question. After reassignment the new owner is not woken. A question with two attached PNGs shows both on the card; a principal whose read of one is revoked is refused its bytes; the bytes stay readable on the ticket's thread after the question is cancelled; on a board with no team the blob is charged to the board's store budget |
| A5 (M3a) | Badges and `next`; start-up reconciliation to `interrupted`; quiet that respects `waiting_*`; "needs you" entries with board and ticket, `finished` on review, `failure` on interrupted and on a ticket blocked by a cancelled one (amends 23/V3); the lead's wake on review · 2–3 days | team, node, safety | A1, A4, 23/V3, 14/A3 | Kill an agent mid-claim and restart: one `interrupted`, one needs-you entry, and it clears only on resume or reassign. A question wait never shows quiet. Cancelling t1 while t2 needs it gives one entry on t2 until the edge is removed. A t1 → t2 chain with `agents_close` on runs with nobody watching |
| 31/A6 (M3a) | Build scoped work cards and folder board lines for agents. Include label descriptions in `task_read {view: context}` · 2 days | team, agent | 31/A1, 31/A2, 31/A3, 31/A4, 14/A6, 34/C2 | Snapshot the actual model requests. Verify that blocking questions and pinned titles are never cut at 400 tokens. A change of a pinned post changes the section once. A pin on the board thread is in every ticket's card. A pin on a ticket's thread only in that ticket's. Overflow the normal card with pinned posts and questions. Preserve required facts by reference with sizes and fetch actions, or stop for a narrower scope. No clipped decision becomes instruction. |
| A7 (M3a) | Terminal `/tasks` pane and ticket pane with its thread, with keys for create, assign, claim, accept (one card, or a selection of several in the Review column), reorder, tick, state, archive and open attachment; the "waiting on me" filter and the status-line count; answer buttons through 26/U9 · 2.5–3 days | client, tui | A1, A4, A5, 23/V1, 13/T4, 13/T13a, 26/U9 | Headless scripted test: the operator creates, reorders, ticks, accepts three tickets at once from the Review column with one key, reopens and archives, and the journal matches each action. Badges agree with "needs you" and with the status-line count |
| A8 (M3a) | Board thread pane; `/task add`, `/task idea`, `/post`, `/attach` (template with brief); the "since I last looked" filter and its Markdown copy · 2 days | client, tui | A3, A7, 26/U7, 23/V2 | Scripted walk-through of "Giving new work" (below). "Since I last looked" lists exactly the changes after a recorded presence and makes no model call |
| 15/L25 (M3a) | Image wire encoding for `Block::Image` per family: L6, L7, L8 (with tool-result lowering into an adjacent user item of data origin), L13 when present; media and size checks; token estimate in the reservation; a refusal before sending when `Model.inputs` lacks images · 2.5–3 days | llm | `15/L4`, `15/L6`, `15/L7`, `15/L8`, `15/L9` | Recorded fixtures carry an image for each family. On `OpenAiChat` an image returned by a tool lands in the adjacent user item. The reservation counts it. A text-only model is refused with the reason |
| A9 (M3a) | `attachment_read` returns an image block to image-capable models, otherwise metadata, a path and the reason; one helper shared with `14/A4a`'s `read` · 1–1.5 days | tools, agent, node, safety | 27/K1a, 15/L25, 14/A6, 14/A4a | On the fake provider, a PNG attached through K1a's own fixture reaches the request as an image, and the same through the normal `read` path of `14/A4a`. A text-only model gets metadata. A10 repeats it through a ticket |
| A10 (M3a) | First-slice scenario suite: the sentences of "What the operator gets" end to end on one node; counted tracking calls; under 1 s board read with no lead; a restart in the middle · 1–2 days | team, xtask | `A1`, `A2`, `A3`, `A4`, `A5`, `A6`, `A7`, `A8`, `A9` | Each sentence of "What the operator gets" has a scripted scenario that passes, in the default test run on the fake provider. A small ticket costs 3 to 5 tracking calls. A board read with no lead running takes under 1 s. A node restart in the middle of the scenarios loses nothing: claims, answers and unread counts are the same afterwards |
| 31/A11 (M3a) | Link optional verification receipts, stale status and reverify actions to the work card · 2 days | team, client, store | 31/A5, 33/M5, 31/A6, 23/V1 | Keep a completed ticket done when proof fails. Show the outstanding check and the caller’s next allowed action. Change a rule, reverify and retain the superseded result. A plain board requires no checks. |

### Later, in the core

Each row has a day figure of one to three days; what would be larger is split here, not at issue time. Ids that exist only after the worktrees pull request (`18/W…`, `02/B1`) or the artifacts pull request (area 32) are named as they stand there.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| B1 (M3a) | Teams on boards, amends `18/T6`: a team created on a board, or without `--board` (it uses the board of the folder it starts in, else a new board named for the team); legacy `task_*` mapped onto the board (A1 owns the claim and state storage, B1 adapts the old calls); `agents_close` on only for a board B1 creates, never changed on one a person already uses; the cancelled-dependency rule of this area; archive revokes grants · 2–3 days | team, proto, node, seam | A1, A2, 18/T1, 18/T6 | A team created on a board has its agents as members. A team created without `--board` in a folder with no board gets a new board named for the team (the person its `person` member, `agents_close` on); in a folder that has one it uses that board and leaves its `agents_close` as it was. The legacy `task_list`, `task_add`, `task_claim` and `task_update` calls of a scripted guest-shaped client act on that board with their old results, for both kinds of team. A worker's `seam task done` closes the ticket and releases its dependents when `agents_close` is on, and moves it to `review` when off. t2 needs t1: cancel t1, and t2 stays blocked with `needs t1 (cancelled)` and one `failure` entry in "needs you" until the edge is removed. Archiving the team revokes its agents' grants and a later read by one is refused |
| B2 (M3a) | Board search: substring over the projection · 1–2 days | team, proto, node | A1, A3 | `board/search` finds a substring in titles, briefs, checklist lines and posts of one board and returns only what the caller may read. A retracted post shows as retracted. A thread the caller cannot read contributes nothing |
| B3 (M3a) | Questions: "lead first" with a timeout, where the node forwards the same approval (same id) to the lead and then also to the people; one question blocking several tickets · 2 days | team, node | A4 | A member's question under "lead first" goes to a person who is the lead, and after the timeout also to the people, and the first sent answer wins across both. With a native lead the asker's profile does not allow to answer, the question goes to the people at once. A question that blocks t1 and t2 shows the badge on both and its answer is posted on both threads once. A forwarded question keeps its id and its answers |
| B4 (M3a) | `task_claim {worktree: auto}`: reserve the `18/W1b` lease (`creating`), then claim. A lost race releases it through `18/W2a`; a crash shows `creating` or `unknown`. Branch-head fact · 2 days | team, node | A2, 18/W1b, 18/W1c, 18/W2a | Two racing claims: one ticket owner, the loser's lease released. A kill between reserve and claim leaves the lease shown as `creating` or `unknown`, never `active`. The ticket shows the branch head as a fact with its age |
| B5 (M3a) | Per-label counts and the label view · 1–1.5 days | team, client, tui | A1, A7 | Counts per label equal a fresh fold after restart. The label view lists a label's open, active and review tickets with its description. An archived label is hidden from pickers and still shown on old tickets |
| 31/B6 (M4) | Expose `seam_task_*`, `seam_post` and `seam_ask` through the board role manifest with scoped work cards and overlap warnings. Use the board role defined above (member or lead). `29/MC3` tests the registration mechanism with a fixture manifest. Register and test the real role and tools here. Keep the legacy 36 unchanged · 2 days | mcp, node, guest | 31/A2, 31/A3, 31/A4, 29/MC3, 19/G3, 31/A6, 27/K6 | A stock MCP client sees the three tool families in `tools/list` for a member of the board and not for a principal that is not one. The 36 legacy schemas are byte-identical to before. A guest's `seam_ask` reaches a person's inbox and the answer returns to the guest as its next input. A guest receives its permitted work card and applicable overlap warning. A revoked seat gets neither. |
| 28/R5a (M4) | Phone: board, ticket and thread with posting · 2 days | mobile, client | `31/A3`, `31/A4`, `31/A8`, `28/R3`, `28/R5` | The phone's board, ticket and thread views match the terminal's for the same node, and a post from the phone appears on the board |
| 28/R5b (M4) | Phone: the one question sheet for every `ask` (a ticket's, an artifact's, a taskless one), with options, the recommendation first and its reason · 1.5–2 days | mobile, client | `31/A4`, `14/A12`, `28/R3`, `28/R5` | A question with options and a recommendation is answered from the phone; the agent receives one answer; the same question answered on another client first shows `already answered` |
| B7 (M4) | `board/export` to Markdown on demand (N20) · 1–1.5 days | team, node, seam | A1, A3 | `seam board export` writes tickets by state with checklists, decisions, pinned posts and thread text with attachment names. Two runs without changes give identical bytes. Nothing is written unless asked. A caller exports only what it may read |
| 02/S2 (M4) | `cargo xtask tasks-import`, validate the [package tables and milestone lists](../README.md#package-tables-and-milestone-lists), then import through the board protocol, keyed by package id and idempotent. Use the same parser as the plan check. There is one ticket per package, including one per ID in a shared row, and the ticket records the milestone and the needs, including which ones are interfaces. This row defines `02/S2` · 3 days | xtask | 31/A2, 02/B9 | A fixture with a mirror, a shared row, a bare ID, an interface and an empty needs list makes exactly the expected tickets and edges. On the real tables, a clean import makes one ticket per package with the plan's milestones and edges, and importing twice changes nothing. A broken plan, including an undefined need, is refused with file, line and ID before any ticket is written. Drop a second table, shared ID or outside-area row in a fixture. Detect the loss before writing. Two imports at one revision produce identical tickets. |
| S1a (M4) | GitHub link facts: read-only, explicit links only, head SHA and time observed, the "on old head" staleness. Defines the GitHub link, the one provider connection that `18/W6` also uses (authenticated, read-only, credentials in the node's secret store); the reducer is in `seam-team`; an offline fake provider serves the default test run · 2 days | team, node | A1, A5 | A linked PR shows its checks and reviews as facts with their SHA and age; one on another SHA shows "on old head A (head is B)". An unlinked branch is never matched by name. The facts come from the fake provider and the run needs no network. A lost connection shows the facts as unknown with their age |
| S1b (M4) | Merge suggestions on `next`, accepted by the ordinary `accept` or dismissed (`task_update {dismiss}`, key `d` in the ticket pane) · 1.5 days | team, node, client, tui | S1a, A7 | A merge raises a suggestion and never sets `done`. A dismissal per (PR, merge SHA) stays; a reopen dismisses open suggestions; accepting closes the ticket by the normal accept |
| 31/S2 (M4) | Run [06](../06-build-process.md) as repository workflow data on the generic runner. Require the workflow’s principal to hold the `lead` role on the board. Use the ticket as a neutral brief, seal and publish both verdicts together and record plan-changing answers as decision posts · 3 days | team, node | 18/T9, 18/T10, 27/K4, 31/S1a, 31/S1b, 02/S2, 33/M14, 33/M18, 18/W6, 02/B11, 18/W2c, 33/M6 | Refuse a workflow principal without the board’s `lead` role. With an eligible principal, the fake provider and the fake GitHub link, a package imported by `02/S2` as a ticket with no GitHub issue goes through the workflow. The first verdict is submitted and the node restarts, nothing is published, the ticket shows "GLM ✓ GPT –", and neither reviewer can read the other's verdict. The second verdict is submitted and both are published to the pull request once, together. A plan-changing owner answer to an `ask` of the workflow produces a decision post naming the PR that changes the plan, and the ticket stays in `review` until that PR's merge suggestion is accepted. Race a force-push, lost publisher reply and unrelated external merge. No stale approval or automatic closure from GitHub. Verify independent eligible families, the two-start Gemini exception, closure of findings, final approval on the reviewed head, a preserved checkout and a non-author lead’s isolated squash. Attempt to advance past a required check or review gate through a caller-supplied skip parameter or alternate transition and verify the workflow refuses it. Replay the historical cutover fixture. Use a pull request with two parts by different families. For each part require two independent reviewers of different families and refuse either slot to that part’s author family. Refuse final review by any model that wrote either part. Advance `main` and block final review until the head contains current `main` by rebase or merge and the full check passes again on that head. Exercise both paths. A check on the prior head never counts. |
| 31/S3 (M4) | Broker explicitly approved Git push and draft PR operations separately from the read-only GitHub link · 3 days | team, node, safety | 31/S1a, 35/S17, 17/F5, 17/F8, 18/W6 | Require a fresh human decision for the exact remote, ref and content. A changed head or fork fails. Lose the response and reconcile before retry. No worker receives a credential, reusable socket or merge authority. |
| B8a (M5) | Replicas: a member node keeps a read replica by subscription, with its age · 2–3 days | team, node, net, store | A1, A3, 18/T15a, 20/N4 | A member node holds a read replica and shows its age; a replica read passes the same rights check; a revoked member's replica receives nothing more |
| B8b (M5) | Remote writes: `pending` and `conflict` · 2–3 days | team, node, net, store | B8a, 27/K10 | A write made on a member node carries its base revision and shows `pending` until the home accepts it. A write on a stale base becomes a visible `conflict` on both sides. Cut the link, write on both sides, rejoin: nothing is lost or doubled |
| B9a (M5) | A home that sleeps · 2 days | team, node, net | B8b | With the home stopped: replicas read with their age, held claims keep working and their ticks, posts and questions queue as pending; new claims, assignments and answers wait and the client says "delivered when the home is back". On return each queued write is accepted or becomes a conflict. A home stopped for an hour causes no promotion |
| B9b (M5) | `seam board move --to <node>`: fence, ship records and blobs, new incarnation, redirect · 2–3 days | team, node, net, store, seam | B9a | `board move` killed at each step leaves at most one writable home, never two, and after recovery exactly one. The records and blobs on the new home equal the old home's; clients are redirected |
| 31/B9c (M5) | Promoting a replica with the home epoch fence · 3 days | team, node, net | 31/B9b, 20/N18 | A fresh human is needed, is told what may be missing and is offered to stop the old home. Sequence, partition the home from a replica while a client can still reach the home, promote the replica, write on both, reconnect, the old home stops accepting writes for the board, what it accepted after the promotion shows as `conflict` on both sides, and nothing is merged on its own. No promotion happens without a person acting. Exercise the specified human promotion while partitioned. Preserve both ordinary edit histories as conflicts. No replacement writer, use or publication under the new epoch until former producers are fenced and claims reconciled. |
| 31/B10 (M5) | Reserve a remote task claim at home and confirm an exclusive worktree lease at the intended base · 3 days | team, net, node | 31/B4, 31/B8b, 18/T15c, 18/W4, 27/K10, 31/B9c | Race two hosts, partition after creating the tree and repeat the claim. Only one confirmed attempt may publish. Stale or mismatched bases remain blocked. Reconcile or clean up the unconfirmed lease before allowing a successor. |
| 28/R11 (M5) | Push when the app is closed (moved from M8): decide the route (a server of ours to Google's, or an open alternative) and build the coordinator's side · 3 days | mobile, coord | `28/R6`, `28/R9`, `20/N6`, `20/N7` | The route is decided and written in `docs/src/decisions/`. An emulator with the push route faked in CI receives a push from the coordinator for a new approval and for a new board question; a revoked phone gets none; the payload carries no command, diff or question text |
| 28/R11b (M5) | The app's side of push, register, show a notification with the app closed, open the question sheet at that question · 2 days | mobile, client | 28/R11, 28/R5b, 23/V12 | With the app closed, a new approval and a new board question each raise a notification on the paired phone. Tapping the second opens `R5b` on it. The text carries no command, diff or question text. Close the app, send a remote question, then revoke the device. Push contains an opaque hint. Reconnect cannot disclose a stale question or answer twice. |
| 22/D-b1 (M6) | Desktop board and ticket panels · 2–3 days | desktop, client | `31/A7`, `31/A8`, `22/D6`, `22/D8` | The desktop's board and ticket panels match the terminal's for the same node in a scripted run |
| 22/D-b2 (M6) | Desktop thread panel and drag and drop between columns · 2 days | desktop, client | `22/D-b1` | The thread panel matches the terminal's; a card dropped on another column changes the ticket's state through the same method |

The workflow file is `31/S2`: it is data in Seam's repository, run by area 18's generic runner (`18/T9`, `18/T10`); S1a, S1b and `02/S2` are what it uses.

## Tests

- **The scenario suite (A10)** runs in the default test run on the fake provider with no network. It walks "What the operator gets" sentence by sentence on one node: the morning look, giving new work, answering a question asked overnight (below). It counts the tracking calls of a small ticket (3 to 5), reads the board in under a second with no lead running, and restarts the node in the middle.
- **Fault injection** at every commit point this area adds: claim with wake, answer with delivery, post with mention, accept with release of dependents. Properties: ticks on different lines never conflict; a late write under an old attempt is refused; projections equal a fresh fold; delivery happens once.
- **Rights**: every read path (ticket, post history, attachment bytes, search, export) is tested with a viewer, a former member and a member of another board.
- **Request snapshots** for the work card (A6) and for images per family (`15/L25`).
- **Replay** (M4): the 5 to 6 December histories become the workflow's cold-start fixture (design §9); the end-to-end test of `31/S2` is its first user.
- **Offline by default:** the GitHub link (S1a, S1b, S2) runs on a fake provider in the default test run; a live run against GitHub is an opt-in test.

The three walk-throughs the design uses, as scripts for A8 and A10:

1. *The morning look.* `seam` attaches; the status line says "needs you 3": a question on t14 (recommended B), t9 in review (three mock-ups to pick), t15 interrupted. `/tasks` with "since I last looked" shows t12 moved to active, t9 to review, six new posts. On t15 the operator reassigns it; on t9 they open the three PNGs and accept.
2. *Giving new work.* `/task add "Investigate login timeout on Safari" @impl-4` creates t16, active when impl-4 claims it. `/task add` with no title opens `$EDITOR` with a template. `/attach ~/Downloads/safari.png t16`: impl-4, on a model that accepts images, sees it through `attachment_read`. `/task idea "Dark mode?"` captures a thought. `/post "Brand palette v3 is final" --pin` pins a post that every ticket's context now has.
3. *A question asked overnight.* At 02:10 impl-2 calls `ask { questions: [{ id: "header", title: "Header variant for mobile?", options: [{ id: "a", label: "A" }, { id: "b", label: "B" }, { id: "c", label: "C" }], recommend: "b", other: false, note: true }], reason: "B keeps the logo visible at 360 px", task: "t14", blocking: false }` and goes on with t14's other lines. The ticket shows "question open", not "waiting on you". In the morning the inbox card shows B first with its reason. The operator picks C, adds the note "logo can shrink" and sends. The answer commits once, reaches impl-2 as steering after its current tool call, and is posted on t14.

## Documentation

Book: `docs/concepts/boards.md` (board, ticket, post, question and the six states), `docs/src/guides/boards-and-tickets.md` (create, take, tick, review, accept; the morning look; roles and grants), `docs/src/guides/questions.md` (what an agent can ask, saving and sending answers), and the generated references: the `board/*`, `task/*` and `post/*` methods, the tools `todo`, `ask`, `post`, `task_*`, the commands `seam board`, `seam task` and the `/task`, `/post` and `/attach` commands. Built-in skill for agents: `work-on-a-board` (take a ticket, tick, post, ask, hand over for review, what the work card means, why not to keep a private checklist). `docs/src/guides/seams-own-build.md` for the workflow of the section above. The generated references also cover `approval/respond` with `answers` and `send` (written with `17/F5`), the board settings (`agents_close`, `members_tick`, the question audience and the store budget) and the profile field `lead_answers_questions`.

## Risks and open questions

| Risk or question | What settles it |
|---|---|
| The first slice is 13 packages and could crowd out the team packages in M3a | M3 is split ([04](../04-roadmap.md)): the capacity gate of N24 first, then the slice, which needs no `18/T` package; its team-track packages run ahead of `18/T1` and A7 and A8 on the surface track. A10 is the exit check |
| Which board does a team created without `--board` use? The design says legacy `task_*` act on the team's board but not how a board-less team gets one | decided in B1: the board of the folder the team starts in, else a new board named for the team; B1's test covers both |
| Package-table changes create an invalid dependency for this area's slices | The plan check validates the tables before `02/S2` imports them. A7 needs `26/U9` and A8 needs A7 and `26/U7`. Both paths are acyclic. |
| A5 amends `23/V3`, which has its own package | V3 is built first (M2); A5's row extends its test. A5 waits for V3 (V3 is M2, A5 is M3a); AGENTS.md has one package, one issue, one pull request |
| The local wake limit is a stand-in for `27/K13` | A3 uses it; when K13 lands the limit becomes its budget and A3's test moves with it |
| Guests see the board only through B6 (M4) | until then, a guest in a team uses the legacy `task_*` on the team's board (B1); nothing is promised to a standalone guest |
| Image cost and per-family wire differences | `15/L25` records fixtures per family; the reservation counts the estimate; a text-only model is refused before sending |
| A board can hold secrets in posts and attachments | the deny list and origin marks of 27 apply; rights are checked on every read; export is on demand and checked the same way |
| Owner decisions | none open for this area. N15 to N24 are answered ([05](../05-decisions.md#answered-on-2026-12-07)) |
