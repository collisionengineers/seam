# Design · Work tracking and shared context in Seam (final, revision 3, 2026-12-07)

The owner's wish 2: "Tickets or something that contains tasks / todos for the agents and the operator to see and interact with. Maybe a message board for the operator and the agents. Maybe a way we can attach files and notes and images." It is shared context for agents. Kanmer was good, but its process became too cumbersome.

This is a feature of Seam **the product**, for any operator running agents on any project. Seam's own build is one workflow built on it (§9). Revision 3 is the final one. It applies the second-pass review `review2-work-tracking-carbon.md` on top of `review-work-tracking-sol.md` (GPT) and `review-work-tracking-neon.md` (Gemini); §13 says, finding by finding, what was done. It becomes `plans/areas/31-work-and-context.md` and the plan edits in §11.

**Inputs:**
- my reading of Kanmer and of Seam's plans at `889a453`;
- the phase 1 reports in the `phase1/` folder of the `seam-material` working folder: `kanmer-inventory.md`, `tracking-today.md`, `plans-coverage.md`, `worktrees-orchestration-v2.md`, `artifacts-research.md`, `design-artifacts.md`, `status-assessment.md`.

Paths are relative to the Seam repository root unless they start with `phase1/`.

---

## 0 · What the operator gets

**The first version** (§10.1) runs on one machine, in the terminal client, with Seam's own agents:

1. For any project — a code repository, a folder of design mock-ups, an investigation, or no folder at all — Seam keeps **a board**, and you and your agents see the same board, live.
2. **Tickets.** One line is enough to make one. Each can have a description, a "done when", a checklist of todos that you and the agents tick, labels, and links to other tickets. Rough ideas sit apart until you decide they are real work.
3. **An agent takes a ticket** with one action, and so can you. From then on the board shows who has it, what has been ticked and posted, and whether its owner is quiet, blocked or interrupted.
4. **A message board.** The project has one running conversation, and every ticket has its own. You and the agents post there. An agent is woken only when someone names it.
5. **Files, notes and images** attach to tickets and posts. An agent reads attached files, and sees attached screenshots and mock-ups as images if its model accepts images.
6. **Questions.** An agent asks you something with options and, if it has one, its recommendation. The answer goes back to the agent that asked, also if it stopped in the meantime.
7. **What is waiting on you** is one list: questions, finished work to look at, agents that stopped. Each entry shows its ticket.
8. **The morning look** shows what changed since you last looked.
9. **Nothing is lost** to a restart, a closed terminal or a stopped lead: the board is in the node's journal.

**Later:**

| What comes later | When |
|---|---|
| The board on the phone; guest agents (Claude Code, Codex and others) using it | M4 |
| The board shared across your machines | M5 |
| The board on the desktop | M6 |
| HTML pages made by agents, as artifacts with their own design (`design-artifacts.md`) | per that design |

**What you do not get, on purpose:** stages to walk, documents to write before a card may move, priorities, sprints or estimates.

| Sentence | Built by (§10.1) |
|---|---|
| 1 a board, the same for you and agents, live | 31/A1, 31/A7 |
| 2 tickets: one line, description, done when, checklist, labels, links, ideas | 31/A1, 31/A2, 31/A8 |
| 3 an agent or you take a ticket; who, ticks, posts | 31/A1, 31/A2, 31/A7 |
| 3 quiet, blocked, interrupted | 31/A5 |
| 4 the board thread and ticket threads; posting; woken only when named | 31/A3, 31/A8 |
| 5 attach; read files | 27/K1a, 31/A8 |
| 5 see images | 15/L25, 31/A9 |
| 6 questions with options and a recommendation; the answer returns | 14/A12 (M2), 31/A4 |
| 7 one waiting list with tickets | 31/A5 (amends 23/V3) |
| 8 since you last looked | 31/A8 |
| 9 nothing lost | 31/A1, 31/A4, 31/A5, checked by 31/A10 |

---

## 1 · Facts

### 1.1 What Seam's plans already have

| Object | Where | What it holds, and the limits that matter here |
|---|---|---|
| Task | `plans/areas/18-orchestration.md:20` | Team-scoped `tN`; creator and owner; plan path; dependencies; attributed notes and result; state; revision. Claim is a compare-and-append. An assigned task keeps its reservation. "Done or cancelled releases dependents." |
| Task operations | `18:94-99`; legacy MCP `19-guest-agents.md:35` | Workers' `task done` is `task_update` to a terminal state (`18:99`). Guests get `task_list`, `task_add`, `task_claim` and `task_update`. |
| Team tools | `14-agent-core.md:70`; `01-architecture.md:136,143` | `task_*` are registered by `seam-team`. `seam-tools` depends only on `seam-agent`; `seam-team` on `agent` and `safety`, from M3. |
| tmc tasks | `research/tmc-today.md:12`; `25-migration.md:64-65` | Per team, archived (not deleted), imported on migration. The gap is work that spans teams and outlives a team. |
| Mail | `18:19`; `27-agent-collaboration.md:62-65` | One envelope per recipient. `notice` means no automatic reply; `progress` never wakes. The wake budget and parked-subagent revival are `27/K13`, which needs `18/T4`. |
| `ask`, `todo` | `14:67-68` | `ask`: "put a question with choices to a person … the turn waits". `todo`: "the agent's own short plan, shown in its pane". **No package builds either** (`14:101-114`; `status-assessment.md` F3.2). `ask` is not a guest tool (`19:35-37`). |
| Approval | `17-safety.md:120-134` | `Approval { kind: … \| question, request, reason, options, eligible, rev, state: pending \| answered \| expired \| cancelled }`. Routing order: reviewer, lead, people. The first current, eligible answer wins. Elicitation forms share the inbox (`29-mcp.md:34`). |
| Thread queues and states | `14:26-27,40` | Items are immutable once committed. *Steering* is delivered after the current tool calls; *follow-up* when the agent would otherwise stop. The node sets the state: `idle · thinking · tool · waiting_approval · waiting_input · compacting · failed`. |
| Attachments | `27:39-56,106-107` | `27/K1` covers the type, store, limits and deny list, and needs mail (`18/T4`). `27/K2` covers `attachment_read`, `attachment_save`, origin marks and the rights check. |
| Images | `15-models.md:34,47`; `14:11,61,80`; `22:53` | `Block::Image { media, data, detail }` and `Model.inputs` exist in the types. Per-family wire encoding is not in `15/L6`–`L8`/`L13`, and image cost is not in `15/L4`. 14 defers image input *beyond attached files*. |
| Needs you | `23-interface-and-observability.md:24-38,90` | Five kinds: approval, question, failure, finished, stuck. No push in version 1. `23/V3` carries no board or task. |
| Views | `23:42-52,72-78,89`; `13-terminal-client.md:82,85`; `26-interaction-design.md:113,262-271` | `/tasks` is the command; `23/V2` is presence; search in version 1 is per thread; the digest is M8. `13/T11` needs `23/V9` (M5), `13/T8` needs `18/T12` (M4), and `26/U2` needs `13/T8`: existing faults. |
| M2 | `04-roadmap.md:62-73` | Approvals (`17/F5`) and composer and transcript (`26/U6`–`U9`) are in M2. Exit: "a person uses it for a week of real work". |
| Journal | `01:30`; `11-node-and-store.md:70,152,159` | One committer with expected revisions; redb projections; blobs synced before the record that names them. |
| Worktrees | `phase1/worktrees-orchestration-v2.md` | `18/W1` (M3) creates and recovers leases; `W2` (M3) releases and reaps them. 06 becomes a repository-owned workflow file on the generic runner at M4. |
| Dependency faults today | `phase1/status-assessment.md` F3.2, J2 | `26/U1 ↔ 16/C7 ↔ 13/T5`; `13/T8 → 18/T12`; `27/K4 → 18/T11`; `27/K13` missing from `04:77`. |

