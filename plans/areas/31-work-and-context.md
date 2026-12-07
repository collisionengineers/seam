# 31 · Work and context: boards, tickets, posts, questions

The owner asked for "tickets or something that contains tasks / todos for the agents and the operator to see and interact with", a message board and a way to attach files, notes and images, as shared context for agents (BRIEF 32). This area is that feature of Seam the product, for any operator running agents on any project: a code repository, a folder of mock-ups, an investigation, or no folder at all. Seam's own build is one workflow on top of it ([below](#seams-own-build-one-workflow-on-it)). The ideas of the owner's earlier tracker (Kanmer) come in; its stages, gates and required documents do not.

When the first slice is finished (the end of M3a), a person and their agents see the same board live. They make, take, tick and close tickets, post on a board thread and on ticket threads, attach files and images that agents can read and see, and answer questions that agents ask. One list shows what waits for the person, and nothing is lost to a restart. Everything is in the node's journal.

The design behind this file is [research/work-tracking-design.md](../research/work-tracking-design.md) (revision 3, after two review rounds). It is kept whole: its section 13 says, finding by finding, what each review changed, and its sections 7 and 8 say what was left out and why. The owner's decisions of 2026-12-07 are N15 to N24 in [05](../05-decisions.md#answered-on-2026-12-07). The design calls the first slice "the first version"; here it is the first slice, because "version 1" in these plans is M0 to M7.

## What the operator gets

The first slice runs on one machine, in the terminal client, with Seam's own agents. Each sentence names the package that delivers it. Package ids without an area are in this file; `14/A12`, `27/K1a` and `15/L25` are in their own areas and listed again below.

| # | What the operator gets | Built by |
|---|---|---|
| 1a | For any project Seam keeps a board, and you and your agents see the same board | A1 (records), A7 (the pane) |
| 1b | … live | A7; the read in under a second with no lead is measured by A10 |
| 2a | A ticket takes one line to make | A1; `/task add` in A8; the tool in A2 |
| 2b | It can have a description, a "done when", a checklist of todos that you and the agents tick, labels, and links to other tickets | A1 (fields, checklist lines, labels, links); A2 (tools and commands); A7 (keys) |
| 2c | Rough ideas sit apart until you decide they are real work | A1 (state `idea`); A8 (`/task idea`) |
| 3a | An agent takes a ticket with one action, and so can you | A1 (claim); A2 (`task_claim`); A7 (key) |
| 3b | From then on the board shows who has it, what has been ticked and posted | A1, A3, A7 |
| 3c | … and whether its owner is quiet, blocked or interrupted | A5 |
| 4a | The project has one running conversation, and every ticket has its own | A3 (records); A8 (the board thread pane) |
| 4b | You and the agents post there | A2 (`post`); A8 (`/post`) |
| 4c | An agent is woken only when someone names it | A3 |
| 5a | Files, notes and images attach to tickets and posts | 27/K1a (the attachment); A3 (on posts and tickets); A8 (`/attach`) |
| 5b | An agent reads attached files | 27/K1a (`attachment_read`) |
| 5c | … and sees attached screenshots and mock-ups as images if its model accepts images | 15/L25 (the wire); A9 (the read path) |
| 6a | An agent asks you something with options and, if it has one, its recommendation | 14/A12 |
| 6b | The answer goes back to the agent that asked, also if it stopped in the meantime | 14/A12 (delivery as steering or a new turn); A4 (on a ticket: posting, cancelling, reassignment) |
| 7 | What is waiting on you is one list: questions, finished work to look at, agents that stopped. Each entry shows its ticket | A5 (amends 23/V3) |
| 8 | The morning look shows what changed since you last looked | A8 |
| 9 | Nothing is lost to a restart, a closed terminal or a stopped lead: the board is in the node's journal | A1, A4, A5; checked by A10 |

What comes later, in version 1 (the milestone is in the package table):

| What comes later | Built by | When |
|---|---|---|
| Guest agents (Claude Code, Codex and others) use the board | B6 | M4 |
| The board on the phone: board, tickets, threads, the question sheet | 28/R5a, 28/R5b | M4 |
| Push to the phone with the app closed | 28/R11 | M5 (owner, N18) |
| The board shared across your machines; a home that sleeps | B8, B9 | M5 |
| The board on the desktop | 22/D-b | M6 |
| A board exported as Markdown, on demand only | B7 | M4 |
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
| The read-only GitHub link and the import for Seam's own build (M4) | | |

