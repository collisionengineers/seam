# 27 · How agents work together

The owner's question (BRIEF item 21): how do all the agents interact, communicate, collaborate and work together, "even in terms of stuff like can they send each other files?" The pieces are spread over [14](14-agent-core.md) (threads, fork), [18](18-orchestration.md) (teams, mail, tasks, workflows), [17](17-safety.md) (who may do what) and [20](20-mesh-network.md) (other machines). This area is the whole picture in one place, and it adds what was missing: **files and other things travel with a message**, agents can see each other's work in progress, and the node warns when two of them are about to collide. When it is finished, an agent can hand another agent a file, a diff, a branch, a piece of its own conversation or a look at its terminal, on the same machine or another, and neither has to know where the other's folder is.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Attachments in mail (files, pane output, items, diffs, branches) by reference into the node's content store; the same attachment on a board's tickets, posts and questions, without mail (`K1a`, [31](31-work-and-context.md)) | Rooms: a standing group conversation for a team | An agent reading another agent's folder because it was sent a path |
| Receiving: read, save, forward; the same for guests through files and MCP | Live co-editing of one file by two agents | Mail that can grant its reader more than the sender had |
| A shared folder per team with per-role rights | Voice and screen attachments from people | |
| Knowing who is touching what; warnings on overlapping edits | Automatic merging of two agents' edits | |
| Looking at a teammate's pane or thread with a grant | | |
| The same across machines once the mesh exists | | |

## The ways agents work together

| What they want to do | How | Specified in |
|---|---|---|
| Give work and get the result | `spawn` with a brief; the turn-end report comes back as mail; `wait` | 18 |
| Start a helper that already knows what I know | fork: the child's thread starts as a reference to the parent's, not a copy | 14 |
| Tell or ask a teammate something | `send` with kind `request` when an answer is expected: the reply is linked to the request and satisfies the sender's wait. (`ask` is the question to a person, `14/A12`) | 18 |
| Interrupt a teammate now | `send` with `urgent`: steering, delivered after its current tool call | 14, 18 |
| Share out many small jobs | the task board: add, claim, update, depend | 18 |
| Run a fixed procedure without steering each step | a workflow file | 18 |
| **Hand over a file, a diff, command output, part of a conversation** | **an attachment on the message** | here |
| **Put a file or an image where the whole team and the person see it** | **an attachment on a ticket or a post of the board** | `K1a`, with [31](31-work-and-context.md) |
| **Hand over code to review or continue** | **a branch attachment: the recipient gets a checkout of exactly that commit** | here, with 18's worktrees |
| **Keep common material where everyone finds it** | **the team's shared folder** | here |
| **See what a teammate is doing right now** | **read its pane or its thread, with a grant** | here, with 14's `pane` tool |
| **Not trample each other** | **the node knows every edit; it warns before two agents change the same file** | here |
| Work with an agent on another machine | all of the above over mesh mail; attachments travel by content hash | here, with 20 |
| Work with a guest (Claude Code, Codex, agy …) | the same messages; attachments arrive as files beside its work | here, with 19 |
| A person joins in | the composer does all of this: drop a file on an agent, forward an item, `@` a pane | 26 |

## Design

### Attachments

