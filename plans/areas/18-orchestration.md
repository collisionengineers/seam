# 18 · Orchestration

A lead can create a team, fork or spawn a worker, give it a task, answer an approval and receive its final answer after every client detaches. The same operations coordinate native threads, guest CLIs, remote workers and one-shot jobs. The team’s home node owns its roster, mailbox and board.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Linux nodes, native and guest teams, explicit local/remote execution, cloud jobs, the existing YAML workflows, worktrees, six skills and all legacy rows below. Plain SSH hosts can carry qualified guests. | Automatic host selection and idle native moves (M8), full Windows/macOS nodes. | Implicit ownership by display name, wider grants on fork, overlapping active executors, provider secrets in team history. |

## Design

**Ownership.** `seam-team` implements team reducers, scheduling and the built-in team tools. It uses agent/safety contracts and receives broker and committer ports from `seam-node`. The node also wires transport, placement, Git and config. Wire DTOs live in `seam-proto`, shared identity types in `seam-base`, OS effects in `seam-sys`. `seam-mcp` translates protocol calls and `seam-guest` translates vendor evidence onto the same authorized operations. `seam-store` implements the single committer. Team, mail, task and run histories are projections of its journal. [Architecture](../01-architecture.md#the-crates), [node and store](11-node-and-store.md).

| Type | Persisted authority and invariants |
|---|---|
| `TeamId, AgentId, Membership, LeadSeat, ExecutionEpoch` | The home node journal records creator, parent membership, agent kind, scoped lead identity, workspace, execution node, epoch, initial spec and effective snapshot. Human-readable aliases resolve within a team incarnation. Archive stops new work. Remove a stopped member without losing attribution. |
| `Placement, SurfaceRef, WorkspaceRef` | Execution node and visibility are independent. Use the requested execution node or the local default, then hidden, tiled, float or own window. A floating view tracks ownership and explicit keep, draft, pending question, unread work, child duties and linger before closing. A session/window is mux state. |
| `Envelope, MailReceipt, DeliveryIntent, ReportRoute` | One envelope per recipient, with immutable ID, payload fingerprint, requester, reply-to, urgency, execution epoch and delivery state. Read/unread and input acceptance have separate receipts. Team mail and thread input can change in the same local journal record. |
| `Task, Assignment, ObserverCursor` | A task lives on a board ([31](31-work-and-context.md)): tN alias per board, creator/owner, plan path, dependencies, attributed notes/result, state and revision, and the board's fields (checklist, labels, links, claim attempt). Claim by compare-and-append. Done releases dependents; a cancelled dependency keeps them blocked until a person removes the edge ([31](31-work-and-context.md#derived-state)); where the board does not let agents close (`agents_close` off), a worker's done moves the task to `review` and a person or lead accepts. An assigned but gated task retains its reservation. Cursor records scope, filter, delivered offset and acknowledged offset. |
| `Job, Swarm, Run, StepAttempt, ArtifactRef, WorktreeLease` | Persist immutable spec, principal, inputs, concurrency, attempt IDs, outputs, deadlines, result/error/usage, branch/base and starter recipient. A run has a run-specific journal projection, team, worktrees and archive independent of its creator’s team. |
| `EffectiveSpec, CapabilitySet, BudgetReservation, ApprovalRoute` | Store inputs and versioned references, provenance and narrowed grant. Safety owns policy decisions, budget ledger and approvals. Identities and secrets are separate. Retain only credential references in logs. |
| `HostProfile, ResourceSample, CleanupFinding` | Host aliases resolve to node keys or SSH targets. Load includes sample time, memory, CPU, job/agent counts and freshness. Findings include owner, last observation, proposed action and required revision. |

**Tasks live on boards.** Work that spans teams and outlives them needs a home that is not one team's archive, so the task record of this area moves onto a board, a node object with members, tickets, posts and questions ([31](31-work-and-context.md)). A team is created on a board (`31/B1`) and its agents are members of it. The legacy `task add|list|show|claim|update|done` calls and the guest tools `task_*` (the 98 rows below and the 36 MCP registrations) keep their names, schemas and results and act on the team's board. Because tmc's `task done` closes the task and releases its dependents, a board that `31/B1` creates for a team has `agents_close` on; a board a person already uses keeps its own setting, and a worker's `task done` there moves the task to `review`. A team created without `--board` uses the board of the folder it starts in, else a new board named for the team (`31/B1`). A cancelled dependency no longer releases its dependents: this is the one change to the legacy results, and it follows area 31. Everything else in this area about tasks (compare-and-append claim, reservations, dependents, notes) holds unchanged.

**Dispatch and recovery.** Submit a proposal with principal, method, caller key, parameter fingerprint and expected revisions to the home committer. It checks committed and staged state, including other proposals in the same batch, syncs before replying and replays the original result for the same key. Each local native turn end, locally addressed reports/mail, remote outbox intents and local wake intent form one commit. For native input, commit acceptance and its queue item together. Large payloads are synced before their references. Recover projections and cursors from the node journal. [Area 11](11-node-and-store.md), [area 20](20-mesh-network.md).

Across nodes the source commits a per-recipient outbox entry. The recipient’s home verifies a fresh grant and the stable operation identity of area 20, commits its inbox effect and receipt together, then acknowledges. Retry an uncertain link with the same logical ID and payload under current credentials. Retain unsettled intents and destination receipts until the durable settlement acknowledgement, then keep a tombstone for the advertised window. An expired key yields `dedupe_window_expired`. A restricted receipt lookup after revocation can report reconciliation status only within current authority. Neither case restarts the operation. Within the delivery record distinguish queued, claimed, submitted externally, accepted, started, completed, interrupted and unknown. A PTY write or inbox read earns neither an accepted turn nor a final. If the guest dies without a final, record the evidence and notify the requester of that outcome.

**Reports and wake.** Route a terminal result once per `(turn, recipient)` to lead and original requesters. A linked peer answer satisfies its peer route. Sub-leads hold routine partials until their children settle, then send one roll-up. Errors and explicit answers retain their direct route. Observer replies go to their requester, and workflow replies to the step attempt. Ordinary input queues. Authorized urgent input steers at a supported boundary. Each person’s native draft stays private and revisioned. A local native scheduler consumes the committed wake. A guest wake uses one journaled claim per recipient and mail ID set, bound to the current turn/guest epoch, claimant, deadline and attempt. Transfer an expired claim by revision only before external submission or after evidence of nonacceptance. After a possible write/host submit, keep `unknown` visible until a matching receipt, verified history or a person reconciles it. A manual inbox take never acknowledges the guest turn. [Guest delivery](19-guest-agents.md), [legacy routes](../research/tmc-today.md#1-what-it-is).

**Limits and approvals.** Resolve the selected profile and pins before comparing the effective spec against every ancestor. Preserve user-profile replacement, scalar overrides, shallow named-map merge, deduplicated path lists and repeated argv. Area 17 owns the reservation ledger. Reserve before each billable attempt against the subtree’s available allocation, including concurrent siblings and retries. Settle reported usage, label estimates, retain uncertain reservations and refuse a hard cap when cost cannot be bounded. Split allocations at remote placement in v1. The broker checks the final tool, arguments, principal and policy revision after transformations. Bind the approval to their hash, expiry, options and revision. `approval/respond` specifies the observed revision. The committer checks present eligibility and scope against staged state, records one answer and resumption intent, and returns the winner to later respondents. Recheck the hash and grant at execution. Route rules → scoped reviewer → eligible lead/controller → person according to 17. Fresh-human checkpoints always require the person. Vendor decisions also require 19’s exact request-bound response. [Safety](17-safety.md), `../src/core/{profiles,ceiling,permissions,rules}.ts`.

**Placement.** In v1 execute locally by default or on the explicit eligible target. Survey shows load, freshness, credentials and available capacity for the caller’s choice. Fail visibly if the selected host cannot enforce the spec. Reserve slots by operation ID. Surface layout is independent of host selection. **After v1**, T16 can move an idle native worker. Drain the old broker and outstanding sends, stop and confirm the whole process tree (including child writers), fence the former execution epoch at the broker and every receiving home, then snapshot the quiescent workspace and thread. Stage and verify content, credentials and narrower grants. Commit one new placement generation at home before target effects. Keep a partitioned or unverifiably quiescent source pending, with no target execution. Revalidate home incarnation after restore. Discard staging before commit or reconcile forward after commit. Preserve AgentId, mail order and view links. [Decisions 16 and 20](../05-decisions.md).

**Jobs and workflows.** Delegate is one result, optionally structured and schema-validated. Swarms preserve input order and per-job outcomes across bounded concurrency, cancellation and quota waits. A log/board view is optional. [Area 29](29-mcp.md#seams-own-beyond-the-standard) exposes the same job or run through a standard task or the richer Seam extension.

**Speculative jobs and rule firings.** [Area 30](30-history-and-automation.md) uses T8's attempts, worktree leases from T11, the budget router and the run receipts for a speculative group. A best-of-N or debate-with-judge step can use that same group, with no extra dispatcher. Keep one outcome per candidate and one choice per run revision. A firing is an ordinary job with a stable admission receipt and the rule owner's grant. Handoff and unknown external attempts follow the existing job contracts. A reactive firing cause is preserved by T4 and T5 in the mail and entire accepted turn and by T3 and T8 in spawn and job outcomes. A later authenticated person input can start a separate causal chain.

**Dynamic runs.** The runner can choose its next step from recorded outputs or an approval answer. An insert proposal carries the expected run revision, parent, dependencies, stable step key and frozen template/input bounds. Validate it in the committer before it becomes runnable. Reject cycles, unknown dependencies, replayed conflicting keys and changes that widen trust, capabilities or the run budget. Pause at the next dispatch boundary and keep in-flight attempts visible. Resume by reading the saved graph, cursor and attempt outcomes. Unknown external effects need reconciliation before retry. A workflow can request non-secret input mid-run as a revision-bound question in the existing approval inbox. Commit the accepted answer and the next runnable state together. Decline, cancel and timeout follow the run's explicit policy. The tree and scoped log readers use native job IDs and cursors. See T18 to T21.

**Cloud jobs through vendor CLIs.** At M5, `seam-team` owns intent, reservations, reconciliation and collection. `seam-guest` owns the vendor adapters. Before reserving or launching cloud work, verify origin, a clean isolated checkout of the requested branch at its pushed SHA, the tested binary and provider binding, and the chosen environment where applicable. Persist owner, provider/version, repo, branch, base, result contract and remote handle as it becomes known. Each submission needs a fresh reservation and outward-action authorization in [17](17-safety.md). A lost acknowledgement stays unknown until the recorded handle can be reconciled. Detach and local timeout end the local wait, with remote work possibly still running.

| Provider | Launch and result contract |
|---|---|
| Codex | Qualify `codex exec --cloud --json` and its cloud thread/message IDs, events and recovery. The studied source retires `codex cloud exec/status/diff`. Equivalent branch/base pinning and recoverable aggregate patch export are unverified. Prove both with a pinned binary before claiming parity. A legacy task adapter applies only to an exact qualified release with a working backend. Verify patch base, retain raw patches and conflict diagnostics, and materialize one reviewed result ref in an isolated worktree, with `tmc/cloud/<job>` preserved for compatibility. |
| Claude | Run the qualified `claude --cloud` path in a PTY. Check the actual checked-out branch name and HEAD immediately before launch, including branch overrides. Retain the session URL and request a unique pushed result branch `claude/tmc-<job>`, with final answer in the final commit message even for no edits. Fetch and pin the result SHA, verify ancestry from the saved base, then install one reviewed local result ref under the same compatibility naming. Track completion and branch collection separately. |

Keep the operator's checkout untouched. Unknown CLI shapes fail before submission. If the modern Codex result fails the base or artefact proof, leave the M5 Codex parity row open and bring the verified contract back to the owner. [Cloud CLI and result study](../research/providers-and-logins.md#4-cloud-agents-through-other-clis)

**Workflow file compatibility.** Parse existing YAML/JSON and keep project → user → bundled discovery, explicit path, string/JSON inputs and defaults, named agents, needs, when, foreach/item/index, bounded loops/until/on_exhausted, per-step timeout, fail/continue/retry, schemas and Markdown/JSON outputs. Keep scoped template references, limits, trust for project definitions, prohibition on templated privilege fields, protected branch checks, isolated write work and downstream review/explicit root override. Freeze the effective spec and input before running. Lazily start each stateful worker once, correlate its answers by step/iteration/attempt, pause the active-work clock for approval, issue one starter summary and resume only unfinished work. The format stays unchanged. Server-owned attempts, durable cancellation, subscription cursors and replay replace runner PIDs and mailbox polling. Keep artifact paths or export equivalent files for callers. Fixtures are the five files under `../workflows/`, `../src/core/{workflow-schema,template,workflow,workflow-agents}.ts` and `../test/{template,workflow-schema,e2e-workflow}.spec.ts`.

**Shipped role profiles (M3a).** Capabilities and seats determine authority. One session can be the controller and its only team’s lead. T2 resolves these seven shipped profile definitions. Run their scenarios on the fake provider and in the real-model M3 rehearsal. [Roadmap](../04-roadmap.md#m3a--native-teams-boards-artifacts-and-worktrees).

| Profile | Responsibility | Acceptance scenario |
|---|---|---|
| `controller` | The one top session owns the person’s intent across several teams, sets priorities and answers approvals within its grant. | Two teams each have a worker named “review” and request conflicting use of one budget and a protected action. Preserve the person’s priority, scope the answer to the right team and send the fresh-human action to the person. |
| `lead` | Owns one team’s outcome, assignments, integration and report to the controller. | A worker exits mid-task and a sibling reports a competing result. Reassign the unfinished work, verify integration and return one team result to the controller. |
| `sub-lead` | Leads a subtree while remaining accountable to its parent. | One grandchild reports early and another twice after reconnect. Send one complete roll-up and route a direct question to its original requester. |
| `planner` | Produces a scoped plan, dependencies and acceptance criteria under a read-only grant. | Given two edits sharing a generated file, order their dependency, name how to test it and leave the repository untouched. |
| `reviewer` | Independently checks a candidate and records evidence under its review grant. | Detect a planted defect without an author hint, cite the failing case, and return the finding without approving its own fix. |
| `worker` | Claims and completes assigned work within its workspace and scope. | Two workers contend for one task. Only its claimant edits, commits in its assigned worktree when enabled and reports the result against that task. At M3 use a distinct working folder. |
| `subagent` | A bounded one-shot child returns a result to its requester and releases its reservation. | Return the requested schema once even after its caller reconnects, leave the parent’s mail unread and release the slot without creating a persistent team seat. |

**Person-facing actions.** `/team` selects the team, `/agents` opens its roster, `/spawn` resolves a profile and placement, `/tasks` opens the board of [31](31-work-and-context.md) (tickets, review, the board thread), `/mail` shows agent-to-agent mail, `/inbox` shows the **approval inbox** of pending approvals and questions, `/run` selects a workflow, and `/jobs` opens the job list. **Needs you** is the person’s broader attention list, including failures and blocked work. It can link to an approval without consuming mail. The `/overview` action opens the selected node, team, pane or thread and previews it. The `/layout` preview uses rules from 26. Default team layout puts the lead on the left, workers in a grid, sub-leads in their own tabs and short helpers in floats; a pending human action enlarges its pane and a small pane offers zoom. Both clients use 26’s configurable layout and action model. Host registration via `host add` is distinct from `seam node add user@host`, the SSH bootstrap in `/connect`. [Interaction design](26-interaction-design.md), [attention views](23-interface-and-observability.md).

**Interface parity.** In the rows below M3 is M3a, since the split of M3 on 2026-12-07 ([04](../04-roadmap.md)). The 98 rows follow the [0.2.0 checklist](../research/tmc-today.md#3-what-we-must-keep). Each lists its canonical CLI, wire method, built-in tool, state and accountable area/package with its delivery milestone. Legacy aliases include `profiles` for `profile`, `skills` for `skill`, and `job` for `jobs`. Bare `profile` and `skill` default to `list`. Alias resolution precedes dispatch. Internal callbacks are host-only. Unless qualified, T packages belong to 18. M3 operations gain the 0.2.0 guest MCP facade at M4. Cross-node versions of local operations qualify at M5 for peers and M7 for SSH-only hosts. Each parity row in `docs/parity.md` requires a deterministic test and a dated, pinned live result wherever it claims external CLI behavior.

| 0.2.0 CLI or option | New command | Protocol method | Agent tool | State read or changed | Owner / milestone |
|---|---|---|---|---|---|
| `team create` | `team create` | `team/create` | `team_create` | Team, lead seat, default surface | T1 · M3 |
| `team ls`, `team list` | `team list` | `team/list` | `team_list` | visible tree index | T1 · M3 |
| `team name` | `team name` | `team/name` | `team_name` | window/session alias | T3 · M3 |
| `team seat` | `team seat` | `team/seat` | `team_seat` | principal and lead bindings | T1 · M3 |
| `team use` | `team use` | `team/select` | `team_select` | caller’s active TeamId | T1 · M3 |
| `team status`, `status` | `team status` | `team/status` | `team_status` | roster, nested turns, unread mail and tasks | T1/T6 · M3 |
| `team focus` | `team focus` | `view/focus` | `view_focus` | caller’s view of team window | T3 · M3 |
| `team refresh` | `team refresh` | `team/refresh` | `team_refresh` | seat recovery, stale guest connections, refresh result | T3 · M3 |
| `team shutdown`, `team rm` | `team shutdown` | `team/shutdown` | `team_shutdown` | subtree, owned executors/views, retained branches, archive | T3 · M3 |
| `spawn` | `spawn` | `team/spawn` | `agent_spawn` | membership, effective spec, epoch, thread/guest, optional pane | T3 · M3 |
| `respawn` | `respawn` | `agent/respawn` | `agent_respawn` | new epoch, retained or fresh conversation, optional profile refresh | T3 · M3 |
| `read` | `read` | `agent/read` | `agent_read` | final item, guest grid or scrollback range | T3 · M3 |
| `interrupt` | `interrupt` | `agent/interrupt` | `agent_interrupt` | current turn cancellation request | T3 · M3 |
| `kill` | `kill` | `agent/kill` | `agent_kill` | executor stopped, optional descendants, retained history | T3 · M3 |
| `remove` | `remove` | `agent/remove` | `agent_remove` | stopped member tombstone | T3 · M3 |
| `focus` | `focus` | `view/focus` | `view_focus` | caller’s pane selection/zoom | T3 · M3 |
| `dock` | `dock` | `window/unfloat` | `pane_place` | tiled layout membership | T3 · M3 |
| `float` | `float` | `window/float` | `pane_place` | float slot, geometry and keep flag | T3 · M3 |
| `send`, `msg send --to` | `msg send` | `mail/send` | `msg_send`, `agent_send` | envelope, per-recipient delivery and steer intent | T4 · M3 |
| `msg inbox` | `msg inbox` | `mail/inbox` | `msg_inbox` | selected or peeked recipient receipts | T4 · M3 |
| `msg history` | `msg history` | `mail/history` | `mail_history` | read/unread history cursor | T4 · M3 |
| `wait` | `wait` | `wait/start` | `agent_wait` | predicate, sender set, timeout, inbox take/peek | T5 · M3 |
| `deliver` | `deliver` | `mail/dispatch` | host only, agent_wait observes | durable dispatch intent or guest-ready deadline | T4 · M3, 19/G2 · M4 |
| `redeliver` | `redeliver` | `mail/redeliver` | `agent_redeliver` | unresolved receipt, guest evidence and epoch | T4 · M3, 19/G2 · M4 |
| `task add` | `task add` | `task/add` | `task_add` | task, reservations, assignment mail | T6 · M3 |
| `task list`, `task ls` | `task list` | `task/list` | `task_list` | team board filtered by owner/state | T6 · M3 |
| `task show` | `task show` | `task/read` | `task_read` | task body, plan and notes | T6 · M3 |
| `task claim` | `task claim` | `task/claim` | `task_claim` | expected task revision, owner, satisfied deps | T6 · M3 |
| `task update` | `task update` | `task/update` | `task_update` | status, notes, dependencies, result and creator notice | T6 · M3 |
| `task done` | `task done` | `task/update` | `task_update` | terminal result and released assignments | T6 · M3 |
| `delegate` | `delegate` | `job/start` | `delegate` | job spec, execution intent or provider handle, output/schema | T8 · M3, T17a/b cloud · M5 |
| `swarm` | `swarm` | `job/swarm` | `swarm` | group, jobs, concurrency and order | T8 · M3, T17a/b cloud · M5 |
| `jobs`, `jobs list`, `jobs ls` | `jobs list` | `job/list` | `job_list` | job index and provider links | T8 · M3, T17a/b cloud · M5 |
| `jobs show` | `jobs show` | `job/read` | `job_status` | status, results, usage and errors | T8 · M3, T17a/b cloud · M5 |
| `jobs wait` | `jobs wait` | `job/wait` | `job_status` | watched IDs, deadline and terminal results | T8 · M3, T17a/b cloud · M5 |
| `jobs log` | `jobs log` | `job/log` | `job_log` | log cursor, raw/decoded output | T8 · M3, T17a/b cloud · M5 |
| `jobs board` | `jobs board` | `job/board` | `job_board` | group progress and selected view | T8 · M3, T17a/b cloud · M5 |
| `jobs run` | `jobs run` | `job/dispatch` | host only, job_status observes | durable runnable job intents | T8 · M3, T17a/b cloud · M5 |
| — | `workflows list` | `workflow/list` | `workflows_list` | workflow discovery and definitions | T9/T10 · M4 |
| `run <workflow-or-file>` | `run <workflow-or-file>` | `workflow/start` | `workflow_run` | frozen spec, inputs, trust, run and starter | T9/T10 · M4 |
| `runs`, `runs list`, `runs ls`, `run list` | `runs list` | `workflow/runs` | `workflow_runs` | run index | T10 · M4 |
| `runs show`, `runs status`, `run status` | `runs show` | `workflow/status` | `workflow_status` | step attempts, summary and artifacts | T10 · M4 |
| `runs watch`, `run watch` | `runs watch` | `workflow/watch` | `workflow_watch` | board snapshot and subscription cursor | T10 · M4 |
| `runs cancel`, `run cancel` | `runs cancel` | `workflow/cancel` | `workflow_cancel` | cancellation scope and owned workers | T10 · M4 |
| `run resume` | `run resume` | `workflow/resume` | `workflow_resume` | unfinished attempts and saved outputs | T10 · M4 |
| `run _exec` | `run _exec` | `workflow/dispatch` | host only, workflow_status observes | unfinished run intents | T10 · M4 |
| `host`, `host ls`, `host list` | `host list` | `host/list` | `host_check` | registered aliases, transport and mode | T15b · M5/M7 |
| `host add` | `host add` (register target) | `host/add` | `host_add` | known target, desired transport, capability record | T15b · M5/M7 |
| `host rm`, `host remove` | `host rm` | `host/remove` | `host_remove` | alias and drift baseline | T15b · M5/M7 |
| `host check` | `host check` | `host/check` | `host_check` | peer readiness, config and tool comparisons | T15b · M5/M7 |
| `host onboard` | `host onboard` | `host/onboard` | `host_check` | prerequisites, missing credentials, optional project transfer | T15b · M5/M7 |
| `host drift` | `host drift` | `host/drift` | `host_drift` | versions, provenance, accepted differences and fixes | T15c · M5/M7 |
| `host sync` | `host sync` | `host/sync` | `host_sync` | verified config/artifact manifests and optional CLI alignment | T15c · M5/M7 |
| `host push` | `host push` | `host/push` | `host_push` | project ref, bundle/transfer receipt and remote workspace | T15c · M5/M7 |
| `host pull` | `host pull` | `host/pull` | `host_pull` | remote ref and local destination ref | T15c · M5/M7 |
| `host attach` | `host attach` | `host/attach` | `host_attach` | attach ticket for target session | T15a/21 · M5/M7 |
| `--host HOST COMMAND` | `--host HOST COMMAND` | `host/route` | `host_route` | target address, scoped principal, child request ID | T15a/21 · M5/M7 |
| `host facts` | `host facts` | `host/facts` | `host_facts` | capability and resource snapshots | T13 local · M4, T15b remote · M5/M7 |
| `host pane` | `host pane` | `guest/open` | host only, agent_spawn requests placement | guest execution lease on SSH host | T15b M5 · 19/G14 SSH-only M7 |
| `remote-lead` | `remote-lead` | `host/leadLauncher` | `host_lead_launcher` | scoped launcher description and target node | T15a/21 · M5/M7 |
| `profiles` | `profile list` | `profile/list` | `profiles_list` | profile sources and availability | T2 · M3, T14a catalogue · M4 |
| `profiles show` | `profile show` | `profile/read` | `profile_read` | selected spec and provenance | T2 · M3, T14a catalogue · M4 |
| `profiles create` | `profile create` | `profile/create` | `profile_create` | validated user profile, preview or new revision | T14a · M4 |
| `skills`, `skills list` | `skill list` | `skill/list` | `skill_list` | catalogues, cached pins, groups and named MCP servers | T14a · M4 |
| `skills show` | `skill show` | `skill/read` | `skill_read` | source, revision or group/server definition | T14a · M4 |
| `skills fetch` | `skill fetch` | `skill/fetch` | `skill_fetch` | pinned content in artifact cache | T14a · M4 |
| `skills add` | `skill add` | `skill/add` | `skill_add` | user catalogue and resolved revision | T14a · M4 |
| `skills update` | `skill update` | `skill/update` | `skill_update` | pin diff and reviewed new revision | T14a · M4 |
| `skills remove` | `skill remove` | `skill/remove` | `skill_remove` | user override/cache, restored shipped pin if applicable | T14a · M4 |
| Agent/job spec flags, `--spec-json`, `--strict` | `spawn/delegate/swarm --spec-json / --strict` | `team/spawn`, `job/start`, `job/swarm` | `agent_spawn`, `delegate`, `swarm` | resolved spec and provenance, per-host unsupported fields | T2/T8 · M3, 19/G3 · M4 |
| `--permissions`, `--lead-mode` | `--permissions / --lead-mode` | `team/spawn`, `job/start`, `job/swarm` | `agent_spawn`, `delegate`, `swarm` | inherited mode and effective capability set | T2/T7 · M3, 17/F8 · M4 |
| `--allow-tools`, `--deny-tools`, profile/spec rules | `--allow-tools / --deny-tools` | `team/spawn`, `job/start`, `job/swarm` | `agent_spawn`, `delegate`, `swarm` | normalized allow/ask/deny and ancestor ceiling | T2/T7 · M3, 17/F8 · M4 |
| `trust` | `trust` | `workspace/trust` | `workspace_trust` | human-authorized workspace/guest trust record | 16/C2 · M2, 19 · M4 |
| `spawn --worktree auto\|BRANCH` | `spawn --worktree` | `team/spawn` | `agent_spawn` | workspace lease, repo-relative cwd, branch/base and setup links | T11 · M4 |
| — | `worktree commit` | `worktree/commit` | `worktree_commit` | verified owner/branch, git tree, commit or clean result | T11 · M4 |
| `approve` | `approve` | `approval/read`, `approval/respond` | `agent_approve` | authority, exact scope, expected request revision and decision | 17/F5 · M2, T7 · M3, 19 · M4 |
| `spawn --observer`, `observe` | `spawn --observer / observe` | `team/spawn`, `observer/read` | `agent_spawn`, `observer_read` | filter, digest, cursor and snooze | T5 · M3 |
| `watch` | `watch` | `team/watch` | `team_watch` | roster snapshot, subscription and dashboard view | T1/23/V4 · M3 |
| `menu` | `menu` | `view/actions` | `view_actions` | actions permitted for caller and selected target | T14b · M4 |
| `menu act interrupt` | `menu act interrupt` | `agent/interrupt` | `agent_interrupt` | selected membership and turn | T14b · M4 |
| `menu act kill` | `menu act kill` | `agent/kill` | `agent_kill` | selected executor and cascade choice | T14b · M4 |
| `menu act respawn` | `menu act respawn` | `agent/respawn` | `agent_respawn` | selected roster and new epoch | T14b · M4 |
| `menu act dock` | `menu act dock` | `window/unfloat` | `pane_place` | target view to tiled layout | T14b · M4 |
| `menu act float` | `menu act float` | `window/float` | `pane_place` | target view to float slot | T14b · M4 |
| `menu act send` | `menu act send` | `mail/send` | `msg_send` | authorized operator draft, recipient and envelope | T14b · M4 |
| `survey` | `survey` | `team/survey` | `survey` | seat, capabilities, capacity, profiles, pane count and advice | T13 · M4 |
| `resources` | `resources` | `resource/report` | `resources` | local/remote samples, freshness, attribution, placement | T13 · M4 |
| `settings` | `settings` | `settings/open` | `settings_open` | authenticated editor view or expiring loopback browser URL, config and host/profile revisions | T14b · M4 |
| `leftovers` | `leftovers` | `cleanup/inspect` | `leftovers` | ownership evidence, idle records/processes/worktrees and suggested action | T14c · M4 |
| `leftovers --prune DAYS` | `leftovers --prune DAYS` | `cleanup/prune` | `cleanup_prune` | expired archived teams and terminal job records | T14c · M4 |
| `doctor` | `doctor` | `node/doctor` | `node_doctor` | runtime, endpoints, OS capabilities, models, vault and setup report | T13 · M4 |
| `doctor --repo DIR` | `doctor --repo DIR` | `workspace/inspect` | `workspace_inspect` | discovered project/guest settings and trust | T13 · M4 |
| `tmux setup` | `tmux setup` | `setup/terminal` | `setup_terminal` | effective preferences and diff, optional legacy tmux config block | T14c · M4 |
| `hook HARNESS EVENT` | `hook HARNESS EVENT` | `guest/report` | host only, agent_read observes | scoped guest event, delivery evidence and continuation | 19/G2–G4 · M4 |
| `mcp` | `mcp` | `bridge/open` | host only, tools exposed by area 29 | transport session and authenticated principal | `29/MC2`, `29/MC3`, `19/G3` · M4 |
| `call TOOL` | `call TOOL` | `tool/call` | authorized named tool | target method, principal and idempotency record | T12/19/G3 · M4 |
| `help`, `--help`, `-h`, no command, `COMMAND --help` | `help / COMMAND --help` | `schema/help` | `help` | generated command and method descriptions | 03/X2, 10/P1 · M0, T12 compat · M4 |
| `version`, `--version`, `-V` | `version` | `node/version` | `node_version` | binary version, executable root and protocol version | 03/X2, 10/P1 · M0, T12 compat · M4 |

**Additional native operations and notifications.**

| Command | Protocol | Agent tool | State and guarantee |
|---|---|---|---|
| `spawn --fork THREAD@ITEM` | `agent/fork` | `agent_fork` | Fork at a committed item, copy permitted context references, cut a fresh capability set. Record lineage separately from membership. Exclude credentials, pending approvals, live processes and private items outside the new principal’s scope. |
| `spawn --no-pane`, `agent view` | `team/spawn`, `agent/view` | `agent_spawn`, `agent_view` | Native thread starts with zero surfaces. Show or close a view later without affecting execution. Legacy spawn aliases select a visible pane by default. |
| `agent items --follow` | `thread/attach` | `agent_subscribe` | Authorize subtree, filter by item kind, redact protected fields before publication. Deliver snapshot and cursor, then events. A wake subscription consumes its own cursor and suppresses feedback loops. |
| `budget show/set` | `budget/read`, `budget/allocate` | `budget_read`, `budget_allocate` | Read accessible ledger or transfer unreserved capacity to a child. Log reservation, settlement, cancellation and estimate quality. |
| `agent move --on NODE` (M8) | `agent/move` | `agent_move` | After confirmed source quiescence the home node fences the old execution epoch, commits the target and redirects views/mail. Return `Busy`, `Unsupported` or a durable move ID. |
| `settings get/set`, `profile remove`, `cleanup apply` | `settings/read`, `settings/update`, `profile/remove`, `cleanup/apply` | `settings_read`, `settings_update`, `profile_remove`, `cleanup_apply` | Permissioned administration. Show diff and conflicts. Revalidate ownership and git state before applying a recorded cleanup finding. |
| `journal open`, `team route`, `team autowake` | `journal/read`, `team/route`, `team/wakePolicy` | `journal_read`, `team_route`, `team_wake_policy` | Opt-in Markdown journal/shared notes, peer-routing and lead-wake preferences. A Claude lead’s /team panel, status line and tool-call routing are mapped in 19. |

Authorized `x/event` streams from 10 carry typed changes including `team/changed`, `agent/placed`, `agent/stateChanged`, `mail/queued`, `mail/accepted`, `mail/reported`, `task/changed`, `approval/requested`, `approval/resolved`, `budget/changed`, `job/changed`, `workflow/stepChanged`, `workflow/completed`, `observer/ready`, `resource/sampled` and `agent/moved` as event payload kinds. Wait subscribes from a cursor and evaluates against the same snapshot, with an explicit terminal result for a gone sender. The committer publishes durable transitions after sync. The node map uses only `mesh/map/attach` and `mesh/map/event` with `mesh/map/resync` for a stale cursor. A facade such as `host/route` resolves the effective principal and applies the destination method’s authorization. Generated help/version can be answered locally for an offline binary. Bare Rust `seam` launches or attaches per 01. See the narrow CLI compatibility exception in [25](25-migration.md).

## Better because the layers are one

The native executor records the input item that consumed each accepted message. A delayed terminal redraw cannot wake a native lead twice. Clients can follow only a child’s errors or approvals and open its thread on demand. Worktree leases and budget reservations have explicit owners and lifetimes. Event-driven dispatch replaces the native delivery sweeper, tmux targeting, config surgery, composer scraping and hidden response markers. People still see the guest’s actual screen and the evidence behind weaker acknowledgements. See [19](19-guest-agents.md).

## Work packages

M3a delivers T1–T8. M4 delivers workflow files, their durable runner and worktrees (T9–T11), then compatibility, survey, resources, cleanup and settings (T12–T14c). M5 delivers remote teams (T15a–T15c) and both cloud providers (T17a/T17b). M7 qualifies SSH-only hosts and guests with integrated SSH. T16 and automatic host placement are post-v1 (M8). T1 starts against shared IDs and an injected commit/replay port. Neighboring tracks can use fakes before integration.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| T1 | Team creation, membership, reducers and scoped lookup. | proto, team, node | 10 IDs, 11 committer | Replay two members and reject conflicting aliases in one batch. A retry after sync-before-reply recovers the original result. |
| T2 | Profile resolution and limits on tree mutations. | team, safety | T1, 16–17 | Fixture preserves argv repeats, detects path widening and caps simultaneous last-slot spawns. |
| T3 | Lifecycle and local placement port, reusing 12’s layouts and 14’s thread/fork. | team, node, mux | T2, 12, 14 | Create/respawn/interrupt/kill/remove, fork at an item, then attach two views to a hidden worker and close both while it runs. |
| T4 | Local mail proposals, receipts and ordinary/urgent queues. | team, agent, node | T3, 11/S2d | Crash on either side of local input acceptance and of the turn-end/report/wake commit. One accepted native input and each due report/wake survive. A child dying without a final yields an attributed failure or unknown. Guest PTY cases run again at M4. |
| T5 | Wait, requester routes, nested roll-up, lead wake and scoped observers. | team, node | T4 | Race wake claim, inbox take and human submission. Exactly one native wake runs, the draft survives and late observers resume from a cursor. Guest timeout after vendor acceptance yields unknown pending reconciliation. |
| T6 | Board and assignment notifications on the board's claim and state storage (`31/A1` owns it; `31/B1` adapts the legacy calls and amends this row). The tasks it keeps are the board's tickets, and `task done` follows the board's `agents_close`. | team, node | T4, `31/A1` | Two competing claims have one winner. A done dependency releases the reserved owner once; a cancelled one does not, and the dependent stays blocked until the edge is removed. |
| T7 | Scoped approval router and tree budget allocation. | team, safety, node | T2, T5, 17/F5 and F9 | Race two answers in one commit batch, revoke an answering grant, and change the operation after approval. Only one still-authorized matching operation may resume. Concurrent reservations fit the subtree after restart. |
| T8 | Headless jobs, swarms and views. | team, node | T4, T7, 14 | Cancel a partly started swarm. Temporary disconnect, invalid structured output and one failed job each get their own result. |
| T9 | YAML/JSON discovery, templates, validation and trust. | team | T2, 16 | Load all five shipped flows and produce 0.2.0’s outcomes for the schema/template corpus, including rejected references and scope escalation. |
| T10 | Durable workflow steps, loops, attempts and outputs. | team, store | T8, T9 | Kill and restart during foreach/loop. Completed steps persist, one starter summary is filed and artifact export matches the fixture. |
| T11 | Worktree isolation, repo-relative cwd, review, resume and cancellation. | team, node, sys | T3, T10, 17 | Run a write–review workflow, interrupt its runner, recover its branch and reject an unreviewed protected-ref write. |
| T12 | Generate CLI, tool and compatibility dispatch for the installed feature set. | seam, team, node, guest | T1–T11, `29/MC3` | Generate the parity table from a manifest. Exercise each operation through each applicable frontend with the expected principal. |
| T13 | Survey, resource/load snapshots and 11’s doctor integration. | team, node, sys | T3, 17 | The survey labels stale or insufficient samples, and selecting an ineligible target fails before spawn. Doctor explains unavailable runtime, vendor and project capabilities. |
| T14a | Profile and skill catalogue administration over 16’s config loader. | team, node, seam | T2, 16 | Removing a pin override restores the shipped entry. Profile preview preserves provenance and flags unavailable models. |
| T14b | Settings editor compatibility, view actions and Markdown journal. | team, node, seam | T12, T14a | Settings rejects a stale revision, a detached browser URL expires and each accepted message appears once in its selected journal. |
| T14c | Owned-resource findings, cleanup and external terminal setup compatibility. | team, node, seam | T11, T13 | Prune preserves dirty/ahead trees and active jobs. The standalone Rust tmux-config compatibility utility previews and reverses only its own marked block. |
| T15a | Route remote-team and peer worker operations with deduplicated outbox. | node, team, net | T4, T13, 20 | Kill the receiver after commit before reply, then restart the sender. Replayed receipts yield one spawn/report per recipient. Late epochs and expired retry horizons cannot trigger fresh work. |
| T15b | SSH-only host operations, install-version inventory and setup checks. | node, team, ssh | T15a, 21 | Onboard a plain SSH host and identify its login and install-method gaps. Ambiguous installer provenance requires an operator decision. |
| T15c | Project and artifact transfers, host sync and drift. | node, team | T15b | Round-trip a committed branch, carry pinned profile artifacts, retain destination edits and detect an accepted host-specific version difference. |
| T16 | M8 idle native move with effect fencing. | team, node, sys | T11, T15a/T15c | Partition before and after placement commit, restore an old home and leave a child writing. Target stays inactive until old writers are confirmed stopped and the new epoch is authoritative. Duplicate stale sends are refused. |
| T17a | Qualify Codex Cloud threads: CLI version, branch/base, recoverable artefact and unknown outcome. | team, guest, node | T8, T11, `17/F3`, `17/F6`, `17/F7`, `17/F8` | A dated live run of a pinned `codex exec --cloud` produces a known thread/message handle and the recoverable result from the requested pushed SHA. Restart reconciles the known handle without resubmitting. Fixtures cover unknown CLI, credentials, reply loss, no patch, wrong base, conflict and duplicate collection. The original checkout stays untouched. |
| T17b | Qualify Claude cloud PTY launch, session URL and pushed result branch. | guest, team, node | T8, T11, `17/F3`, `17/F6`, `17/F7`, `17/F8` | A dated live session verifies the actual requested branch and SHA before launch, then yields its URL and a reviewed result branch descended from that base. A wrong checkout fails before submit. Delayed or changed refs, timeout, lost response and duplicate collection have distinct evidence; the original checkout stays untouched. |
| T18 | Durable runtime step choice and insertion under the frozen workflow bounds | team, store | T10, `11/S2`, `17/F3` | A fixture inserts a new step absent from the frozen graph, depending on a step that is still running. Kill after committing the insertion and before the dependency completes. The recovered run dispatches the inserted step exactly once after that dependency settles. A cycle, stale revision, conflicting key and widened grant each launch nothing. |
| T19 | Pause and resume a run with durable attempt state | team, store | T18 | Pause while one step is active and another becomes ready. A restart leaves the run paused and the ready step unstarted. Resume schedules it once and requires reconciliation for any unknown effect. |
| T20 | Mid-run input through the approval inbox | team, safety, node | T18, `17/F5` | Stop at the question, restart, and race a valid answer against a stale or ungranted one. Exactly the valid answer selects the next step once. Exercise decline, cancellation and timeout with no unintended work. |
| T21 | Scoped job-tree and log reads | team, node | T8, T18, `10/P4`, `17/F3` | Reattach between a parent and child update. Their IDs and log cursors resolve to the same tree and ordered output. A different principal cannot list the child or fetch its log. |

## Tests

Port task, ceiling, nested team, roll-up, workflow, approval, resource and cleanup cases from `../test/{issues,ceiling,e2e-nested,rollup,e2e-workflow,approve,resources,leftovers}.spec.ts`. Compare all 98 row mappings plus all 36 guest MCP registrations against the compatibility manifest. Test wrong-team aliases, stale epochs, interrupted turns without a final answer, concurrent approval/claims, replay at every outbound intent, worktree cleanup and cross-node reconnect. Knowledge tests exercise the six lead skills with a fake model and explicit resource fixtures.

Measure median local turn-end → idle-lead scheduling on the fixed host. Target <5 ms excluding journal sync. Report sync and the complete durable end-to-end latency separately. Add no periodic idle wakeups and hold native idle worker overhead under 1 MB beyond transcript. Sample resources on change/request or during active workloads and subscriptions. Hour/day summaries report coverage and gaps. Run CPU/RSS and float/view churn benchmarks on the fixed host in [02](../02-repo-and-toolchain.md#performance-budgets).

## Documentation

Write `docs/guides/leading-a-team.md`, `docs/guides/workflows.md` and `docs/reference/orchestration.md`. Cover team lifecycle, mail and delivery receipts, task assignment, jobs/cloud, YAML workflows, profiles, observers, approvals, distributed placement and recovery. Generate CLI/MCP/method reference from the operation manifest. Ship searchable `start`, `agent-teams`, `delegate`, `team-workflows`, `agent-profiles` and `setup` knowledge with command help, including when to use a peer handoff, a bounded swarm, a worktree or a human decision. Put the five staffing choices and one-proposal intake in start, dependency/placement/recovery in agent-teams, one-shot/schema/cloud choices in delegate, handoffs and review gates in team-workflows, spec provenance and pins in agent-profiles, and device/login/drift checks in setup. Use the examples and recovery cases in [tmc today](../research/tmc-today.md#skills-as-built-in-behaviour-and-documentation).

## Risks and open questions

- **Moving uncommitted work.** File metadata, ignored dependencies and machine-local credentials can make a byte-identical checkout unusable. Spike dirty/nested checkouts plus a target missing a dependency. Keep the old worker fenced and resumable until transfer is verified.
- **Hard provider budgets.** Output bounds, missing price data and unreported guest usage limit guarantees. Measure reservations versus actuals for two native providers and an unmetered guest, then settle when a profile must refuse the assignment.
- **Cross-object latency.** Grouping writes without weakening acknowledgement durability may be necessary to keep wake latency low. Kill the node at every fsync boundary and measure tail latency on the fixed host.

## Review notes

- Accepted both reviews. M3 covers local native orchestration, and the automatic layout in 26 only places views. Automatic host selection and idle-worker moves begin after v1.