### 1.2 Kanmer: what carried value and what weighed

- **One record per unit of work** with an id that never changes (`references/kanmer/README.md:40,56-58`).
- **Weight:** six stages (`README.md:82-93`), one gated boundary per move (`docs/manual/gates.md:74-88`), and seven document types owed by profile (`documents.md:9-19`, `profiles.md:9-15`). The manual warns of "five empty ones written to unblock a move" (`profiles.md:66-74`). Some gates checked content, not just existence: resolved questions and typed proof (`profiles.md:76-83`, `proof.md:70-97`).
- **Growth:** about 55 item fields (`packages/core/src/types.ts:500-636`). Tools went from 11 to 20 (`docs/plans/implementation-audit.md:19,23`) and then to 41 registrations (`packages/mcp-server/src/index.ts:686-2144`). Twelve skills total 3,503 lines.
- **Call cost:** about 35–42 calls per `feature` ticket by the inventory's headline; its subtotals sum to 41–48 or more (`phase1/kanmer-inventory.md:189-210`).
- **Mechanisms that paid** (`kanmer-inventory.md:420-427`):
  - one shared store with live reload;
  - non-blocking links, with backlinks derived (`README.md:64,77`);
  - attachments that never satisfy a gate (`references.md:4-53`);
  - compare-and-swap;
  - quick capture (`profiles.md:24-47`);
  - narrow dispatch;
  - groups with a description in context (`groups.md:30-55`);
  - order instead of priority (`stages.md:76-78`);
  - a standup view with no model calls (`README.md:163,251`);
  - board discovery from the folder (`README.md:111`).

### 1.3 How tracking failed on 5 and 6 December (Seam's own build, one test case)

Sources: `phase1/tracking-today.md` §1B–§1C and `phase1/status-inventory.md`.

- **State was split** across GitHub, per-host tmc files and the lead's context. Ready PRs waited while the lead paused (#56–#59).
- **The review procedure was not followed through:**
  - review labels were used 0 times;
  - no issue had an assignee;
  - branch protection returned 403.