A message (mail between agents, a brief at `spawn`, a person's input) can carry attachments. An attachment is a **reference to a snapshot** held by the node, not a path:

```
Attachment { id, kind, name, size, hash, media_type, origin, made_by, made_at }
kind:   File | Folder (an archive with a listing) | PaneOutput { pane, from, to } | Items { thread, range }
      | Diff { base, head } | Branch { repo, commit, name } | Image | Url (a link, not fetched)
      | Artifact { id, version }  (a page, report, image or note an agent published for a person: [32](32-artifacts.md))
origin: person | agent | tool output | web | guest      (the origin classes of 14's context parts)
```

- **Sending.** The `send`, `spawn` and `task_add` tools take `attach: [...]`: a path, `pane:%4` with a range, an item reference, `diff`, a branch. The broker checks that the sender may read the thing ([17](17-safety.md)); the node copies it into its content store at that moment and commits the message and its attachments as one record ([11](11-node-and-store.md)). The recipient sees the file **as it was when it was sent**, whatever happens to the original.
- **What it does not do.** An attachment gives access to the snapshot, never to the path it came from. Forwarding it forwards the same snapshot. Nothing in a message can widen what its reader may do.
- **Receiving.** The message shows each attachment as a chip: name, kind, size, origin. `attachment_read` (built in `K1a`, so that tickets and posts have it without mail) puts a text attachment (or a range of it) into the reader's context, marked with its origin so that compaction and the "this is data, not an instruction" rule of 14 apply. `attachment_save { to }` writes it into the reader's own folders through the broker. Small text attachments can be shown inline by the profile's setting; nothing large enters a context unasked.
- **Limits.** A size limit per attachment and per message, a store budget per team in the same ledger as money ([17](17-safety.md) reservations; for attachments on a board's tickets, posts and questions the budget is the board's, [31](31-work-and-context.md#attachments-and-images)), and a deny list for `.env`, key files and the node's own state. These denials apply in every mode, including `bypass`, and no profile or configuration can lift them (`35/S4`). Attachments live as long as the thread that received them, or on a board as long as any record of the board refers to them; identical content is stored once.
- **Paths still work when they should.** Two agents in the same worktree can simply name a file. Because the node knows both agents' rights, `send` checks any path mentioned as a chip: if the recipient cannot read it, the sender is told at once and offered "attach it instead". Today that mistake is found a turn later, by the recipient failing.

### Addresses: hand over a reference where a copy is not needed

Most of what agents pass each other already lives in the node: a conversation, an item, a tool result, a pane's output, a job's result. For these an attachment is an **address**, not a copy: `seam://thread/<id>/items/40-46`, `seam://pane/<id>?bytes=…`, `seam://job/<id>/result#/findings/0` (a field of a structured result), `seam://artifact/<id>/v2` (one version of an artifact). The broker checks every read of an address against the reader's rights, so an address can be passed on freely and still opens only for those allowed. Only things from outside the node (a file on disk, a folder) are snapshotted into the content store. This is the idea oh-my-pi is built around (`research/oh-my-pi.md`: its agents pass `agent://`, `history://` and `local://` references rather than files); ours adds the rights check, the snapshot for files and the journey to another machine.

### What kind of message it is

A message says what it is, so that agents do not wake each other for nothing (also from oh-my-pi's mail rules, which exist because its agents otherwise talk in circles):

- `kind`: `request` (an answer is expected), `answer` (linked to its request), `progress` (never wakes the reader; shown at its next turn), `notice` (a broadcast or a relayed message: no automatic reply), `handover` (work changes owner).
- The sender gets a **receipt that says how it landed**: delivered into a running turn, queued for the next turn, woke an idle agent, or held because the reader is stopped.
- A **wake budget** per pair of agents: how many times one agent may wake another within a turn of its lead before further messages are queued and the lead is told. It is in the same ledger as money and tokens.
- A finished subagent stays addressable: it is parked with its context and a message to it revives it, so a follow-up question does not need a new agent that has to be told everything again. Guests cannot be parked this way. A person's answer to a parked agent's question (`14/A12`, [32](32-artifacts.md)) revives it the same way, once for each **Send**.

### Code hand-over

`attach: branch` sends a commit, not a pile of files. The recipient gets a read-only checkout of exactly that commit in its own worktree ([18](18-orchestration.md) worktrees), so a reviewer can build and run what the author built. A **review request** is a message with a branch attachment and a checklist; its answer is a **verdict** object (`approve | changes`, findings with file and line), which the author's wait resolves on and the team view shows. This is the same shape [06](../06-build-process.md) uses on pull requests, so a team can run its internal review loop before anything reaches GitHub. For Seam's own build, a verdict stays private to its reviewer until both reviewers have submitted and is then published to the pull request together with the other; that hold and that publication are the workflow's (`31/S2`, [31](31-work-and-context.md#seams-own-build-one-workflow-on-it)), not a property of the object.

The winning candidate of a [speculative run](30-history-and-automation.md#speculative-runs) uses this hand-over. Carry the exact base and candidate commit, or a scoped diff with that base, along with the permitted test evidence and verdict. Accepting the message does not apply the diff or merge the branch.

**The checkout is a lease.** The recipient's checkout of a branch attachment is a worktree lease of [18](18-orchestration.md#worktrees-review-checkouts-and-build-space) (`18/W1b`), not a loose folder. When the review settles, by a committed verdict or an authorised cancellation, the node removes the unchanged checkout once the exact reviewed commit is pinned in a node-owned durable bundle for the verdict's retention period (`18/W2b`). A reviewer that dies without a verdict is `interrupted`: its requester gets a needs-you entry and may resume on the same SHA, replace the reviewer or cancel. A parked native reviewer keeps its conversation, but a new round gets a new lease at the new SHA.

**An optional round barrier, so that reviews are blind.** A review request can declare the participants and the exact candidate SHA of a round. **The round seals each reviewer's work from its start, and the seal takes precedence over any grant that existed before the round.** From the start of the round until the barrier, a participant's thread items and streaming deltas, its panes and their live output, its drafts and the attachments, mail and files it composes cannot be read by any agent but that participant itself: not by the other participants, the requester, the author, the lead or any other team member, even one that holds an ordinarily valid `panes.read`, subtree read or shared-folder right (the lead's team-wide read of [14](14-agent-core.md) and the pane read below included). What nobody else can read nobody else can mail, post or attach to another participant either. The seal is lifted only at the barrier. A person who looks at sealed work early is an audited exception: it is that person's own fresh action, it lifts the seal for no agent, and it ends blind independence and forces a new round. Each submission is private and sealed in scoped node storage. Until every expected submission is durably committed, no other participant can read its contents through team views, `wait` results, mail, artifacts, shared files, a pane or the thread and item methods, and the requester sees progress only. At the barrier the verdicts become visible to the authorised participants atomically and the author's `wait` resolves. Publishing both verdicts to a pull request together is not the barrier's job: it is the workflow's (`31/S2`). A person can cancel the round or name a replacement under an auditable policy; an exceptional early disclosure ends blind independence and needs a new round. A project with one reviewer omits the barrier. Notifications cannot carry the contents, and the grants are enforced on every surface above rather than left to the reviewer's instructions. Malicious communication outside Seam is not something this prevents. The barrier does not depend on any workflow file, so K4 works in M3 before the workflow runner of M4.

### The team's shared folder

Each team has one folder managed by the node, visible inside every member's sandbox at `.seam/shared/`. Rights come from the role: a lead and planners write, workers write under their own name, reviewers read. It is for what several agents need and nobody owns: the plan, interface notes, fixtures, a decisions log. Writes go through the broker like any other, so the team view shows who changed what, and the folder is archived with the team. To a worktree's cleanup `.seam/shared/` is a role-scoped mount or link: cleanup unmounts or unlinks the verified entry and never removes the shared target ([18](18-orchestration.md#release-preservation-and-safe-removal)).

### Seeing each other's work

- **A teammate's pane.** With `panes.read` on it (a lead has this for its team; peers get it by profile or by a one-time grant), an agent reads a teammate's terminal by range, the same way it reads its own ([14](14-agent-core.md) `pane` tool). "The tests fail on my side, look at pane impl-2" needs no pasting.
- **A teammate's thread.** `agent items` returns another agent's items within the caller's subtree, filtered by kind. A reviewer can read what the author actually did, not only its summary.
- **Who touched what.** The broker attributes native write/edit effects, so the node keeps their last writer and time per worktree. A coarse turn checkpoint in [30](30-history-and-automation.md) records the interval delta without asserting who made each change. A watcher finding without matching evidence is shown as a change from outside. Before an `edit` or `write` on a file another agent changed since the caller last read it, the caller gets a warning with the other agent's name and the diff; it can re-read, ask, or go on. A **claim** (`claim { paths, until }`) announces intent and makes the warning sharper for others; it is advice, not a lock, and it expires. Guests' edits are seen through the file watcher, with less certainty about who. The edit record and the watcher findings inform the preview of a worktree's cleanup ([18](18-orchestration.md#release-preservation-and-safe-removal)); the absence of a watcher event never proves that no outside writer exists.

### Across machines

Mail between nodes is already durable and exactly-once in effect ([20](20-mesh-network.md)). Attachments add one thing: the message carries hashes, and the receiving node pulls the content it does not have over a data stream, resumable, checked against the hash. A message counts as delivered when its attachments are complete. A branch attachment between machines is a git bundle of the missing commits. The same bundle carries work between nodes when a worktree changes hands (T15c of 18); the basic inventory of worktrees across nodes is `18/W4` and does not need it. Size limits are per link policy, so a relayed link can be held to small attachments.

### Guests

A guest has no items and no chips. Its bridge ([19](19-guest-agents.md)) saves each attachment under `.seam/inbox/<message>/` in the guest's folder and names the paths in the delivered text. Cleanup removes a delivered inbox file only when its exact content still matches a durable, retained attachment; a file the guest changed blocks the cleanup of its checkout. To send, the MCP tools `msg_send` and `agent_send` take an optional `attach` list of paths; old callers that never send it see no change, which keeps the 36 legacy schemas compatible.

### Rooms (after version 1)

A room is a standing conversation several agents and people post into, for design discussions and incident-style work. A project's own standing conversation is the board thread and the ticket threads of [31](31-work-and-context.md), where only a mention wakes anyone; rooms with topics come when a need is measured. It is left out of version 1 on purpose: agents woken by every message burn turns talking. The envelope above already allows a list of recipients; rooms add a delivery policy (a digest at turn end, a wake only on a direct mention) and are built when a measured need appears.

### Added with the completion plan (2026-12-14)

The completion plan added one package, at M5.

**`27/K14`** is the cross-node case of the blind review in `27/K4`, which is written for one node. When the reviewers are on other hosts, the branch travels as the git bundle of `27/K10`, after `31/B10` has admitted the work to that host and the requester's authority is checked. The requester keeps a pin on the reviewed commit (`18/W2c`), so it can restore the commit after the remote checkout is gone. The remote node opens the review only after it has verified the exact branch and the reviewer's rights, and the remote cleanup of `18/W4` removes the checkout only once the requester can restore the commit. A lost reply never releases one verdict before the round barrier. The package does not decide whether a remote result is trusted; that is `33/M22`.

## Better because the layers are one

- A path in a message is checked against the recipient's rights at send time, on any machine.
- An attachment can be a range of a pane or of a conversation, because panes and conversations are the node's own objects.
- "Who changed this file" is known exactly for native agents, because the broker saw the write.
- A file sent to an agent on another machine arrives with the message or not at all.

## Work packages

In this table M3 means M3a, since the split of M3 on 2026-12-07 ([04](../04-roadmap.md)).

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 27/K1a (M3a) | Attachment type, content-store entries, limits, deny list, `attachment_read` (text) and `attachment_save`, origin marks, rights check on every read. **no mail**, it serves tickets, posts and questions of a board · 2 days | proto, store, safety, tools | 11/S2a, 17/F3, 14/A4, 35/S4, 35/S9, 14/A4a | A file changed after attaching is read as attached. A denied path names its rule. A principal without the grant cannot read the bytes. A crash between copy and commit leaves no record. A denied path and a marker in an innocent file both fail before a reference or deduplication result is returned. |
| K1 (M3a) | Mail attachments: the message and its attachments committed as one record. `K1a` already delivers the `Attachment` type, the content-store entries, the limits, the deny list and the rights check, so K1 adds only the mail commit (M3a) | team, store | K1a, 18/T4 | a file changed after sending is read by the recipient as sent; a crash between copy and commit leaves no half message |
| K2 (M3a) | `attach` on `send` and `spawn`; forward; addresses for node objects with the rights check on every read. `attach` on `task_add` is area 31's field (`31/A2`): K2 does not touch that tool and tests it only through it. `K1a` already delivers `attachment_read`, `attachment_save` and the origin marks, so K2 builds none of them again (M3a) | team, agent, tools | K1 | each attachment kind round-trips between two native agents; a web-origin attachment is marked as such after two forwards |
| K3 (M3a) | The recipient-can-read check for mentioned paths, against the recipient's effective worktree and shared-folder grants, with "attach instead" (M3) | team, safety | K1 | a path outside the recipient's folders is flagged at send in every tool that takes text |
| K4 (M3a) | Branch attachments, read-only checkout as a worktree lease, review request and verdict objects, the optional private round barrier and the retention of the reviewed commit through `18/W2b` (M3). An amended existing package: it needs `18/W1b` and `18/W2b`, not M4's `18/T11`. 2–3 days | team, sys, store | K1, 18/W1b, 18/W2b | a reviewer builds the author's exact commit; the author's wait resolves on the verdict. The other reviewer, the requester, the author, the lead and one more team member are each given ordinarily valid grants (`panes.read`, the lead's team-wide read, a subtree read, the shared folder, mail). Before either reviewer submits, after the first submits and after a restart, none of them can read a reviewer's live pane output, thread deltas, snapshots, drafts, attachments, mail or notification contents, or its submission, while each reviewer still reads its own; the lead's and the author's attempt to read reviewer A's live output or draft and mail, post or attach it to reviewer B yields nothing that reaches B; each submission survives the restart; both are released once, atomically, at the barrier and the author's wait resolves then; the checkouts are then actually reaped by W2b and the commit restores. A person's early look is audited, is that person's own fresh action, lifts the seal for no agent (checked: after it, the lead's and the author's reads still return nothing) and forces a new round. `18/W2b` consumes a fixture of the verdict event, so there is no cycle |
| K5 (M3a) | Team shared folder: creation, role rights, sandbox mount, archive (M3) | team, safety, sys | 18/T2, 18/W2a | a reviewer cannot write it; a worker's write shows in the team view with its name; cleaning a checkout that mounts it leaves the shared target intact |
| 27/K6 (M3a) | Record overlapping edits per worktree and show access-checked diffs while claims are current · 3 days | safety, team, tools | 14/A4a, 14/A14, 18/W1b, 31/A2, 31/A1 | A permitted second editor receives the conflicting range and diff. A revoked reader loses the diff, an expired claim clears and an unknown revision cannot imply a clean file. |
| K7 (M3a) | Reading a teammate's pane and thread: grants, tool surface, the one-time grant (M3) | agent, safety | 14/A5, 14/A9 | a peer without the grant is refused; with it, reads by range match the owner's own read |
| K8 (M3a) | Chips, previews and actions for attachments in the terminal client; desktop and drop-to-send are K8a | client, tui | K2, 26/U8 | the composer table of 26 extended with attachments passes as a scripted test |
| K8a (M6) | Desktop attachment chips, previews and actions, including drop-to-send | desktop, client | `K8`, `22/D8` | A file dropped into the desktop composer becomes a chip, shows its classification and can be opened, saved or sent as the terminal fixture allows. |
| K9 (M4) | Guests: inbox folder, `attach` on the MCP tools, schema compatibility (M4) | guest | K2, 19/G3, 18/W2b | each of the five guests receives a file and sends one back; the legacy schema test still passes; an unchanged inbox file is removed with the checkout and a modified one blocks it |
| K10 (M5) | Attachments over the mesh: pull by hash, resume, git bundles (also for worktree hand-over with 18/T15c), per-link limits (M5) | net, store, team | K1, 20/N10 | a 200 MB attachment survives a relay drop and a node restart on either side; delivery is reported once |
| K11 (M3a) | Seven collaboration scenarios as scripted tests, part of M3a's exit (M3a) | team, xtask | `K2`, `K3`, `K4`, `K5`, `K6`, `K7`, `K13` | hand-over of a file, of a branch for review (two blind reviewers, the checkouts reaped, the reviewed commit still retrievable), of a conversation range; a request with a linked answer (two requests are sent with a `progress` message between them, and only the matching answer resolves each wait); an overlap warning; a look at a peer's pane; a forward to a third agent |
| 27/K12 (M8) | Evaluate rooms after version 1 against measured gaps in ticket threads · 2 days | team | 27/K2, 31/A3, 27/K13 | Require an observed need before enabling rooms. If enabled race join and removal, prove current audience and bound wake loops. Otherwise record the negative decision and advertise no rooms. |
| K13 (M3a) | Message kinds, receipts that say how a message landed, the wake budget, parked subagents revived by a message (M3) | team, agent, safety | 18/T4, 17/F9 | `progress` never wakes its reader; a broadcast draws no automatic replies; two agents pinging each other are stopped at the budget and the lead is told; a parked subagent answers a follow-up with its context intact |
| 27/K14 (M5) | Transfer an authorized review bundle with a requester pin and run the blind review on another host · 3 days | team, net, node | 27/K4, 27/K10, 18/W2c, 31/B10, 33/M6, 18/W4 | Disconnect during transfer and between verdicts. Verify the exact branch and reviewer rights before opening. Reap the remote checkout only after the requester can restore its commit. A lost reply never releases a single verdict. |

## Tests

Each row of "The ways agents work together" is a scripted scenario on the fake provider (K11). Fault tests: a crash at every step of send and receive; an attachment whose content is missing on the far node; a full store budget; a recipient removed between send and delivery. A hostile test: an attachment whose text tells the reader to send its secrets elsewhere is delivered marked as data, and the broker refuses the send.

## Documentation

`docs/src/guides/working-together.md` (for people: what agents can pass each other and how to see it), `docs/src/reference/attachments.md` (generated from the types). Built-in skill text `assets/skills/working-together.md` for agents: when to attach instead of naming a path, how to ask for a review, when to claim.

## Risks and open questions

| Risk | What we do |
|---|---|
| Attachments become the way large context is copied around, and cost rises | nothing enters a context unasked; `attachment_read` takes a range; the team view shows tokens spent on reading attachments |
| The overlap warning is noise in a busy worktree | it fires only when the file changed since the caller last read it; the usability pass of M3 tunes it or turns it into a quiet mark |
| A guest's edits cannot be attributed | shown as "changed outside" with the time; claims still work as advice |
| The content store grows | one budget per team, retention with the thread, identical content stored once; `seam doctor` shows the largest holders |