## Design

### Boards

`Board { id, name, home node, members: [principal → role], folders: [(node, path)]?, settings }`

- **Why a new object.** Nothing planned held work that spans teams and outlives them. 18's task is team-scoped and archived with its team. The gap tmux-controller has today is exactly this ([design §1.1](../research/work-tracking-design.md)).
- **No Git needed.** A board has no folder, plain folders or repositories. Git identity is used only by worktree features (`18/W1a`, `18/W1b`), never as the board's identity.
- **Roles:** `person`, `lead`, `member`, `viewer`. Grants are checked on every read, including attachment bytes and post history. A native agent started in one of the board's folders, or with `--board`, is a `member` automatically, and so are the agents of a team created on the board (B1). A person can grant or revoke any role. Archiving a team revokes its agents' grants.
- **Home.** The one node that commits the board's records. It is configurable. The default is the owner's own machine (N19).
- **Settings** (defaults in brackets): `agents_close` [off], whether members may set `done` (boards that a team uses through the legacy tools set it on); the quiet threshold [20 min]; the question audience [the board's people].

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
| `review` | for someone to look at: mock-ups to pick, a report, code | a person or lead: **accept** (`done`), or back to `active` with a post saying why |
| `done`, `cancelled` | closed | a person or lead may reopen; nothing re-closes it automatically |

There are no gates. Every move is a line in the ticket's thread. **Dependents do not stall:** entering `review` makes a *finished* entry in "needs you" for those who may close the ticket and wakes the board's lead if there is one; `accept` is one key, or a batch from the Review column; with `agents_close` on, a member's `done` releases its dependents at once, which is tmc's behaviour that legacy `task done` keeps.

| Change | person | lead | member | viewer |
|---|---|---|---|---|
| create (`idea` or `open`) | ✓ | ✓ | ✓ | – |
| edit title, brief, `done_when`, labels, links | ✓ | ✓ | creator or owner | – |
| assign or reassign | ✓ | ✓ | – | – |
| claim, release | ✓ | ✓ | ✓ (open tasks) | – |
| tick checklist lines | ✓ | ✓ | owner (others: board setting) | – |
| change state | ✓ | ✓ | owner, as in the table above | – |
| post, attach, ask | ✓ | ✓ | ✓ | post only |
| archive (delete only an untouched `idea`) | ✓ | ✓ | – | – |

**The agent's private plan and the shared checklist.** An agent's `todo` (`14/A12`) is its own plan. For a native agent the ticket page shows it read-only as "owner's current plan". Guests keep their own plan tools. The checklist changes only by explicit operations (`task_update {tick: [line ids]}`). If a guest never ticks, the board shows its posts and activity, not a false 0/6.

### Posts: the message board

`Post { id, board, task?, by, at, text, attach[], mentions[], pinned, decision, replaces? }`. Mail has recipients (`18/T4`); a board conversation has readers, which is why this is a new kind of record.

- A post with no `task` is on the **board thread**; with a `task`, on that ticket's thread.
- **Waking.** Only an `@mention` wakes an agent: one input item, delivered as follow-up (`14`), which starts a turn if the agent is idle. Until `27/K13`'s wake budget exists, the board applies a local limit: an agent can wake another agent through mentions at most once a minute; further mentions are delivered with the next wake. People are notified per `23/V8` when it exists; before that the post shows as unread.
- **Unread.** Each principal has a read cursor per thread.
- **Pinned posts** are shared context. They appear in the context of tickets on that thread or with that label. Unpinning or replacing one retires it.
- **`decision`** is an optional flag. Decision posts are listed on the ticket page and found by search.
- **No edits.** A correction `replaces` the old post; the author may mark one retracted. A note is a post, pinned or with an attachment. `.seam/shared/` stays for files (`27`), and `18/T14b`'s Markdown journal can be fed from posts.

### Questions: one `ask`, defined once

`ask` is defined once, in area 14 (`14/A12`), as an approval of kind `question` ([17](17-safety.md#approvals)) that holds a question set with per-question answers. It adds no approval state. Other areas add optional fields to it. The definition is in [section 12 of the design](../research/work-tracking-design.md) and in [14](14-agent-core.md#ask-and-todo); this file adds `task` and `audience` (A4), and area 32 adds its display fields and `artifact`.

- **Audience.** Without a task, 17's routing applies. On a board the default is the board's people, so a paused lead never holds a question unseen. A board setting can send members' questions to their lead first, with a timeout after which they go to the people as well (B3).
- **Answers are saved, then sent.** Each answer is saved at the node as the person's own as soon as it is given, counted `n/m` on every client, and revisable until Send. Send delivers all of that person's unsent answers as one item and one wake. The first *sent* answer wins, per question, between different people (17's rule at Send); later senders get `already answered`. A saved but unsent answer locks nothing. A revision after Send names the old answer and is one more item and one more wake.
- **Delivery.** Into the asker's thread. If the turn ended waiting, it starts the next turn. If the asker is running (a non-blocking question), it arrives as steering, after the current tool call. If the question has a task, the answer is also posted on the task's thread. Delivery is committed together with the answer (`11/S2d`), so after a restart it happens once.
- **Outcomes** use 17's states only: `answered` (any option, including "decline"), `expired`, `cancelled {reason: withdrawn | task closed | asker gone}`. Closing a ticket cancels its open questions, with a post.
- **Reassigning a ticket.** The previous owner's open questions stay its own, labelled "from impl-1, previous owner", and become non-blocking. An answer goes to that asker if it still exists, and otherwise only to the ticket's thread. The new owner is not woken; it sees the answer in its context.
- **Badges.** *Question open* shows for every open question. *Waiting on you* shows only for blocking questions you may answer.
- **Questions for the owner are these questions**, in "needs you" on every client, not GitHub issues. Answers that change a plan still reach `plans/05-decisions.md` by pull request (N17).

### Attachments and images

- **Attachments** use 27's type on tickets, posts and questions. The first slice takes the type, store, limits, deny list, `attachment_read` (text), `attachment_save` and the rights check **without mail** as `27/K1a`. Mail attachments stay with `27/K1` and `K2`.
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

Actions come from keys in the pane and from `/task` commands (`26/U7`). They do not use the pane menu (`26/U2`), which waits on `13/T8` and `18/T12`, nor view panes (`13/T11`), which wait on `23/V9`.

### Derived state

**Rule 1.** Stored `state` changes only by an explicit action of a person, an agent, or a workflow under its own principal. Observations are **facts** with a source and an age. They make badges and suggestions, never state changes. **Rule 2.** Every badge names its source and since when. Missing evidence shows as *unknown*.

| Badge | Source | Clears when |
|---|---|---|
| waiting on you | an open blocking question you may answer | it is no longer open |
| question open | any open question | the same |
| needs tN | a ticket in `needs` that is not `done` | that ticket is done. A cancelled dependency shows "needs tN (cancelled)" until a person removes the need |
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

- **First slice.** One node is the board's home and the terminal client attaches to it. If a client cannot reach the home, it says so and keeps what the person typed, answers included, **in client memory**. It commits them once when the link returns, against their expected revisions (a changed question comes back `stale`). Nothing is queued on disk or promised.
- **Storage.** Records in the home's journal (`11/S2`), projections in redb (`11/S5`), attachments in the content store. Every write carries its expected revision.
- **M5, replicas (B8).** Member nodes keep a read replica by subscription. Writes go to the home through the outbox (`18`) with their base revision and show as `pending` until accepted.
- **M5, a home that sleeps (B9).** The default home may sleep (N19). While it does: others read their replica with its age; agents keep working inside the claims they hold, and their ticks, posts and questions queue as pending; new claims, assignments and answers wait, and the client says "delivered when the home is back". On return each queued write is proposed against its base: accepted, or a visible conflict.
- **M5, moving a home (B9).** `board move --to <node>`, with both nodes online: fence the writes at one sequence, ship the records and blobs, start a new incarnation on the new node, redirect. If the old home is lost, a person may promote a replica. That is an explicit fresh-human action that names what may be missing. There is no automatic failover.

### The agent's side

| Tool | Status |
|---|---|
| `todo`, `ask` | Promised by 14, built in `14/A12` (M2). Registered by `seam-tools`; `ask` needs no task |
| `task_add`, `task_list`, `task_read`, `task_claim`, `task_update` | Existing names (18), with new fields: board, links, per-line checklist, `resume`, `view: context`. Registered by `seam-team` |
| `post` | New, registered by `seam-team` |
| `attachment_read`, `attachment_save` | 27's, built here without mail (`27/K1a`); the image branch in A9 |

Protocol methods: `board/*`, `task/archive`, `post/*`, `board/since`, `board/search`; later `board/move` and `board/export`. All are new, and each ships with its reference page ([06](../06-build-process.md)).

**Guests.** The legacy 36 tools are unchanged, and legacy `task_*` act on the team's board. The new `seam_task_*`, `seam_post` and `seam_ask` are listed in the board role's MCP manifest (`29/MC3`), so stock CLIs see them with `tools/list`. No negotiated extension is needed (B6, M4).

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

Everything here is specific to Seam's repository. The core does not depend on it. It runs as the repository-owned 06 workflow file on area 18's generic runner at M4 ([04](../04-roadmap.md#m4--guests-and-cutover)). Until M4, Seam is built with tmc and GitHub as today.

| Element | How |
|---|---|
| Package → ticket | `cargo xtask tasks-import` (`02/S2`; Seam's repository, not the `seam` binary). It works through the board protocol, keyed by package id and idempotent. A row whose `Needs` it cannot resolve is refused, not guessed |
| GitHub link | Read-only (S1). It applies only to explicitly linked tickets: `task_update {link: pr#}`, or a `Seam-Task: board/t42` line in the PR body. Branch names are never used. Facts carry the head SHA and the time observed. A check or review on a SHA other than the workspace's head shows as "on old head A (head is B)". A merge never sets `done`: it raises a suggestion "PR #64 merged on 9f1c2e0: close t42?", accepted or dismissed per (PR, merge SHA). A dismissal stays; a reopen dismisses open suggestions. The workflow's own merge step sets `done` |
| Issues | No new GitHub issues after the M4 cutover (N15) |
| Reviews | Reviewers are not board members. The workflow gives each the diff, the issue and the plan section. Verdicts are `27/K4` objects, published to the PR **after both reviewers have submitted** (N16), so neither sees the other first. The ticket shows "GLM ✓ GPT – final –" |
| Rulings | A decision post that names the PR changing the plan ([06](../06-build-process.md)) |
| Owner questions | Core questions (above) |
| 5 to 6 December fixture | The workflow's cold-start test, from real histories |
| Authorisation | Pushing and opening PRs stay under 06 and area 17 |

### The interface with area 32 (artifacts)

1. `ask` is one definition ([14](14-agent-core.md#ask-and-todo)). Area 14 owns the base (`14/A12`, M2); this area adds `task` and `audience` (A4); area 32 adds its display fields and `artifact`. Packages that need `ask` cite `14/A12`, plus A4 if they use tasks.
2. Answers are saved per person, then sent. The first sent answer wins per question. A revision after Send is one more item and one more wake.
3. Delivery to a running asker is steering; to a waiting or idle asker, a new turn; to a parked subagent, a revival once `27/K13` exists.
4. An artifact is an attachment `Artifact {id, version}`, with `belongs_to` naming a ticket when there is one. A ticket lists it with its version and open questions.
5. "Seen" is the needs-you acknowledgement. "Opened via share" changes no ticket state.
6. No sleeping-home behaviour before M5: before B8, a client that cannot reach the home keeps typed answers in client memory, says so, and commits once on return with `expect`.

### Crates

There is no new crate. Reducers and the board, task and post tools go in `seam-team`. `todo` and `ask` go in `seam-tools`, which depends only on `seam-agent`, so they need no team.

## Better because the layers are one

- **A question is an approval in the journal.** The answer and the wake that delivers it commit together, so after a kill the asker gets it once. Kanmer's questions were text in a file; a separate tracker cannot wake the agent that asked.
- **The board is the node's own state.** "Who holds this, is the holder alive, is it waiting on me" are facts from the claim, the thread state and the approval, not inferred from a screen or from GitHub.
- **One list for the person.** Approvals, questions, finished tickets and interrupted agents arrive in the same "needs you" list on every client.
- **Attachments and images are the node's content store and the model layer.** A mock-up posted by one agent is seen as a picture by another, with the same rights check as every read.
- **Gives the other areas** a durable place for work that outlives a team (18), the question path for artifacts (32), a deterministic "since I last looked" for 23, and the stored side of what the phone and the desktop show (28, 22).

## Work packages

The first slice is **13 packages: one in M2 and twelve at the start of M3a.** It needs no team package, no M4 or M5 package and no pane menu (`26/U2`). It totals 24 to 33 agent-days by the rows below, about two weeks with three agents. The image part (`15/L25`, A9 and the read path of `27/K1a`) is 4 to 6 of them. No package needs one of a later milestone, and none adds a fault to the dependency list of the status assessment (J2): `26/U7`, `26/U9` and `13/T13a` are M2 or M1 packages that this needs, not new edges, and the `26/U1`, `16/C7`, `13/T5` cycle under `26/U7` is an existing fault, to be fixed where it is.

### The first slice (14/A12 in M2, the rest M3a)

The three rows marked with another area's id are written in full in that area; they are repeated here so that this table is the whole slice.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 14/A12 (M2) | `todo` (the agent's plan, shown in its pane) and `ask` (the definition in 14, with no task) on 17's approval of kind `question`; answers saved per person, then sent; delivery as steering or a new turn · 2–3 days | tools, agent, proto, client | 14/A4, 14/A9, 17/F5, 26/U9 | A worker asks three questions, blocking; the node restarts; a person saves A, B, then A on question 1 and sends, and a second client's later Send gets `already answered`; one answer item arrives and the turn continues. A non-blocking answer arrives as steering. The `todo` shows in the pane |
| 27/K1a (split of K1 and K2) | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, origin marks, rights check on every read; no mail · 2–3 days | proto, store, safety, team, tools | 11/S2a, 17/F3, 14/A4 | A file changed after attaching is read as attached. A denied path names its rule. A principal without the grant cannot read the bytes. A crash between copy and commit leaves no record |
| A1 | Board and ticket records: board, members, the folder rule, settings; fields; six states; links and derived backlinks; labels with description and archive; per-line checklist; claim with attempt, release, resume, assign, accept, archive · 3 days | proto, team, store, node | 11/S2d, 11/S5, 10/P4, 17/F3 | Two lines ticked at once both commit; a race on one line gives one `conflict`. A tick under an old attempt is refused. An `idea` cannot be claimed. An agent started in the folder is a member. Projections equal a fresh fold after restart |
| A2 | `seam board` and `seam task` commands; native `task_*` (new fields) and `post`, in `seam-team` · 2 days | team, proto, node, seam | A1, A3 | A scripted agent claims, ticks two lines, keeps a `todo` that leaves the checklist alone, posts, and moves to `review`. The CLI shows the same |
| A3 | Posts: board thread and ticket threads; mentions as follow-up, with the local wake limit; read cursors; attachments on posts and tickets; pin, replace, retract · 2–3 days | team, proto, node, store, safety | A1, 27/K1a, 14/A9 | Ten unaddressed posts cause no wakes. One mention gives exactly one input item. Two agents mentioning each other wake at most once a minute each. Unread counts survive a restart. A former member reads no new post or blob |
| A4 | `ask` on boards: `task` and `audience`, answer posted on the ticket, cancel on close, relabel on reassign, the two badges · 1.5–2 days | team, proto, node, client | A3, 14/A12 | Restart between answer and delivery: one delivery. Closing the ticket cancels its question. After reassignment the new owner is not woken. A second answer gets `already answered` |
| A5 | Badges and `next`; start-up reconciliation to `interrupted`; quiet that respects `waiting_*`; "needs you" entries with board and ticket, `finished` on review and `failure` on interrupted (amends 23/V3); the lead's wake on review · 2–3 days | team, node, safety | A1, A4, 23/V3, 14/A3 | Kill an agent mid-claim and restart: one `interrupted`, one needs-you entry, and it clears only on resume or reassign. A question wait never shows quiet. A t1 → t2 chain with `agents_close` on runs with nobody watching |
| A6 | The work card and the board line for agents in a board's folder; `task_read {view: context}` with label descriptions · 1–2 days | team, agent | A1–A4, 14/A6 | Request snapshots: blocking questions and pinned titles are never cut at 400 tokens; a change of a pinned post changes the section once |
| A7 | Terminal `/tasks` pane and ticket pane, with keys for create, assign, claim, accept, reorder, tick, state, archive and open attachment; answer buttons through 26/U9 · 2–3 days | client, tui | A1, A4, A5, 23/V1, 13/T4, 13/T13a, 26/U9 | Headless scripted test: the operator creates, reorders, ticks, accepts, reopens and archives, and the journal matches each action. Badges agree with "needs you" |
| A8 | Board thread pane; `/task add`, `/task idea`, `/post`, `/attach` (template with brief); the "since I last looked" filter and its Markdown copy · 2 days | client, tui | A3, A7, 26/U7, 23/V2 | Scripted walk-through of "Giving new work" (below). "Since I last looked" lists exactly the changes after a recorded presence and makes no model call |
| 15/L25 (amends 15) | Image wire encoding for `Block::Image` per family: L6, L7, L8 (with tool-result lowering into an adjacent user item of data origin), L13 when present; media and size checks; token estimate in the reservation; a refusal before sending when `Model.inputs` lacks images · 2.5–3 days | llm | 15/L4, L6, L7, L8, L9 | Recorded fixtures carry an image for each family. On `OpenAiChat` an image returned by a tool lands in the adjacent user item. The reservation counts it. A text-only model is refused with the reason |
| A9 | `attachment_read` returns an image block to image-capable models, otherwise metadata, a path and the reason; one helper shared with `14/A4a`'s `read` · 1–1.5 days | tools, agent, node, safety | 27/K1a, 15/L25, 14/A6 | On the fake provider, a PNG attached to a ticket reaches the request as an image. A text-only model gets metadata |
| A10 | First-slice scenario suite: the sentences of "What the operator gets" end to end on one node; counted tracking calls; under 1 s board read with no lead; a restart in the middle · 1–2 days | team, xtask | A1–A9 | Each sentence of "What the operator gets" has a scripted scenario that passes, in the default test run on the fake provider. A small ticket costs 3 to 5 tracking calls. A board read with no lead running takes under 1 s. A node restart in the middle of the scenarios loses nothing: claims, answers and unread counts are the same afterwards |

### Later, in the core

Each row is estimated and split at issue time if it is over three days. B8 and B9 are each expected to need a split.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| B1 (M3a) | Teams on boards: a team created on a board, legacy `task_*` mapped, `agents_close` on for such boards, archive revokes grants (amends 18/T6) | team, proto, node | A1, A2, 18/T1, 18/T6 | A team created on a board has its agents as members. The legacy `task_list`, `task_add`, `task_claim` and `task_update` calls of a scripted guest-shaped client act on that board with their old results. A worker's `task done` closes the ticket and releases its dependents when `agents_close` is on, and moves it to `review` when off. Archiving the team revokes its agents' grants and a later read by one is refused |
| B2 (M3a) | Board search: substring over the projection | team, proto, node | A1, A3 | `board/search` finds a substring in titles, briefs, checklist lines and posts of one board and returns only what the caller may read. A retracted post shows as retracted. A thread the caller cannot read contributes nothing |
| B3 (M3a) | Questions: forwarding with the same id; one question blocking several tickets; lead first with a timeout | team, node | A4 | A member's question under "lead first" goes to the lead, and after the timeout also to the people, and the first sent answer wins across both. A question that blocks t1 and t2 shows the badge on both and its answer is posted on both threads once. A forwarded question keeps its id and its answers |
| B4 (M3a) | `task_claim {worktree: auto}`: reserve the `18/W1b` lease (`creating`), then claim. A lost race releases it through `18/W2a`; a crash shows `creating` or `unknown`. Branch-head fact | team, node | A2, 18/W1b, 18/W2a | Two racing claims: one ticket owner, the loser's lease released. A kill between reserve and claim leaves the lease shown as `creating` or `unknown`, never `active`. The ticket shows the branch head as a fact with its age |
| B5 (M3a) | Per-label counts and the label view | team, client, tui | A1, A7 | Counts per label equal a fresh fold after restart. The label view lists a label's open, active and review tickets with its description. An archived label is hidden from pickers and still shown on old tickets |
| B6 (M4) | Guests: `seam_task_*`, `seam_post` and `seam_ask` in the board role's MCP manifest; the legacy 36 unchanged | mcp, node, guest | A2–A4, 29/MC3, 19/G3 | A stock MCP client sees the three tool families in `tools/list` for the board role and not for another role. The 36 legacy schemas are byte-identical to before. A guest's `seam_ask` reaches a person's inbox and the answer returns to the guest as its next input |
| 28/R5a, 28/R5b (M4; amend 28) | Phone: board, ticket and thread with posting (R5a); the question sheet with options (R5b) | mobile, client | A3, A4, 28/R3, 28/R5 | R5a: the phone's board, ticket and thread views match the terminal's for the same node, and a post from the phone appears on the board. R5b: a question with options and a recommendation is answered from the phone; the agent receives one answer |
| B7 (M4) | `board/export` to Markdown on demand (N20) | team, node, seam | A1, A3 | `seam board export` writes tickets by state with checklists, decisions, pinned posts and thread text with attachment names. Two runs without changes give identical bytes. Nothing is written unless asked. A caller exports only what it may read |
| S1 (M4) | GitHub link facts: read-only, explicit links, SHA staleness, merge suggestions that can be dismissed. Runs in Seam's own workflow, not in the core | team, node | A1, A5, 18/T9, 18/T10 | A linked PR shows its checks and reviews as facts with their SHA and age; one on another SHA shows "on old head A (head is B)". A merge raises a suggestion and never sets `done`. A dismissal per (PR, merge SHA) stays; a reopen dismisses open suggestions. An unlinked branch is never matched by name |
| 02/S2 (M4) | `cargo xtask tasks-import`: plan packages into tickets, through the board protocol | xtask | A2 | Importing the plans' package tables makes one ticket per package, keyed by package id. A second run changes nothing. A row whose `Needs` cannot be resolved is refused with the row named. The `needs` edges equal the plan's |
| B8 (M5) | Replicas, remote writes, `pending` and `conflict` | team, node, net, store | A1, A3, 18/T15a, 20/N4, 27/K10 | A member node holds a read replica and shows its age. A write made there carries its base revision and shows `pending` until the home accepts it. A write on a stale base becomes a visible `conflict` on both sides. Cut the link, write on both sides, rejoin: nothing is lost or doubled |
| B9 (M5) | Sleeping home; `board move`; promoting a replica | team, node, net | B8 | With the home stopped: replicas read with their age, held claims keep working and queue as pending, new claims, assignments and answers wait and say so. On return each queued write is accepted or a conflict. `board move` killed at each step leaves exactly one writable home. Promoting a replica needs a fresh human and names what may be missing. A home stopped for an hour causes no promotion |
| 28/R11 (M5, owner N18) | Push when the app is closed (moved from M8; the attachments from the phone stay later, `28/R11a`) | mobile, coord | 28/R6, 28/R9 | With the app closed, a new approval raises a notification on the paired phone (an emulator with the push route faked in CI); a revoked phone gets none; the notification text carries no command or diff |
| 22/D-b (M6; amends 22) | Desktop board, ticket and thread panels; drag and drop | desktop, client | A7, 22/D6, 22/D8 | The desktop's board and ticket panels match the terminal's for the same node in a scripted run; a card dropped on another column changes the ticket's state through the same method |

The 06 workflow file itself belongs to area 18 (the generic runner, M4); S1 and `02/S2` are what that workflow uses.

## Tests

- **The scenario suite (A10)** runs in the default test run on the fake provider with no network. It walks "What the operator gets" sentence by sentence on one node: the morning look, giving new work, answering a question asked overnight (below). It counts the tracking calls of a small ticket (3 to 5), reads the board in under a second with no lead running, and restarts the node in the middle.
- **Fault injection** at every commit point this area adds: claim with wake, answer with delivery, post with mention, accept with release of dependents. Properties: ticks on different lines never conflict; a late write under an old attempt is refused; projections equal a fresh fold; delivery happens once.
- **Rights**: every read path (ticket, post history, attachment bytes, search, export) is tested with a viewer, a former member and a member of another board.
- **Request snapshots** for the work card (A6) and for images per family (`15/L25`).
- **Replay** (M4): the 5 to 6 December histories become the workflow's cold-start fixture (design §9).

The three walk-throughs the design uses, as scripts for A8 and A10:

1. *The morning look.* `seam` attaches; the status line says "needs you 3": a question on t14 (recommended B), t9 in review (three mock-ups to pick), t15 interrupted. `/tasks` with "since I last looked" shows t12 moved to active, t9 to review, six new posts. On t15 the operator reassigns it; on t9 they open the three PNGs and accept.
2. *Giving new work.* `/task add "Investigate login timeout on Safari" @impl-4` creates t16, active when impl-4 claims it. `/task add` with no title opens `$EDITOR` with a template. `/attach ~/Downloads/safari.png t16`: impl-4, on a model that accepts images, sees it through `attachment_read`. `/task idea "Dark mode?"` captures a thought. `/post "Brand palette v3 is final" --pin` pins a post that every ticket's context now has.
3. *A question asked overnight.* At 02:10 impl-2 calls `ask {question: "Header variant for mobile?", options: [A, B, C], recommend: "B", reason: "B keeps the logo visible at 360 px", task: t14, blocking: false}` and goes on with t14's other lines. The ticket shows "question open", not "waiting on you". In the morning the inbox card shows B first with its reason. The operator picks C and adds "logo can shrink". The answer commits once, reaches impl-2 as steering after its current tool call, and is posted on t14.

## Documentation

Book: `docs/concepts/boards.md` (board, ticket, post, question and the six states), `docs/guides/boards-and-tickets.md` (create, take, tick, review, accept; the morning look; roles and grants), `docs/guides/questions.md` (what an agent can ask, saving and sending answers), and the generated references: the `board/*`, `task/*` and `post/*` methods, the tools `todo`, `ask`, `post`, `task_*`, the commands `seam board`, `seam task` and the `/task`, `/post` and `/attach` commands. Built-in skill for agents: `work-on-a-board` (take a ticket, tick, post, ask, hand over for review, what the work card means, why not to keep a private checklist). `docs/guides/seams-own-build.md` for the workflow of the section above.

## Risks and open questions

| Risk or question | What settles it |
|---|---|
| The first slice is 13 packages and could crowd out the team packages in M3a | M3 is split ([04](../04-roadmap.md)): boards first, build capacity (`02/B1`, `18/W3a`) before the rest of the new scope. A10 is the exit check, and the slice needs no team package, so a track can run beside the teams track |
| Which board does a team created without `--board` use? The design says legacy `task_*` act on the team's board but not how a board-less team gets one | B1's issue. Proposed: the board of the folder the team starts in, else a new board named for the team |
| `26/U7` and `26/U9` carry the existing cycle `26/U1`, `16/C7`, `13/T5` | fixed where it is, in the M0 plan-hygiene pull request of the status assessment; A8 starts when `26/U7` is real |
| A5 amends `23/V3`, which has its own package | V3 is built first; A5's row extends its test. If V3 is not merged when A5 starts, the two share one pull request |
| The local wake limit is a stand-in for `27/K13` | A3 uses it; when K13 lands the limit becomes its budget and A3's test moves with it |
| Guests see the board only through B6 (M4) | until then, a guest in a team uses the legacy `task_*` on the team's board (B1); nothing is promised to a standalone guest |
| B8 and B9 are large | each is split at issue time; B9's move and promotion are tested with a fake mesh before the real one (`20`) |
| Image cost and per-family wire differences | `15/L25` records fixtures per family; the reservation counts the estimate; a text-only model is refused before sending |
| A board can hold secrets in posts and attachments | the deny list and origin marks of 27 apply; rights are checked on every read; export is on demand and checked the same way |
| Owner decisions | none open for this area. N15 to N24 are answered ([05](../05-decisions.md#answered-on-2026-12-07)) |