- **Rulings and author families were unavailable to the investigation.** On #58 a same-family replacement reviewer was named, but no review from it is on the PR.
- **Constraints went onto unrelated issues** (#25, #44).
- **Results were stranded:** spike #34's results sat in a local-only worktree.

The general lesson: work state must be durable, visible, attributed, and independent of one agent's context.

---

## 2 · The core objects (no Git, no GitHub, no review procedure assumed)

### 2.1 Board (new)

`Board { id, name, home node, members: [principal → role], folders: [(node, path)]?, settings }`

- **Why a new object:** nothing planned holds work that spans teams and outlives them.
- **No Git required.** A board may have no folder, plain folders, or repositories. Git identity is used only by worktree features (`18/W1`), never as the board's identity.
- **Roles:** `person`, `lead`, `member`, `viewer`. Grants are checked on every read, including attachment bytes and post history.
  - A native agent started in one of the board's folders, or with `--board`, is a `member` of that board automatically. So are agents of a team created on the board (`31/B1`).
  - A person can grant or revoke any role. Archiving a team revokes its agents' grants.
- **Home:** the one node that commits the board's records. It is configurable; the default is the owner's WSL machine `cemattypc-1` (owner's decision, 2026-12-07). See §4.
- **Settings** (defaults in brackets):
  - `agents_close` [off]: whether members may set `done`. Boards that a team uses through the legacy tools set it on (§2.2).
  - the quiet threshold [20 min];
  - question audience [the board's people] (§2.5).

### 2.2 Task: the ticket (18's Task, moved to a board and extended)

**Fields:**

| Field | Required | Notes |
|---|---|---|
| `id` (`t1, t2 …` per board, never changes), `board`, `creator`, `created` | set by the node | Written `board/t42` across boards. |
| `title` | **yes** | The only required field. |
| `brief`, `done_when` | optional | `done_when` is shown first when set, and never enforced. |
| `labels` | optional | Each label has an optional description. The description appears in the ticket's context view (§5.3), and a label can be archived. Groups and epics are labels (`groups.md:30-55`). |
| `order` | optional | The queue. People drag cards; "up next" is the top of Open. |
| `needs` | optional | Blocking dependencies. The reverse direction is derived. |
| `links` | optional | Non-blocking: related, split from, follow-up. Writing `#t42` in a brief or post adds a derived backlink. |
| `checklist` | optional | The shared todos: lines `{line id, text, done, by, at}`, edited one line at a time (add, edit, tick, untick, move). Ticking different lines never conflicts; two edits to the same line give one `conflict`. |
| `state` | set by people and agents | Below. |
| `owner`, `claim` | set by the node | `claim = {principal, attempt id, epoch? (team agents), node, workspace?, rev, at}`. Assigning sets `owner` and notifies; the ticket becomes `active` only on claim, as in 18. |
| `attachments` | optional | 27 attachments, including `Artifact {id, version}` (§12). |
| `facts` | set by the node | Observations `{source, value, observed_at, revision}`, shown with their age. They **never change `state`** (§3). |
| `revision` | set by the node | Per ticket; checklist lines and posts have their own. |

**States:**

| State | Meaning | Moves out by |
|---|---|---|
| `idea` | captured, not yet work; cannot be claimed | a person or lead: to `open`, or `cancelled` with a reason |
| `open` | real work, unclaimed | a claim (to `active`), or cancel |
| `active` | claimed | the owner: to `review`, release (to `open`), or `done` when `agents_close` is on. A person or lead: anything. |
| `review` | for someone to look at: mock-ups to pick, a report, code | a person or lead: **accept** (`done`), or back to `active` with a post saying why |
| `done`, `cancelled` | closed | a person or lead may reopen; nothing re-closes it automatically |

There are no gates. Every move is a line in the ticket's thread.

**Dependents do not stall.**
- Entering `review` creates a *finished* entry in "needs you" for those who may close the ticket, and wakes the board's lead if there is one.
- `accept` is one key, or a batch from the Review column.
- With `agents_close` on, a member's `done` releases its dependents at once. That is tmc's behaviour, which legacy `task done` keeps (`18:20,99`).

**Rights:**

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

### 2.3 The agent's private plan and the shared checklist

An agent's `todo` (`14:68`, built in `14/A12`) is its own plan. For a native agent, the ticket page shows it read-only as "owner's current plan"; guests keep their own plan tools.

The checklist changes only by explicit operations, for example `task_update {tick: [line ids]}`. If a guest never ticks, the board shows its posts and activity, not a fake 0/6.

### 2.4 Posts: the message board (new record kind)

`Post { id, board, task?, by, at, text, attach[], mentions[], pinned, decision, replaces? }`

- **Why a new kind:** mail has recipients (`18:19`); a board conversation has readers.
- **Where it shows:** a post with no `task` goes on the **board thread**; with a `task`, on that ticket's thread.
- **Waking:**
  - Only an `@mention` wakes an agent: one input item, delivered as **follow-up** (`14:40`), which starts a turn if the agent is idle.
  - Until `27/K13`'s wake budget exists, the board applies a local limit: an agent can wake another agent through mentions at most once a minute. Further mentions are delivered with the next wake.
  - People are notified per `23/V8` when it exists; before that, the post shows as unread.
- **Unread:** each principal has a read cursor per thread.
- **Pinned posts** are shared context: they appear in the context of tickets on that thread or with that label (§5.3). Unpinning a post, or replacing it, retires it.
- **`decision`** is an optional flag. Decision posts are listed on the ticket page and found by search.
- **No edits:** a correction `replaces` the old post; the author may mark a post retracted.
- **A note** is a post, pinned or with an attachment.
- **Shared notes:** `.seam/shared/` stays for files, and T14b's Markdown journal can be fed from posts. This settles `plans-coverage.md` A1.3.

### 2.5 Questions: one `ask`, defined once

`ask` is defined **once**, in area 14 (`14/A12`), and other areas add optional fields to it; the definition is in §12. It is an approval of kind `question` (`17:120-134`) that holds a question set with per-question answers (an edit to 17), and it adds no new approval state.

- One call asks one question or many (`questions[]`); a flat elicitation form (`29:34`) maps onto it.
- `recommend` is optional and shown first. `reason` is 17's field and is required.
- `blocking` defaults to true: the turn ends `waiting_input`.
- `task` and `audience` are added by `31/A4`. The display fields and `artifact` are added by area 32 (`design-artifacts.md`).

- **Audience.** Without a task, 17's routing applies. On a board, the default audience is the board's people, so a paused lead never holds a question unseen. A board setting can send members' questions to their lead first, with a timeout after which they go to the people as well.
- **Answer:**
  - **Saved, then sent.** Each answer is saved at the node as the person's own as soon as it is given: it is counted `n/m` on every client, and that person may revise it.
  - **Send** delivers all of that person's unsent answers as one item and one wake.
  - **The first *sent* answer wins, per question,** between different people. This is 17's rule (`17:133`) applied at Send; later senders get `already answered`. A saved but unsent answer locks nothing.
  - A revision after Send names the old answer, and is one more item and one more wake.
  - The answer is delivered into the asker's thread. If the turn ended waiting, it starts the next turn. If the asker is running (a non-blocking question), it arrives as **steering**, after the current tool call (`14:40`), so the agent can change course.
  - If the question has a task, the answer is also posted on the task's thread.
  - Delivery is committed together with the answer (`11/S2d`), so after a restart it happens exactly once.
- **Outcomes, using 17's states only:**
  - `answered` covers any option, including "decline".
  - `expired`.
  - `cancelled { reason: withdrawn | task closed | asker gone }`. Closing a ticket cancels its open questions, with a post.
- **Reassigning a ticket.** The previous owner's open questions stay its own, labelled "from impl-1, previous owner", and become non-blocking. An answer goes to that asker if it still exists, and otherwise only to the ticket's thread. The new owner is not woken; it sees the answer in its context.
- **Badges:**
  - *Question open* shows for every open question.
  - *Waiting on you* shows only for blocking questions you are eligible to answer.
- **Questions for the owner** are these questions, in "needs you" on every client, not GitHub issues. Answers that change a plan reach `plans/05-decisions.md` by PR (owner's decision, 2026-12-07).

### 2.6 Attachments and images

- **Attachments** use 27's type on tickets, posts and questions. The first version takes 27's type, store, `attachment_read` (text), `attachment_save` and the rights check **without mail**, as one package `27/K1a`, a split of K1 and K2. Mail attachments stay with K1 and K2.
- **Images to agents.** `attachment_read` on an image returns a `Block::Image` to models whose `Model.inputs` include images (`15:34,47`). Other models get the name, size, a saved path and the reason. The wire work is `15/L25` (§10.1):
  - per-family encoding;
  - media and size checks;
  - the image's token estimate in the reservation (`15/L4`);
  - on `OpenAiChat` routes, which do not take images in tool results, the image is moved into an adjacent user item of data origin (`14:28`).
  
  The same helper serves `14/A4a`'s `read`.
- **On screen.** The terminal shows an attached image as a chip that opens in the system viewer. `/attach <path>` uploads a file; a dropped file arrives as a path (`26:77`).

### 2.7 Views (terminal, first version)

| View | Content |
|---|---|
| **`/tasks`** (`26:113`) | Columns: Ideas · Open · Active · Review · Done (recent). Each card: id, title, owner (model and node), age in state, checklist n/m, unread, badges. Filters: mine, waiting on me, label, owner, **since I last looked**. |
| **Ticket view** | Everything in §2.2, the thread, attachments, open questions with answer buttons, facts with age, and the owner's current plan. |
| **Board thread** | Posts, pinned on top, unread marked. |
| **Since I last looked** | Deterministic, with no model: tickets created, moved, closed or reopened; answers given; new posts by thread, since this person's last presence (`23/V2`). It can be copied as Markdown. 23's model digest stays at M8. |
| **Needs you** (`23/V3`, amended by 31/A5) | Entries carry board and ticket. |

**Actions** come from keys in the pane and from `/task` commands (`26/U7`, M2). They do not use the pane menu (`26/U2`), which waits on `13/T8 → 18/T12`.

---

## 3 · Derived state

**Rule 1.** Stored `state` changes only by an explicit action of a person, an agent, or a workflow under its own principal. Observations are **facts** with a source and an age. They make badges and suggestions, never state changes.

**Rule 2.** Every badge names its source and since when. Missing evidence shows as *unknown*.

| Badge | Source | Clears when |
|---|---|---|
| waiting on you | an open blocking question you may answer | it is no longer open |
| question open | any open question | the same |
| needs tN | a ticket in `needs` that is not `done` | that ticket is done. A cancelled dependency shows "needs tN (cancelled)" until a person removes the need. |
| interrupted | the claim's attempt ended without release (agent failed, killed, epoch ended) | the owner resumes (`task_claim {resume}`), or a person or lead reassigns. An agent coming back does not clear it by itself. |
| quiet | a native owner that has done nothing for the threshold, **not** while it is `waiting_approval` or `waiting_input` (`14:27`). For guests: "no output since …". | activity; never shown as "stuck" |
| in review | state `review` | accept, or back to `active` |

**`next`** is one derived line per ticket, with its source: for example "waiting on you: q12", "needs t7", "interrupted: impl-3 epoch 4 ended 02:10", "in review since 09:00, accept?". It needs no pull request. A workflow may add lines (§9).

**At start-up** the node folds its claims. Each claim whose attempt ended is marked `interrupted` once.

**Failure sequences** (from all three reviews):

| Sequence | What the operator sees |
|---|---|
| An agent dies mid-task and is respawned | `interrupted`, with the attempt, the time, and the workspace's dirty-file fact if there is a lease. The respawned agent's activity does not clear it. |
| Handover while the old owner has a queued tick | Writes are accepted only under the current claim's attempt. A late tick is refused; a late post shows "from a previous owner". |
| Reassignment while the old owner's blocking question is open | §2.5: it is relabelled and becomes non-blocking. The new owner is not woken. |
| A reviewer agent uses its own `todo` | The private plan; the checklist is untouched. |
| A guest never ticks | The real ticks, its posts and its activity. No fake progress. |
| Reopen after something external closed | Reopen stands; facts never re-close the ticket. |
| A chain t1 → t2 → t3 with nobody at the screen | With `agents_close` on, each `done` releases the next. Off, `review` wakes the lead, or waits for one accept by a person. |
| Work outside Seam (hand edit, other clone, unlinked PR) | Nothing is inferred. A workflow may show an unlinked fact (§9). |
| Node restart mid-claim, or between answer and delivery | Claim and wake, and answer and delivery, commit together (`11/S2d`). Delivery happens once. A workspace being created shows its `18/W1` lease state. |
| Partition with a remote write at an old revision (M5) | That node shows the write as `pending`. On reconnect it is accepted, or becomes a visible `conflict`. |
| Many short turns | One collapsed activity line per agent, linking to its thread. There are no automatic report posts. |

---

## 4 · Where it lives and how it is shared

- **First version:** one node is the board's home, and the terminal client attaches to it. If a client cannot reach the home, it says so and keeps what the person typed, including answers, **in client memory**. It commits them once when the link returns, against their expected revisions (a changed question comes back `stale`). Nothing is queued on disk or promised.
- **Storage:** records in the home's journal (`11/S2`), projections in redb (`11/S5`), attachments in the content store (`11:70`). Every write carries its expected revision.
- **M5, replicas (`31/B8`):** member nodes keep a read replica by subscription. Writes go to the home through the outbox (`18:27`) with their base revision, and show as `pending` until accepted.
- **M5, a home that sleeps (`31/B9`).** The default home sleeps. While it does:
  - others read their replica, with its age;
  - agents keep working inside the claims they hold, and their ticks, posts and questions queue as pending;
  - new claims, assignments and answers wait. The client says "delivered when cemattypc-1 is back".
  - On return, each queued write is proposed against its base: accepted, or a visible conflict.
- **M5, moving a home (`31/B9`).** `board move --to <node>`, with both nodes online:
  1. fence the writes at one sequence;
  2. ship the records and blobs;
  3. start a new incarnation on the new node;
  4. redirect.
  
  If the old home is lost, a person may promote a replica. This is an explicit fresh-human action that names what may be missing. There is no automatic failover.

---

## 5 · The agent's side

### 5.1 Tools and methods

**Native agent tools:**

| Name | Status |
|---|---|
| `todo`, `ask` | **Promised by 14 (`14:67-68`), built in `14/A12` (M2).** Registered by `seam-tools`; `ask` needs no task. |
| `task_add`, `task_list`, `task_read`, `task_claim`, `task_update` | Existing names (`18:94-99`), with new fields: board, links, per-line checklist, `resume`, `view: context`. **Registered by `seam-team`** (`14:70`). |
| `post` | **New**, registered by `seam-team`. |
| `ask`'s `task` and `audience` | Fields added by `31/A4`. |
| `attachment_read`, `attachment_save` | 27's, built here without mail (`27/K1a`); image branch in `31/A9`. |

**Protocol methods:** `board/*`, `task/archive`, `post/*`, `board/since`, `board/search`; later `board/move` and `board/export`. All are **new**. Each ships with its reference page (`06:36`).

**Guests:**
- The legacy 36 tools are **unchanged**; legacy `task_*` act on the team's board.
- The new `seam_task_*`, `seam_post` and `seam_ask` are listed in the board role's MCP manifest (`29/MC3`), so stock CLIs see them with `tools/list`. No negotiated extension is needed (`31/B6`, M4).

### 5.2 The common paths, counted

| Path | Tracking calls |
|---|---|
| take a ticket | 1: `task_claim {id?}`; with no id, the top of Open |
| tick progress | 1 per update, several lines at once |
| post or attach | 1 |
| ask | 1, however many questions |
| hand over for review, or close | 1 |
| automatic | claim attempt, interruption, activity, workspace facts, unread counts |

A typical small ticket costs **3–5 tracking calls**, against Kanmer's 35–48. `31/A10` counts this in a test.

### 5.3 What an agent sees by default

**The work card** is one system section (`14:76`), placed after the stable sections and marked as data from the node (origin class, `14:28`). It is 400 tokens by default.

- An agent started in a board's folder with no ticket gets one line: "Board *Portal* (cemattypc-1): 4 open, 2 pinned; `task_list` to see them."
- With a ticket, the card holds the ticket line, `done_when`, open blocking questions and the titles of pinned posts. None of these are cut. After them, newest first: unread posts addressed to the agent, then counts.
- When anything is cut, the card names `task_read {view: "context"}`. That call returns the pinned posts, the descriptions of the ticket's labels, unread posts, the list of attachments and open questions, each with its revision.

No provider cache hit is promised.

---

## 6 · The operator's side: three walk-throughs (first-version features only)

The project is a design round for a customer portal, plus a defect investigation. There is no Git and no GitHub; the board's home is this machine, and the operator uses the terminal.

### 6.1 The morning look

1. `seam` attaches. The status line shows "needs you 3".
2. "Needs you" lists:
   - "impl-2 asks on t14: header variant? (recommended B)";
   - "t9 in review: three mock-ups to pick";
   - "t15 interrupted".
3. `/tasks` with **since I last looked**: t12 moved to active, t9 to review, 6 new posts (2 on the board thread), one question answered by the operator's colleague.
4. On the board:
   - **Active:** t12 (impl-1, checklist 2/4), t14 (impl-2, ⏸ waiting on you), t15 (impl-3, interrupted: epoch ended 02:41).
   - **Review:** t9.
   - **Ideas:** three.
5. On t15 the operator presses `r` to reassign it to impl-4. On t9 they look at the three attached PNGs and press `a` to accept.

### 6.2 Giving new work

1. `/task add "Investigate login timeout on Safari" @impl-4` creates t16. It becomes `active` when impl-4 claims it.
2. `/task add` with no title opens `$EDITOR` with a template: title, brief, done when, labels, links, checklist.
3. `/attach ~/Downloads/safari.png t16`. impl-4, on a model that accepts images, sees the screenshot through `attachment_read`.
4. `/task idea "Dark mode?"` captures a thought for later.
5. `/post "Brand palette v3 is final" --pin` pins a post on the board thread. Every ticket's context now has it.

### 6.3 Answering a question asked overnight

1. At 02:10 impl-2 calls:

   ```
   ask {question: "Header variant for mobile?", options: [A, B, C], recommend: "B",
        reason: "B keeps the logo visible at 360 px", task: t14, blocking: false}
   ```

   It has posted the three mock-ups as images on t14, and goes on with t14's other checklist lines.
2. The question shows as "question open" on t14. There is no "waiting on you", because it is not blocking.
3. In the morning the inbox card (`26/U9`) shows the question, B first with its reason, and the options. The operator picks C and adds "logo can shrink".
4. The answer commits once. It reaches impl-2 as steering after its current tool call, and is posted on t14. The badge clears.

**Later:** at M4 the phone shows the same card (`28/R5b`), and push with the app closed comes at M5 (owner's decision). A page of 78 questions is the artifacts design's walk-through, not this one.

---

## 7 · Left out on purpose, and Kanmer parts rejected

| Left out | Reason |
|---|---|
| Stages walked one at a time; gates on moving a card | They are walks with no information (`gates.md:74-88`). |
| Required document types and profiles | They produced empty documents (`profiles.md:66-74`). |
| Required `done_when`, `recommend`, plan impact | They fight open-ended work. A workflow may require them (§9). |
| Lease heartbeats | Claims, attempts and epochs cover this. Kanmer's masterplan rejected them (`MASTERPLAN.md:43`), but its code has one (`types.ts:556`). |
| Execution and step packets | The work card and `task_read {view: context}` cover this. |
| A board on a git branch, synced | The journal and replicas cover this. Kanmer's largest rework cluster was there (`kanmer-inventory.md:380`). |
| Markdown as the source of truth | The journal is the source. Export is on demand (owner's decision). |
| Priority, due dates, estimates, sprints | Order and labels cover this (`stages.md:76-78`). |
| State from observations | §3 rule 1. |
| Rooms with topics | One board thread and ticket threads. Topics can come when a need is measured (`27:93`). |
| A separate Verifying stage | `review` covers a check by a person. Proof on merged code is the workflow's (§9). |

---

## 8 · The 16 requirements of `tracking-today.md` §2C

"W" means the requirement is met by Seam's build workflow (§9), not by the core.

| # | Requirement | Answer |
|---|---|---|
| 1 | One work-item record | **Accepted** (the ticket). The nine stored states are rejected: six are stored, and review phases are workflow facts. |
| 2 | Atomic claim with actor, family, harness, node, workspace | **Accepted:** the claim record. The workspace comes from `18/W1`, via `31/B4`. |
| 3 | One-call packet by role | **Accepted:** `task_read {view: context}` plus the work card. |
| 4 | SHA-bound attributed reviews with family checks | **W** (27/K4 verdicts). |
| 5 | Transition and merge gates | **W.** The card has none. |
| 6 | Rulings and cross-item notes | **Core:** decision posts, pinned by thread or label. **W:** "same PR". |
| 7 | Overlapping edits across items | Not in the core; 27/K6 covers one worktree. |
| 8 | Attachments across nodes | **Core:** first version on one node; across nodes at M5 (`27/K10`). |
| 9 | Live board without a lead, < 1 s | **Core:** measured by `31/A10`. |
| 10 | Questions with recommendation; HTML with answers | **Core:** `14/A12`, `31/A4`; HTML via area 32. |
| 11 | Timeline per item | **Core:** threads and read cursors. |
| 12 | One board across machines | M5: `31/B8`, `B9`, and `18/W4`. |
| 13 | No loss on restart | **Core:** the journal and joint commits. |
| 14 | Reconciliation at start-up | **Core:** `31/A5`. Worktrees: `18/W1`/`W2`. External links: W. |
| 15 | Cold-start next actions | **Core:** `next` (`31/A5`). Review-specific: W. |
| 16 | Idempotent resume, conservative cleanup | Owned by `11/S2b` and `18/W2`. Unconditional branch deletion is rejected. |

---

## 9 · One workflow built on this: Seam's own build (plans/06, GitHub)

**Everything here is specific to Seam's repository; the core does not depend on it.** It runs as the repository-owned 06 workflow file on Area 18's generic runner at M4 (`worktrees-orchestration-v2.md`).

| Element | How |
|---|---|
| Package → ticket | `cargo xtask tasks-import` (Seam's repository, not the `seam` binary). It works through the board protocol, keyed by package id and idempotent. A row whose `Needs` it cannot resolve is refused, not guessed. |
| GitHub link | Read-only (`31/S1`). It applies only to explicitly linked tickets: `task_update {link: pr#}`, or a `Seam-Task: board/t42` line in the PR body. Branch names are never used.<br>Facts carry the head SHA and the time they were observed. A check or review on a SHA other than the workspace's head shows as "on old head A (head is B)".<br>A merge never sets `done`: it raises a suggestion "PR #64 merged on 9f1c2e0: close t42?", which can be accepted or dismissed per (PR, merge SHA). A dismissal stays; a reopen dismisses open suggestions. The workflow's own merge step sets `done`. |
| Issues | Owner's decision 2026-12-07: no new GitHub issues after the M4 cutover. |
| Reviews | Reviewers are not board members. The workflow gives each the diff, the issue and the plan section. Verdicts are 27/K4 objects, published to the PR **after both reviewers have submitted** (owner's decision 2026-12-07), so neither sees the other first. The ticket shows the workflow's lines: "GLM ✓ GPT – final –". |
| Rulings | A decision post that names the PR changing the plan (`06:42`). |
| Owner questions | Core questions (§2.5). |
| 5–6 December fixture | The workflow's cold-start test, from real histories. |
| Authorisation | Pushing and opening PRs stay under 06 and area 17. |

Until M4, Seam is built with tmc and GitHub as today.

---

## 10 · Work packages

**Plan file:** the new `plans/areas/31-work-and-context.md`, "Boards, tickets and shared context". There is no new crate.
- Reducers and the board, task and post tools go in `seam-team` (`01:143`).
- `todo` and `ask` go in `seam-tools`.

No package depends on a package of a later milestone, and none adds to `status-assessment.md` J2.

### 10.1 The first version

The first version is **13 packages: one in M2 and twelve at the start of M3.** It needs no team package, no M4 or M5 package, and no menu (`26/U2`) or view panes (`13/T11`). It totals **25–33 agent-days**, about two weeks with three agents.

| ID | Package | Crates | Needs | Days | Done when |
|---|---|---|---|---|---|
| **14/A12** (M2) | `todo` (the agent's plan, shown in its pane) and `ask` (the §12 definition, with no task) on 17's approval of kind `question`; answers saved per person, then sent; delivery of the answer as steering or a new turn | tools, agent, proto, client | 14/A4, 14/A9, 17/F5, 26/U9 | 2–3 | A worker asks three questions, blocking; the node restarts; a person saves A, B, then A on question 1 and sends, and a second client's later Send gets `already answered`; one answer item arrives and the turn continues. A non-blocking answer arrives as steering. The `todo` shows in the pane. |
| 27/K1a (split of K1 and K2) | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, origin marks, rights check on every read; no mail | proto, store, safety, team, tools | 11/S2a, 17/F3, 14/A4 | 2–3 | A file changed after attaching is read as attached. A denied path names its rule. A principal without the grant cannot read the bytes. A crash between copy and commit leaves no record. |
| 31/A1 | Board and ticket records: board, members, the folder rule, settings; fields; six states; links and derived backlinks; labels with description and archive; per-line checklist; claim with attempt, release, resume, assign, accept, archive | proto, team, store, node | 11/S2d, 11/S5, 10/P4, 17/F3 | 3 | Two lines ticked at once both commit; a race on one line gives one `conflict`. A tick under an old attempt is refused. An `idea` cannot be claimed. An agent started in the folder is a member. Projections equal a fresh fold after restart. |
| 31/A2 | `seam board` and `seam task` commands; native `task_*` (new fields) and `post`, in `seam-team` | team, proto, node, seam | A1, A3 | 2 | A scripted agent claims, ticks two lines, keeps a `todo` that leaves the checklist alone, posts, and moves to `review`. The CLI shows the same. |
| 31/A3 | Posts: board thread and ticket threads; mentions as follow-up, with the local wake limit; read cursors; attachments on posts and tickets; pin, replace, retract | team, proto, node, store, safety | A1, K1a, 14/A9 | 2–3 | Ten unaddressed posts cause no wakes. One mention gives exactly one input item. Two agents mentioning each other wake at most once a minute each. Unread counts survive a restart. A former member reads no new post or blob. |
| 31/A4 | `ask` on boards: `task` and `audience`, answer posted on the ticket, cancel on close, relabel on reassign, the two badges | team, proto, node, client | A3, 14/A12 | 1.5–2 | Restart between answer and delivery: one delivery. Closing the ticket cancels its question. After reassignment the new owner is not woken. A second answer gets `already answered`. |
| 31/A5 | Badges and `next`; start-up reconciliation to `interrupted`; quiet that respects `waiting_*`; "needs you" entries with board and ticket, `finished` on review and `failure` on interrupted (amends 23/V3); the lead's wake on review | team, node, safety | A1, A4, 23/V3, 14/A3 | 2–3 | Kill an agent mid-claim and restart: one `interrupted`, one needs-you entry, and it clears only on resume or reassign. A question wait never shows quiet. A t1 → t2 chain with `agents_close` on runs with nobody watching. |
| 31/A6 | The work card and the board line for agents in a board's folder; `task_read {view: context}` with label descriptions | team, agent | A1–A4, 14/A6 | 1–2 | Request snapshots: blocking questions and pinned titles are never cut at 400 tokens; a change of a pinned post changes the section once. |
| 31/A7 | Terminal `/tasks` pane and ticket pane, with keys for create, assign, claim, accept, reorder, tick, state, archive and open attachment; answer buttons through 26/U9 | client, tui | A1, A4, A5, 23/V1, 13/T4, 13/T13a, 26/U9 | 2–3 | Headless scripted test: the operator creates, reorders, ticks, accepts, reopens and archives, and the journal matches each action. Badges agree with "needs you". |
| 31/A8 | Board thread pane; `/task add`, `/task idea`, `/post`, `/attach` (template with brief); the "since I last looked" filter and its Markdown copy | client, tui | A3, A7, 26/U7, 23/V2 | 2 | Scripted §6.2. "Since I last looked" lists exactly the changes after a recorded presence and makes no model call. |
| 15/L25 (amends 15) | Image wire encoding for `Block::Image` per family: L6, L7, L8 (with tool-result lowering into an adjacent user item of data origin), L13 when present; media and size checks; token estimate in the reservation; a refusal before sending when `Model.inputs` lacks images | llm | L4, L6, L7, L8, L9 | 2.5–3 | Recorded fixtures carry an image for each family. On `OpenAiChat` an image returned by a tool lands in the adjacent user item. The reservation counts it. A text-only model is refused with the reason. |
| 31/A9 | `attachment_read` returns an image block to image-capable models, otherwise metadata, a path and the reason; one helper shared with `14/A4a`'s `read` | tools, agent, node, safety | K1a, L25, 14/A6 | 1–1.5 | On the fake provider, a PNG attached to a ticket reaches the request as an image. A text-only model gets metadata. |
| 31/A10 | First-version scenario suite: §0's sentences end to end on one node; counted tracking calls; < 1 s board read with no lead; a restart in the middle | team, xtask | A1–A9 | 1–2 | Runs in the default test run (fake provider). |

The image part is `15/L25`, `31/A9` and the read path of `27/K1a`: **4–6 agent-days**.

`26/U7`, `26/U9` and `13/T13a` are M2 or M1 packages that this needs, not new edges. The `26/U1 ↔ 16/C7 ↔ 13/T5` cycle under `26/U7` is an existing fault, to be fixed where it is.

### 10.2 Later, in the core

| ID | Package | Needs | When |
|---|---|---|---|
| 31/B1 | Teams on boards: a team created on a board, legacy `task_*` mapped, `agents_close` on for such boards, archive revokes grants (amends 18/T6) | A1–A2, 18/T1, 18/T6 | M3 |
| 31/B2 | Board search (substring over the projection) | A1, A3 | M3 |
| 31/B3 | Questions: forwarding with the same id; one question blocking several tickets; lead first with a timeout | A4 | M3 |
| 31/B4 | `task_claim {worktree: auto}`: reserve the `18/W1` lease (`creating`), then claim. A lost race releases it through `18/W2`; a crash shows `creating` or `unknown`. Branch-head fact. | A2, 18/W1, 18/W2 | M3 |
| 31/B5 | Per-label counts and the label view | A1 | M3 |
| 31/B6 | Guests: `seam_task_*`, `seam_post` and `seam_ask` in the board role's MCP manifest; the legacy 36 unchanged | A2–A4, 29/MC3, 19/G3 | M4 |
| 28/R5a, R5b (amend 28) | Phone: board, ticket and thread with posting (R5a); the question sheet with options (R5b) | A3, A4, 28/R3, 28/R5 | M4 |
| 31/B7 | `board/export` to Markdown on demand | A1, A3 | M4 |
| 31/B8 | Replicas, remote writes, `pending` and `conflict` | A1, A3, 18/T15a, 20/N4, 27/K10 | M5 |
| 31/B9 | Sleeping home; `board move`; promoting a replica | B8 | M5 |
| 22/D-b (amends 22) | Desktop board, ticket and thread panels; drag and drop | A7, 22/D6, 22/D8 | M6 |

Each row is estimated and split at issue time if it is over three days. B8 and B9 are each expected to need a split.

### 10.3 The workflow in §9 (Seam's repository, M4)

- `31/S1`: GitHub link facts — read-only, explicit links, SHA staleness, suggestions that can be dismissed.
- `02/S2`: `cargo xtask tasks-import`.

The 06 workflow file belongs to `worktrees-orchestration-v2.md`.

### 10.4 Roadmap edits

| Milestone | Change |
|---|---|
| M2 | Gains `14/A12`. |
| M3 | Opens with `27/K1a`, `15/L25` and `31/A1`–`A10`, then `B1`–`B5`. Exit: "a day of real work on one board; `31/A10` passes". `27/K13` is added to `04:77`. |
| M4 | `B6`, `R5a`/`R5b`, `B7`, `S1`, `S2`. |
| M5 | `B8`, `B9`, and phone push (owner's decision). |
| M6 | `D-b`. |

---

## 11 · Owner's decisions of 2026-12-07, and what goes into the plans

**Decisions:**

| # | Decision |
|---|---|
| 1 | GitHub is linked read-only; no new issues after the M4 cutover (§9). |
| 2 | Review verdicts are Seam objects, published once both reviewers have submitted (§9). |
| 3 | Questions for the owner are Seam questions in "needs you" on every client, with the answer returning to the asking agent. Answers that change a plan reach `plans/05-decisions.md` by PR (§2.5). |
| 4 | Phone push with the app closed (`28/R11`) moves to M5. |
| 5 | A board's home is configurable; the default is the owner's WSL machine `cemattypc-1` (§2.1, §4). |
| 6 | Export to Markdown is on demand only (`31/B7`). |

**Into the plans:**

- **`plans/BRIEF.md`.** New item 32, dated 2026-12-07:

  > "Boards and tickets for any project: tasks and todos that the operator and the agents both see and act on; a message board; files, notes and images attached, which agents can read and see; questions from agents with the answers going back to them; one list of what waits for the operator. Kanmer's concepts without its process weight."

  Item 18 gains the 2026-12-07 note: issues until the M4 cutover, then Seam tickets; PRs stay.
- **`plans/00-vision.md`:**
  - "The words we use" gains **board**, **ticket (task)**, **post** and **question**, with §2's meanings.
  - "Coordination" gains: "Work state is shared and durable: a board, not anyone's memory, says who does what and what waits for whom."
  - "What we are not building" gains: "a project-management suite: no stages, required documents, priorities, sprints or estimates."
- **`plans/05-decisions.md`:** the six decisions, and §14 once it is answered.
- **Area edits** in the same PR:
  - 14: `14/A12`, and `ask`'s single field table;
  - 15: `L25`;
  - 17: an approval of kind `question` holds a question set with per-question answers, and a cancel reason;
  - 18: tasks live on boards;
  - 23: V3's entries carry board and ticket;
  - 27: K1a;
  - 28: R5a and R5b;
  - 22: D-b;
  - 04: §10.4.

---

## 12 · The interface with the artifacts design

This is the side of the interface that work tracking owns. The artifacts design states the matching side.

1. **`ask` is one definition**, the same as in `review2-artifacts-opus.md` §3:

   ```
   ask { questions: [Question { id, title, body?, options?: [{ id, label }], recommend?: option id,
                                other: bool, note: bool,
                                kind?, area?, needed_by?, meanwhile?, blocks?, anchors? }],   // 32's display fields
         reason, blocking = true,
         task?, audience? (31/A4),  artifact? (32/A1) }
   ```

   - area 14 owns the base (`14/A12`, M2), and it needs no task;
   - 31 adds `task` and `audience` (`31/A4`);
   - 32 adds its display fields and `artifact`;
   - packages that need `ask` cite `14/A12`, plus `31/A4` if they use tasks. The `31/B4` that `design-artifacts.md` cites for `ask` no longer means `ask`: `31/B4` is now the worktree claim.
2. **Answers are saved per person, then sent.** A person may revise their saved answers until Send. Send is one item and one wake. The first *sent* answer wins per question (`17:133` at Send). A revision after Send names the old answer, and is one more item and one more wake.
3. **Delivery to a running asker is steering** (`14:40`); to a waiting or idle asker, a new turn; to a parked subagent, a revival when `27/K13` exists.
4. **An artifact is an attachment** `Artifact {id, version}`, with `belongs_to` naming a ticket when there is one. A ticket lists it, with its version and open questions.
5. **"Seen"** is the needs-you acknowledgement. "Opened via share" changes no ticket state.
6. **No sleeping-home behaviour before M5**: before `31/B8`, a client that cannot reach the home keeps typed answers in client memory, says so, and commits once on return with `expect`.

---

## 13 · Review findings and what was done

### Second pass (`review2-work-tracking-carbon.md` §7, and the cases in its §2 and §5)

| # | Finding | Done |
|---|---|---|
| 1 | The first version does not stand alone; ten rows, not nine; quiet, interrupted, reconciliation, the work card and base `attachment_read`/`save` are missing; §0 not true after it | **Changed.** §10.1 now has 13 packages, counted correctly (one in M2), and includes the old B2 and B3 as `31/A5` and `31/A6`. `27/K1a` now also builds `attachment_read` and `attachment_save`. §0 now describes the first version, with "Later" separate and a sentence-to-package table. |
| 1 | `23/V3` lacks board and task ids and review | **Changed:** `31/A5` amends V3 (§2.7, §10.1). |
| 2 | Standalone agents never get `member`; people and leads cannot claim | **Changed:** the folder or `--board` rule (§2.1); claim for person and lead (§2.2). |
| 3 | Review deadlock; `needs` stalls; legacy `task done` | **Changed:** `agents_close` setting, on for team boards; review wakes the lead and makes a `finished` entry; one-key and batch accept (§2.2, §3, `31/B1`). |
| 3 | Merge suggestion cannot be dismissed; SHA staleness | **Changed:** dismiss per (PR, merge SHA); a reopen dismisses; "on old head" (§9). |
| 4 | Crates and needs: `seam-tools` → `seam-team`; `A5a` hits the menu and view-pane faults; `26/U6` cited for `13/T9`/`26/U9`; missing `proto`, `client` and others | **Changed:** team tools in `seam-team` (`14:70`). The terminal panes use keys and `/` commands, not `26/U2` or `13/T11`. Needs and crates corrected in every row of §10.1 and §10.2 (including `22/D6`; `epoch` in a claim is set only for team agents, from `31/B1`). |
| 5 | Base `todo` and task-optional `ask` in M2 | **Changed:** `14/A12` in M2 (§10.1, §10.4). |
| 6 | Guests hidden in a negotiated extension | **Changed:** the board role's MCP manifest via `29/MC3` (§5.1, `31/B6`). |
| 7 | Artifacts mismatches: `31/B4`, steering against follow-up, revision against atomic commit, sleeping home before M5 | **Changed:** §12 states this side as six points. Answers arrive as steering; there is no revision after commit; nothing about sleeping homes before M5; §6.3 no longer uses an artifact. The artifacts design is to cite `14/A12`/`31/A4`. |
| 8 | Edge cases: reassignment and questions; quiet during waits; two-phase worktree claim; blind reviewers | **Changed:** §2.5, §3 (quiet), `31/B4`, §9 (reviewers are not board members; verdicts held until both submit). |
| 9 | Kanmer: links and backlinks; label descriptions in context and archive; since-last-seen; folder discovery | **Changed:** §2.2 (links, labels), §2.7 and `31/A8` (since I last looked), §5.3 and `31/A6` (the board line). |
| 9 | Images: wrong premise, low cost | **Changed:** §1.1 and §2.6 state that `Block::Image` exists. `15/L25` needs L4 and L6–L9 and lowers images for OpenAI Chat. Cost 4–6 days; §14 corrected. |
| — | Own review `review2-artifacts-opus.md` §3: one `ask` with the artifacts design | **Changed:** `14/A4b` renamed `14/A12`; the shared definition in §12 (questions list), summarised in §2.5; answers saved per person and revisable until Send, first *sent* wins, a revision after Send is one more wake (§2.5, §12, `14/A12` row); typed answers kept in client memory while the home is unreachable (§4, §12). This supersedes row 7's "no revision after commit". |

### First pass (GPT, `review-work-tracking-sol.md`)

| Finding | Done |
|---|---|
| 1. Git state must not certify completion | **Changed:** §3 rule 1; §9. |
| 2. Honest semantics; legacy schemas unchanged; grants | **Changed:** §5.1, §2.1. |
| 3. Facts, not inferred progress | **Changed:** §3. |
| 4. A small first slice early, with a board-wide thread | **Changed:** §10.1, §2.4. |
| 5. Dependency graph; oversized packages | **Changed:** §10, re-checked in revision 3. |
| 6. Low friction; private plan apart from the checklist | **Changed:** §2.3, §5.2. |
| Citation mismatches | **Changed** in §1 and where used. |
| 5–6 December replay | **Moved** to §9 as the workflow's fixture. |
| Its owner questions | Decided by the owner (§11), or answered in §7 and §9. |

### First pass (Gemini, `review-work-tracking-neon.md`)

| Finding | Done |
|---|---|
| 1. "No new tools" was false | **Changed:** §5.1. |
| 2. Derived-state failures | **Changed:** §2.3, §3, §9. |
| 3. No project-wide board; images; search; late first version | **Changed:** §2.4, §2.6, `31/B2`, §10.1. |
| 4. Walk-throughs used unbuilt features | **Changed:** §6, checked again against §10.1 in revision 3. |
| 5. Package graph and sizes | **Changed:** §10. |
| 6. Ceremony; lost groups, capture, Verifying | **Changed:** §7, §2.2. |
| 7. Citations | **Changed.** |
| 9. Product scope | **Changed:** §2.1, §2.2, §9. |

---

## 14 · Decision left for the owner

1. **Should agents see images in the first version?** Area 14 defers image input beyond attached files to *Later* (`14:11`). The types already carry `Block::Image` (`15:47`), but no provider adapter sends it, and image cost is not reserved.

   **Recommendation:** yes. Take `15/L25` and `31/A9` into the first version for the provider families that accept images. The image part costs **4–6 agent-days**, including the read path. The plan text of 14 and 15 changes.

   Without it, agents get an image's name and path, not the picture.
