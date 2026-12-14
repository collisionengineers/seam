# 33 · Missions and evidence

A person can give a lead an outcome, say what would establish it and leave the team running. On return they can tell which version was checked, what failed, what the team spent and what they can safely do next. A **mission** is that optional agreement on an ordinary workflow run. A ticket can be done while the agreement remains unmet.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Adopt a goal and check a subject independently at M3a. Run it, change direction and recover without the original chat at M4. Verify remote work at M5, act from Windows at M6 and compare candidates at M7 | Coordinate partial delivery across two repositories and two homes at M8 | Required stages on ordinary boards, a second scheduler or proof store, a worker judging its own success, automatic merge, inherited approval or standing permission to publish |

## Design

### Start with the decision a person needs to make

Suppose two workers change a document exporter and its reader. Both branches pass their unit tests. The person asked for an old document to survive an export and a fresh import with its annotations intact. The approved check opens the result in a clean reader and compares annotation identities and positions to an independently held fixture. An empty export with a successful exit fails. A changed fixture invalidates the round trip. A separately checked keyboard shortcut can remain verified if its inputs are known to be independent.

The [Scafforge core study](../research/scafforge-astra.md#1-the-person-or-model-trying-to-finish-could-change-what-counted-as-evidence) found that a different subcommand could satisfy a check for the same executable, and that an interrupted run could reuse a completed prefix after its inputs changed. The [mcode runtime study](../research/mcode-astra.md#harness-scheduling-and-proof-of-work) separates a mission in memory from the process actually carrying out the work. Both failures are observable in the exporter example. Test the restored document even after a restart.

### One owner for each fact

| Fact | Authority and what this area adds |
|---|---|
| Goal | The run home stores an immutable, attributed scope revision. `33/M1` can prepare and adopt it before a run exists. It contains no execution cursor. |
| Execution | [18](18-orchestration.md) owns the frozen workflow, run, steps, attempts, stop and resume, leases, output references and budget reservations. `33/M8` binds a scope revision to that run. `33/M11` exercises recovery through its existing paths. |
| Evidence | [14/A13](14-agent-core.md) and the broker record execution. An independent observer contributes a typed result to that same attempt in [11](11-node-and-store.md). `33/M5` derives the current answer by replay. Rebuilding the projection loses no authority. |
| Review and decisions | [27/K4](27-agent-collaboration.md#code-hand-over) owns the sealed round. [17/F5](17-safety.md#approvals) owns approvals. [31](31-work-and-context.md) owns board claims, questions, posts and badges. Their IDs and revisions appear on the run. |
| Release | The outcome covers the adopted subject only. [36/Q20](36-qualification-release-support.md) decides version 1. Publishing remains the owner's action. |

Use `seam-proto` for schemas, `seam-team` for the run mapping and evaluation, `seam-node` for coordination and `seam-store` for the journal and disposable projections. File and process operations go through the broker and `seam-sys`. A project may supply trusted data describing a workflow. It never installs its own scheduler, evaluator or grant store.

### Scope, adoption and admission

A proposal names its owner, reader scope, objective, explicit non-goals, inputs, unresolved decisions and finite limits on attempts, fan-out, elapsed work and spend. Each required outcome has a stable ID, a subject selector, its check or human judgment, required observations, inputs and any approved applicability condition. File-free work can name a committed object revision and a reader-visible consequence. A multi-repository request can be described in M3a. It cannot claim coordinated delivery until M30.

1. Show the proposal, missing prerequisites, exact criteria, expected effects and upper bounds. Reject duplicate IDs, unknown references and unbounded retries. The person can revise or decline. A question answer supplies data. Adoption is a separate F5 decision on the exact revision and authenticated principal.
2. In M3a, use a standalone check on a pinned subject, including the baseline in `16/C19`. Display the result through `31/A11` when a ticket exists. No workflow-file runner is needed for this check.
3. From M4, bind the adoption to `workflow/start`. Freeze the effective spec and map each required outcome to at least one check or decision with an eligible producer. Show the ordered work and cost ceiling before dispatch. A stable start key and the committed binding prevent an acknowledged run from being launched twice. After key retention expires, read the binding before any new start.
4. Use `18/T18` for insertion under the same frozen bounds. A rerun, split or replacement may change who does the work. It cannot remove an obligation, expand an effective grant or replenish the budget. Repeated failed variations consume the same recovery allowance. An approval wait or a quiet build consumes no retry.

**Can it finish?** At admission and whenever a wait changes, inspect the bounded set of dependencies across steps, ticket claims, approval routes, deferred checks, occupied slots and running producers. Include who can release each resource. Start from completed prerequisites, runnable work, live external wakes with a deadline and reachable decision makers. Propagate reachability until stable. An all-of wait needs every predecessor. A genuine alternative needs one permitted route. Reject a closed cycle with no exit, including a check waiting for the slot its own parent retains. A viable alternative must survive the same capacity and grant checks at dispatch.

Recheck the affected revisions at commit. If progress becomes impossible after dispatch, pause the affected work, release unused reservations and offer an authorized action such as supplying an SDK or replacing an interrupted reviewer. Show a scoped blocked reason when the caller lacks authority. Wait for the recorded change or deadline. A graph too large to validate stops with the exceeded limit and a request to narrow the plan.

### What a check establishes

Before the candidate can change the criterion, pin the trusted base, executable and scripts, argument boundaries, working directory, relevant environment and toolchain, fixtures, resource profile, observer and expected consequence. Pin the **subject** separately. For code this includes the exact tree and permitted dirty-file manifest. For an artifact it includes its version and content identity. Private inputs use opaque local version references from [35](35-project-secrets.md). Store no value, derived guessable secret hash or private argument text in the result.

Use a disposable lease with pinned judge inputs protected from candidate writes. Separate build output from the subject and observer. Enforce the host's grants, command admission and process-tree limits. An observer outside the candidate's writable or controllable paths verifies the postcondition through a real consumer. A candidate that edits a success-defining path requires a new independent disposition. An unsupported host or lost observer leaves a visible gap. Preserve the subject and ensure all writers have stopped before releasing the slot or reaping the lease.

| On replay | Effect on a required outcome |
|---|---|
| Matching execution and observer, complete coverage, required judgments at the current subject | Satisfied for those inputs and that revision |
| Explicit failure, wrong content, missing required assertion despite exit zero | Failed with the permitted failing case and its cause |
| Blocked prerequisite, skipped, timed out, degraded, missing, malformed or unknown effect | Unmet with the distinct reason retained. A required result cannot be marked inapplicable by the worker |
| Identical delivery twice | Count once by producer, attempt and observation identity. Conflicting deliveries block use pending reconciliation |
| Changed input, wrong host, stale epoch, inaccessible required evidence or expired coverage | Preserve the old result as history and withhold current credit |
| Worker summary, pane text, a green external check or a model verdict | Show attributed evidence of its own kind. Only the designated observer or judgment can discharge its particular obligation |

Rebuild from committed facts. A receipt identifies the rule, subject, producer, attempt, host, output extent and gaps, observed consequence, cost reference and cause. Distinguish product failure, environmental blocker and harness failure. Never count a gap as an empty successful result. An optional exclusion is valid only under a condition adopted in advance and independently established.

For a changed input, walk reverse links through checks, producer outputs and final consumers. Reuse an unaffected result only with complete dependencies, current access and matching identities. A missing link invalidates the whole affected scope. After `18/T27` builds a joined checkout, M14 checks that actual integration result. Two passing branch results cannot substitute for it. Commit the outcome, starter wake and residual work together. A later change can make the displayed result stale without changing the historical record.

### Lose a reply, change direction or lose the lead

| Interruption | What the existing runner must do |
|---|---|
| A claim was reserved but the worktree never became active | Reconcile the claim and lease by operation ID. Display a possible orphan. Do not admit a second writer until the first is fenced. |
| A command or a publication may have escaped before the crash | Preserve unknown outcome and the charge. Reconcile the original operation through its owner. A safe read can start a new attempt. An unresolved effect cannot be replayed on a timeout. |
| A person changes the objective | Pause new dependent dispatch. Preview what still holds, what must run again, new cost and effects already issued. Adopt the revision separately and link one successor. Carry forward expenditure and only eligible evidence. Old approvals and callbacks cannot advance the successor. |
| The lead disappears | Under current team authority compare the expected run revision and ownership epoch, then commit one replacement. Recover from committed obligations, decisions, grants, outputs, waits and costs. Recheck writer leases and issue fresh approvals where needed. A second contender gets the current owner. |
| The board home changes during a partition | Keep conflicting ordinary edits as [31/B9c](31-work-and-context.md) requires. Pause irreversible work until previous writers are fenced and outstanding claims reconciled. A new epoch on one isolated machine cannot prove that the old producer stopped. |

The reconnect view shows the adopted objective, current revision, verified and missing results, spend including unknowns, blocked prerequisite, owner and only actions the viewer may request. Recheck the selected action at effect time. A phone answer followed by process death and a desktop answer racing it use the same F5 record. A decline resumes the waiting decision once and grants no effect.

### Independent review and outward actions

Every blind round uses a neutral dispatch from the exact subject, trusted brief and allowed references. Exclude solution hints, prefilled verdicts, inherited conversations and other reviewers’ work. Give a fresh reviewer seat an independently materialized, protected checkout and its own test run. Bind submission to the assigned actor, round and head. The seal starts before the first input and covers drafts, panes, mail, artifacts, context and derived summaries. Apply K4's early-inspection rule. Withhold verdict contents through restart until the barrier is satisfied.

Seam’s own process lives in [31/S2](31-work-and-context.md#seams-own-build-one-workflow-on-it) under [06](../06-build-process.md). Test author-family exclusion, independent first reviews, the exact blocked-slot substitution rule, finding closure, owner notice at gates and one final review of the current head. Rebase only before final review and refresh checks and reviews on changed content. The non-author lead alone decides the squash. Other projects can use independent review without adopting Seam’s repository rules.

`31/S1a` stays read-only. M18 uses the separate authorized publisher after the barrier. Send both reviews in one payload under the round identity and exact head. On reply loss reconcile that identity at the destination. A changed head, unverifiable acknowledgement or endpoint unable to publish the pair safely leaves a visible pending action. Never expose a first review while waiting to send the second. Draft push, posting reviews and merging are separate fresh-human actions under F5. A rule may start a bounded local diagnostic through `30/H25`. It confers no outward rights.

### Across hosts and candidates

On a named node use `31/B10` for the claim, `27/K14` for the review and `35/S19` for any custodian operation. Validate the producer, authorized host, receipt, transferred bytes, claim epoch and current subject at the receiving home before credit. A missing or untrusted remote result requires independent local verification. If the required host cannot be reproduced, leave that check open. Do not forward secret values.

For vendor cloud jobs retain the actual provider version, requested branch and base, thread or session handle, result identity and reservation. Reconcile submission and result collection separately under `18/T17a,T17b`. A late patch for a moved base is available for inspection only. Missing handles cannot justify a second launch or a zero charge.

In [30](30-history-and-automation.md#speculative-runs), share a permitted, independently reproducible failing input with the other judges without revealing a candidate’s draft. Apply it to the same criterion on the other candidates and the assembled tree. Escalate a criterion change for adoption. If none pass, choose none. M26 produces a sanitized replay proposal for review, preserving the link to the original failure. Rerun the original input before clearing a product or harness defect.

At M8, bind two subject manifests and two homes to an integration check. Each repository has its own approval and delivery evidence. If one merge succeeds and the second loses its receipt, report **partially delivered**. Reconcile by identity, recheck the changed pair and request the remaining decision. There is no distributed rollback promise.

### Protocol and surfaces

Expose `mission/propose`, `mission/read` and `mission/check` for scoped proposals and independent checks. Adoption and changes go through `approval/respond`. Extend `workflow/start`, `workflow/status`, `workflow/watch`, `workflow/resume` and `workflow/cancel` with the scope binding and resulting projection. Use `mission/revise` for a successor proposal and `mission/transfer` for an authorized ownership change. A caller has no method to set the result.

A scoped `mission/changed` event points to the new revision. Use existing workflow, task and approval events for their facts. Follow [10](10-protocol.md#messages) for idempotency keys, revision conflicts, replay cursors and mandatory capability negotiation. An old peer must reject a required scope it cannot enforce. Keep the 36 legacy tools unchanged. The standard MCP task and Seam job views in [29](29-mcp.md) resolve to the same run and cancellation decision. `seam run`, `seam runs show`, the board and `/jobs` expose the same projection.

## Better because the layers are one

The node knows which process produced a file, which inputs its observer read, which decision the person saw and which worktree still has a writer. It can refuse stale evidence after a changed base, keep unrelated checks, stop a duplicate publication and explain the next permitted step even if the entire conversation is unavailable. Closing a small ticket still takes the ordinary board path.

## Work packages

These rows are ordered by milestone and prerequisites. Each later capability reuses the earlier observations. The generic runner remains usable without a mission.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 33/M1 (M3a) | Define optional outcomes, non-goals, owners, checks and limits. Adopt one exact revision by an authenticated human decision · 3 days | proto, team, node | 10/P3a, 31/A1, 17/F5, 31/A4 | Represent a file-free goal and a multi-repository goal. Reject a duplicate obligation, unknown reference, absent owner or unbounded retry. Neither a ticked ticket, an answer nor a forged actor can adopt the goal. A stale revision fails. |
| 33/M3 (M3a) | Pin the success predicate, required observations and full input manifest independently of the candidate · 3 days | team, safety, store | 33/M1, 18/W1b, 14/A13, 02/B10 | Hash executable identity, argv boundaries, inputs, fixtures, working directory, relevant environment, resources and required observations. Changing a script behind unchanged argv invalidates it. Distinguish the base from the subject tree and its dirty files. Include only safe references to private inputs. |
| 33/M4 (M3a) | Run a check in a disposable writable tree with an independent observer and preserved subject · 3 days | team, sys, node | 33/M3, 18/W2b, 18/W3c, 35/S15, 14/A16 | A candidate modifies fixtures or attempts to write the judge's result. It cannot pass. A clean check proves a postcondition via a separate process, retains the subject and releases the slot only after all writers stop. |
| 33/M5 (M3a) | Reduce existing execution receipts into typed observations and evaluate each required check · 2 days | team, store | 33/M4, 11/S5 | Replay missing, malformed, duplicate, degraded, inapplicable, failed, blocked and unknown results in every order. Live evaluation and a fresh fold agree. No inherited headline success. Skipped, timed-out, stale and conflicting results cannot pass. An exit of zero without the required observation fails. |
| 33/M6 (M3a) | Seal neutral review inputs and bind each independent verdict to its assigned principal and subject · 2 days | team, safety | 27/K4, 34/C5, 33/M3, 27/K13, 02/B11 | Fresh read-only seats receive the exact subject and approved references. Reject an answer field in the dispatch, same principal, wrong assigned identity and inherited context. Test both submission orders and restart. |
| 33/M8 (M4) | Map one adopted scope onto one existing workflow run and verify coverage under the frozen bounds · 3 days | team, node | 18/T10, 18/T18, 18/T20, 33/M1, 33/M5, 31/A11, 18/T23 | Start from one command, an existing board or a fresh project. Stable keys give one run and one mapping. Refuse missing outcome coverage and show the ordered plan and cost bounds before dispatch. |
| 33/M9 (M4) | Check reachability across workflow, ticket, approval and resource waits. Return the next permitted action · 3 days | team | 33/M8, 31/A5, 18/T21 | Enumerate small graphs with deferred checks, cancelled dependencies, approval waits, resource waits and split children. Reject cycles and unreachable completion. Each accepted blocked state has a wake source or named remedy. A check waiting on its own occupied slot is detected before dispatch. A caller without authority gets no private action. |
| 33/M11 (M4) | Recover a workflow attempt across claim, lease, command and result boundaries under 18’s existing recovery rules · 3 days | team, node | 31/B4, 18/T11, 14/A19, 33/M9, 18/T19, 18/T22 | Crash after each boundary. Only one attempt is eligible to publish. Orphans are reported. An unresolved external operation blocks retry, a safe read may rerun with a new ID. |
| 33/M18 (M4) | Publish the pair of sealed reviews through a separately approved action and reconcile a lost reply · 3 days | team, node, xtask | 18/T19, 17/F5, 33/M6, 02/B11, 31/S1a, 31/S3, 18/T10 | Publish both verdicts as one payload. A fake publisher loses the acknowledgement. Reconcile by round ID and head before retry. No phantom submission, partial disclosure, new GitHub credential in the node link or merge right. A different head prevents publication even if the old approval survives a restart. |
| 33/M12 (M4) | Invalidate affected observations by producer, output, input and toolchain revision · 3 days | team, store | 33/M11, 34/C9, 33/M1 | Change one fixture, one producer output and then the toolchain. Dirty all consumers and preserve independent observations. Missing dependency coverage invalidates the entire affected scope. |
| 33/M13 (M4) | Adopt a revised goal in a linked successor run after previewing changed work and cost · 2 days | team, node | 33/M12, 18/T20 | Preview the affected work and cost. A late approval or result from the old branch cannot advance the new one. Preserve expenditure and unrevoked independent evidence. |
| 33/M14 (M4) | Check the actual integration result and record one outcome with residual work and authenticated next actions · 3 days | team, node | 33/M12, 33/M6, 18/T23, 18/T27, 18/T21, 31/A11, 33/M13 | Join two passing branches that fail together. Refuse completion until the assembled artifact passes its own check and required judgments arrive. Atomically record outcome, wake and residual work. A reconnect without chat recovers the failed prerequisite, costs and current actions. A stale action is refused. |
| 33/M20 (M4) | Show pending checks and revision-bound decisions on the phone · 2 days | mobile, client | 33/M14, 28/R5a, 28/R5b | Kill the phone app after answering. Restore the same revision and missing check. A decline is delivered once and does not grant an operation. |
| 33/M29 (M4) | Recover a lost lead from the run ID under a new epoch with no inherited approvals · 2 days | team, node | 33/M11, 18/T7, 33/M14, 18/T19 | Restart without the original conversation and race two replacements. One accepts the run. Superseded instructions, stale leases, unapproved effects and the original personal approvals cannot advance it. |
| 33/M23 (M5) | Reconcile late results and unknown spend for cloud and guest attempts by handle · 2 days | guest, team | 18/T17a, 18/T17b, 19/G14, 31/B10 | Observe a lost handle and a delayed result against a changed base. Preserve unknown and spend, refuse automatic relaunch or integration. Verify pinned successes separately per vendor. |
| 33/M22 (M5) | Recheck remote evidence against host, producer, current claim and selected inputs. Require a local rerun on doubt · 3 days | team, node | 27/K10, 34/C15, 33/M14, 31/B10, 27/K14, 33/M11, 35/S19 | Lose the link during upload. Verify subject, content, attempt and producer once. An untrusted remote claim requires a local rerun. A moved home rejects an old completion. |
| 33/M24 (M6) | Desktop evidence, cancellation and pivot controls · 2 days | desktop, client | 22/D14, 33/M13, 33/M20 | From Windows inspect an old result, compare proposed scope, stop dispatch and approve a successor. A mobile race wins once and the old view refreshes. |
| 33/M26 (M7) | Reduce a failed run to a reproducible offline regression proposal for a human reviewer · 2 days | team, seam, xtask | 33/M11, 36/Q2, 11/S8a | Reduce a stalled run to a sanitized offline fixture, reproduce the failing transition, link a product fix separately from a harness fix and require the original input to pass before clearing either claim. |
| 33/M25 (M7) | Replay an approved counterexample across speculative candidates and the joined tree · 3 days | team, agent, node | 30/H17, 33/M14 | An independent failing case against A is authorized and replayed against B and the combined tree without leaking drafts. A case changing acceptance requires a new scope. No all-failed auto-winner. |
| 33/M30 (M8) | Coordinate two independently authorized changes on separate repositories and homes · 3 days | team, node | 33/M22, 31/B9c, 31/S3, 36/Q16 | Check a pinned pair of branches. After one approved merge, change the other base and lose the receipt. Show partial delivery, reconcile by identity, repeat affected checks and require a new decision. No invented rollback. |

## Tests

- In the default offline suite use temporary Git repositories, the production committer, a fake provider, fake clock, fixture peer and publisher, real local processes and a separate reader. Compare the export example against the known annotation set. Swap one script, skip the import, return forged output and repeat after a crash. Every broken variant must fail for its expected reason.
- Enumerate bounded wait graphs against an independent reachability model. Inject crashes at intent, claim, lease, dispatch, observation, publication and wake boundaries. Permute duplicates and out-of-order delivery across independent streams. Check that a clean replay and live projection agree for each authorized reader.
- Exercise ordinary boards and workflows with no adoption. Test both review orders, two same-named leads, early inspection, replacement races, a changed objective with an old phone reply and a late cloud result. Verify the final disk tree and actual outbound requests separately from the displayed result.
- Qualify installed vendors and real devices separately through Q8, Q11, Q16 and Q20. An unavailable live run stays unverified. Follow [02's budgets](../02-repo-and-toolchain.md#performance-budgets) for idle heap and wakeups and the local turn-end to lead wake below 5 ms median excluding sync. Report sync separately. Measure validation cost by graph size and compare changed-only invalidation with a complete replay on the fixed host.

## Documentation

Write `docs/concepts/missions.md` for adoption, evidence and stale results, `docs/guides/resume-a-run.md` for interrupted and partially delivered work and `docs/internals/verification.md` for the observer and invalidation tests. Update the built-in `lead-a-team`, `workflows` and `other-machines` skills. Include a runnable clean case and a blocked case. Generate the command, method, capability, event and error references from the registered Rust types with [03](../03-documentation.md).

## Risks and open questions

| Risk | What settles it |
|---|---|
| The chosen check is weaker than the request | Ask the owner to approve the actual observable consequence. Supply a plausible incorrect implementation as a negative control and show the remaining limits. |
| Tool or fixture dependencies are incomplete | Change transitive inputs behind a stable command in the corpus. Invalidate the full affected scope until coverage is demonstrated. |
| A lost external receipt has no safe lookup | Exercise the pinned adapter under response loss. Keep the attempt unresolved and show the operator the identity needed to reconcile it. |
| Validation delays unrelated work | Measure the largest supported graph under Q8 and Q16. Bound work per change, move expensive checks outside the committer and compare revisions before accepting the result. |
