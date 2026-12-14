# 34 · Context and memory

A worker can resume a long task with the latest correction, the unanswered question and a link to the failed check. A person can see why a file was omitted from the last model request. A team can remember a failed approach across sessions without turning a suggestion into an instruction or giving a new reader access to somebody else's work.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| One request compiler, visible selection reasons, bounded compaction, work cards, typed lesson posts, scoped search, brokered code lookup, redacted thread exchange, revocation through summaries and forks, guest and mesh reads, time-limited histories for judges | An offline retrieval comparison and deliberate cross-project publication at M8 | A second board or memory database, automatic promotion to instructions, a hidden team scratchpad, blanket cross-project discovery, language analysis or model inference in the node, a default vector service |

## Design

### The request is the unit to test

A lead tells a worker to preserve annotations during document import. While the worker is offline a person corrects the file format and another worker reports a failure against a specific reader version. On resume the request must contain the current format, the outstanding decision and the permitted failure reference. An earlier summary may still describe the old format. A reviewer of a different candidate must see neither that worker’s draft nor a hint about a later winner.

The [mcode context study](../research/mcode-astra.md#context-retrieval-and-compaction) found separate execution paths that bypassed preparation, lost tool identities or changed the role of retrieved text. A unit test of a selector cannot catch that. Inspect the last permitted bytes before the provider transport, including after a hook, fallback and overflow recovery.

### Which layer owns what

| Layer | Responsibility |
|---|---|
| [14](14-agent-core.md#context), `seam-agent` | Immutable thread items, branch point, section changes, typed tool exchanges, selection and compaction. Supply one compiler to resident, streaming and standalone execution. |
| [15](15-models.md), `seam-llm` | Route capability, family-specific lowering and framing, estimation, reservation and usage. Both streaming and ordinary sends consume the same admitted request. |
| [16](16-config-and-extensions.md) and [17](17-safety.md) | Trusted configuration and file sources, hook contracts, principal and operation checks. The host resolves references through the broker. No direct file access from the compiler. |
| [11](11-node-and-store.md), `seam-node` and `seam-store` | Record the selection with the attempt and rebuild source dependencies from committed references. Enforce retention and reader scope at every projection. |
| [31](31-work-and-context.md), `seam-team` | Own tickets, posts, questions, work cards and board search. A lesson is a typed post. [33](33-missions-and-evidence.md) supplies permitted observation references. |
| [35](35-project-secrets.md) | Enforce file exclusions and secret filtering before publication, storage and model dispatch. A secret name can identify a permitted operation. Neither a value nor a live grant belongs in memory. |

`seam-agent` depends on source and broker interfaces and `seam-llm`. The node wires the interfaces. `seam exec` uses its own journal and offers only the sources it can enforce. It never opens node custody or borrows ambient team rights. Missing required sources stop the operation. Identical available inputs, grants, policy and route produce the same selected groups.

### Selection and final admission

A **group** is the smallest set of parts the provider can safely receive together. Examples are a system section at a revision, an ordered batch of calls with their results, an attachment with a bounded caption, the work card or a summary part. Keep a stable local ID, source and revision, parent references, order, origin, role, required or optional status, access scope, entry size and permitted encodings. Preserve a distinction between human instructions, trusted project files, agent text, tools, node data and summaries. A system section containing board facts is labelled as data. A hook cannot change who supplied them.

1. **Resolve the view.** Pin the committed branch cursor, worktree identity, effective profile, model route, tool catalogue revision, current rights and any board revision. Apply project trust, review seals, exclusions and source grants before enumerating candidates, computing counts or scoring. Fetch only bounded bytes through the broker. An expired reference is unavailable even when its digest remains in the cache.
2. **Price the actual request.** Start with the selected model's usable window. Account for message framing, encoded tool schemas, images and other media, outstanding call continuations and the provider's reply and reasoning allowances. Count overlapping allowances once according to the family contract. Mark estimates and reserve a conservative margin. Unknown required limits or arithmetic overflow stop the send. Model usage reported later stays distinct from the estimate.
3. **Fit required material first.** Preserve required sections, active instructions, current user input, outstanding call relationships, accepted corrections and the necessary task state. A pending call blocks a request that would require its result. Keep parallel results paired by call ID and in the original call order. Never invent a result for a cancelled, missing or unresolved effect.
4. **Fill remaining space.** Choose optional groups by declared priority, explicit references, current task relevance and recency with stable IDs breaking ties. Skip an oversized optional group and continue with smaller groups. Emit selected items in conversation order and system sections in their original stability order. Preserve the unchanged encoded prefix up to the first changed section. A provider cache hit is measured separately.
5. **Admit the final bytes.** Validate what each hook may read. Resolve its edits as data with origin and dependencies. Recheck current rights, revisions, seals, media constraints and budget after the final mutation or route change. Lower again for the selected family, run the S11 check and send only that immutable encoding. A fallback needs a fresh reservation, current policy and a compatible tool and reasoning history. Stop on a mismatch or unsafe encoding before transmitting any bytes. A new attempt cannot silently replay a visible response or an effect.

Only the compiler can produce a prepared request. Both the stream and ordinary transport entry points require final admission for that preparation. Bind it to the route, attempt, input revisions and effective policy. Invalidate it when any binding changes. A grant withdrawn before the dispatch decision prevents the send. A revocation after transmission stops future use and records the exposure boundary. It cannot recall a request already sent. The model transport adds its own authentication separately.

C1 and C2 work with a single route and installed tool descriptors in the first M2 agent. C3 later exercises fallback and the viewer. The M3b catalogue in `14/A17` may defer an optional tool schema. Resolving it checks the new catalogue revision and recalculates the budget. Neither first use nor a direct local command waits for MCP discovery.

### Compaction, correction and explanation

Use the policy in [14/A7](14-agent-core.md#context). Retain recent human instructions verbatim under their budget. Where explicitly allowed, condense only person-class inputs into the instruction part and label it condensed. Keep the task, open calls and paths as structured data. Keep other summaries as derived evidence with references to **all** their sources. No tool output reaches the instruction part, even if it quotes a user. Retain committed originals under the existing retention rules. If instructions cannot fit and condensation is disabled, stop with `context_full`. On a provider length refusal compact once and retry with fresh admission and reservation. A second refusal stops.

Use the existing 400-token default work card from `31/A6`. Keep the ticket, completion condition, blocking questions and permitted pin titles intact. If mandatory material exceeds the budget, offer exact scoped references, sizes and a fetch action. If a required fact cannot be conveyed safely, stop for a smaller scope. Add the latest accessible failure and branch, then unread addressed posts as room permits. A superseded answer remains historical. Five unrelated broadcasts must not displace the active correction. A board without a current task retains its one-line summary. A plain thread needs no board.

Record one scoped explanation per attempt with the model and policy revision, cursor, included and omitted group references, cause, estimated input, reservations, actual usage when known and first changed section. Store references and counts without another plaintext prompt. `seam context explain` reads that record under the viewer's current rights. Recompute the visible explanation from permitted sources. Never subtract visible sizes from an exposed private total or reveal another reader’s titles, counts or hashes. Where a faithful replay requires a forbidden or purged source, report an unavailable reconstruction without identifying the source. Reproduction is local and sends nothing.

### Lessons belong to the board

A lesson extends `31/A3` with a scoped claim, source revisions, supporting and contrary observations, applicability and optional expiry. Use the post’s ID, author, audience and replacement chain. A worker may propose that the old reader drops annotations on empty pages. Another can attach the reader version and an independent round trip that preserved them. A hundred echoes of the original claim change neither its status nor the counterexample.

Only an authorized person can accept and pin a lesson for its stated scope. A source change marks the lesson stale. A correction posts a replacement and records what it supersedes. Withdrawal, reader removal, expiry and loss of a required source remove eligibility immediately. A stale or retracted post follows the board's history rules. Acceptance makes it eligible as **evidence**. It has no force as an instruction, grant, approval or successful check. Wake only through the existing mention rules of 31 and the limits of 27.

Use `31/B2` for board text search. Rank permitted exact references, ticket and path matches, symbol matches and lexical hits with deterministic ties. Apply the reader filter before any ranking statistic or truncation. A private row cannot affect score, result count, ordering or the reported search budget. Limit work by the request's item and byte bounds. Return source ID, revision, allowed range and reason. Mark a partial search with its coverage limits.

For code, `seam-tools` reads existing authorized project indexes on demand as hints. Verify every path, worktree, revision and returned range against the actual allowed file. Treat repository-supplied indexes as untrusted data. Do not execute their generators or follow a link outside the grant. On a missing or stale index use bounded literal lookup and label its limitations. Seam builds no language parser or background project crawler.

### Derivatives, withdrawal and forks

Each derived group records the source IDs and exact revisions that contributed, including summary inputs, attachments and retrieved passages. A request, fork or explanation cites groups by reference. Index the reverse edges in the rebuildable projection of `11/S5`. A cache entry is scoped to its reader, grant revision, source versions, branch boundary and policy. Content equality never grants access.

| Change | Required behaviour |
|---|---|
| A source changes during compaction | Check the captured revisions again before accepting the result. Discard a stale summary and rebuild the affected part from still-authorized inputs. Leave unrelated groups available. |
| Membership or a source grant is withdrawn | Make new reads and sends fail immediately against current authority. Follow reverse links to quarantine dependent excerpts, summaries, explanations, pending preparations and fork caches. A missing or rebuilding index requires a complete source check or refusal. |
| An authorized administrator purges history | Use `30/H33` for the purge record and restore fence. Invalidate before reclaiming. Rebuild indexes after restart, test old cursors and disable access through previous references. Keep an independently authorized reference to equal content usable only within its own scope. |
| A worker forks or hands over | Retain the immutable prefix pointer and cursor from 14. Reassemble for the recipient's current grants and visible versions. Redact or omit an unavailable optional group as a whole. Pass no personal approval, private grant or pending effect. Charge any remote prefix transfer under `18/T15d`. |
| A blind reviewer starts | C5 enforces the `27/K4` seal. Then `33/M6` exercises the same filter on a neutral dispatch. Even a normally wider board member receives no private draft, prior verdict, cached summary or derived hint. A reviewer gets the allowed review subject and its own new work. |
| A historical fork or judge reads | Intersect inputs visible at the fork or comparison boundary with rights still held today. Exclude a future decision, later score or sibling draft even if the actor could now read it. Current safety policy always applies. |

An immutable item can retain a reference after the underlying content has become unavailable. Report the actual coverage of a purge. Retained authorized records, other custodians, a prior download, provider transmission and a person's own copy cannot be silently erased by deleting this index. A reimport cannot restore a revoked source grant.

### Threads, guests and remote machines

**Exchange.** Before creating a thread archive, show the intended audience, selected branch, omissions and redaction rules. Require explicit authority for export and a fresh decision for outward publication. Filter content before writing. The versioned manifest carries scoped source references, origin, order, bounds, content integrity and explicit gaps. Refuse links, escaping names, conflicting entries, corrupt content and oversized expansion before exposing an import. Assign new local IDs. Treat imported text as read-only historical data, including any text claiming to be an instruction. Never restore live tools, grants, unanswered approvals, credentials or active jobs. A matching reference must still pass a local access check.

**Guests.** Authorize a specific cited passage for a guest seat or MCP reader. Recheck on every resource read, range fetch, cached completion, structured tool reply and reconnect. Invalidate server-side copies at withdrawal. A URI identifies the passage and conveys no permission. The client may retain a copy it already received. Support both negotiated MCP eras while leaving the legacy 36 tools unchanged.

**Mesh.** A replica can still show its age and support ordinary local work under [31/B9a](31-work-and-context.md#where-it-lives-and-how-it-is-shared). Reusing revocable remote context for a new request requires a current home check even on a cache hit. Bind that decision to the particular request, reader, source revision and home epoch. If the home sleeps, omit optional passages and pause work requiring them. Do not stop independent local work. After a home move only the current authority can settle a correction. Pause dependent future effects, identify already issued effects and send one revised card on reconnect. Use `33/M12` to invalidate affected evidence.

**After version 1.** Compare lexical, vector and hybrid ranking offline in `xtask` against the same permitted population and unseen tasks. Keep the runtime lexical unless a separate decision follows measured improvement and no security regression. For cross-project use either reauthorize every original source or publish a separately reviewed redacted edition to named recipients. Show exactly what leaves, require a fresh human approval and record its audience. Withdrawing a shared source stops future derived reads. A separately published edition is an independent disclosure with its own withdrawal and retention limits.

### Protocol and integration

Add `context/explain`, `context/search` and `context/read` for scoped selection and passage reads. Add `history/export` and `history/import` for archives. Use the existing `post/*`, `board/search`, `board/since`, `task_read`, `history/read` and `history/purge` routes for their records. Surface material changes through the existing post, thread and task changes. Use a scoped `context/changed` notification for a subscribed derived view that must refresh. Unreadable changes must not reveal private activity.

Generate reference pages from `seam-proto` types. Require observation rights and the underlying source grants on reads, board authority for posts, administrative scope for purge and appropriate write authority for import. Use [10](10-protocol.md#messages) for caller keys, expected revisions and negotiated requirements. A peer that cannot enforce a new scope must refuse the operation. Capability changes have a version and must survive round-trip attenuation. Every model tool takes the same broker path as a native client.

## Better because the layers are one

The node can trace a model request back to the exact ticket, correction and worktree seen by its author. Removing a source can therefore invalidate a summary, a pending retry and the cached view of a handoff before any is reused. A person investigating a bad answer can compare the actual permitted inputs with the selected evidence and fix the source once.

## Work packages

The first two rows protect every request path at M2. Explanation follows within M2. Retrieval, published lessons and history build on the corresponding owners as they arrive.

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| 34/C1 (M2) | Compile typed request groups deterministically for ordinary, streaming, compaction and standalone paths · 2 days | agent, llm | 14/A6 | Under the same inputs all paths select identical groups. Include schema, framing, reasoning and reply headroom. An oversized optional group cannot crowd out a smaller one. |
| 34/C2 (M2) | Recheck grants, route and encoded size after the last hook. Record per-request selection reasons · 3 days | agent, llm, node | 34/C1, 35/S11, 14/A8, 35/S23 | A last hook widens the request or changes provider. Recompute size and permissions, drop optional data deterministically or send zero bytes. Record included, omitted and estimated sizes without hidden text. |
| 34/C3 (M2) | Explain omissions and prefix changes through a viewer-scoped `seam context explain` and reproduce authorized selections · 2 days | proto, agent, tui | 34/C2, 13/T10, 15/L26 | An operator sees the cause of an omitted file, changed prefix and output reservation. Another viewer learns neither the private title nor its count. A revoked source prevents reassembly. |
| 34/C4 (M3a) | Rebuild the current ticket, corrections and latest permitted failure on resume · 2 days | team, agent | 31/A6, 27/K2, 14/A7 | Resume a worker after five unrelated broadcasts. Its next request has the latest correction, unsatisfied question and precise source links. A superseded answer is historical only. |
| 34/C5 (M3a) | Rebuild the permitted prefix for each fork or handoff. Isolate reviewers · 2 days | agent, team | 34/C4, 18/T3, 27/K3, 27/K4 | Hand one prefix to three workers with different grants and a private reviewer. Each gets only its accessible groups. No authority, pending approval, sealed draft or inherited private summary crosses. |
| 34/C9 (M3a) | Invalidate dependent summaries and cached groups on source withdrawal or revision · 3 days | node, store, agent | 11/S5, 34/C4, 34/C5 | Revoke a source during compaction, rebuild the index and resume a fork. No derived excerpt reaches a new prompt. An unrelated source remains available. Mark already sent facts as sent. |
| 34/C6 (M3a) | Propose typed lesson posts on the board with source revisions and links to supporting and contrary observations · 2 days | team, store | 31/A3, 33/M5 | A failed and successful approach produce two attributable observations. One hundred repetitions cannot promote either to instruction or erase the failure. |
| 34/C7 (M3a) | Review, pin, correct, expire and withdraw a scoped lesson through the existing post lifecycle · 2 days | team, node, tui | 34/C6, 34/C9 | An authorized person pins a scoped lesson. A conflicting source change flags it, a correction supersedes it, a revoked reader loses access. An agent cannot approve its own proposal. |
| 34/C8 (M3a) | Rank permitted task, path, symbol and explicit references deterministically over the board search projection · 2 days | agent, team | 34/C7, 31/B2 | Search a fixed project with distractors and competing branches. Filter permissions before ranking. Observe the expected source IDs and bounded bytes, independent of private rows. |
| 34/C10 (M3b) | Resolve symbols and dependencies on demand through the broker using existing project indexes or literal search · 2 days | tools, agent | 34/C8, 17/F3 | Resolve duplicate definitions on two worktrees, skip denied and stale files and return line ranges at the requested revision. Unknown languages fall back to literal search. |
| 34/C11 (M3b) | Export a redacted versioned thread and import it as a read-only archive · 2 days | node, store, seam | 30/H8, 35/S16, 34/C9 | Reject a corrupt, linked or oversized archive before publication. A valid import has new IDs, gaps, references and no live grants, waits, credentials or pending effects. |
| 34/C12 (M3b) | Forget and rebuild across retained context · 2 days | node, store | 30/H33, 34/C9, 34/C11 | Purge a permitted source after a summary and fork. Redact or quarantine every retained derivative. Report immutable history, prior exports and other custodians outside the guarantee. |
| 34/C13 (M4) | Enforce passage rights across guest, MCP and task-resource reads · 2 days | guest, mcp, team | 29/MC5, 31/B6, 34/C12 | A narrow guest reads one cited passage, loses access and cannot fetch by URI, cached prompt or structured reply. A public context item remains usable. |
| 34/C15 (M5) | Authorize every remote refill at home and reconcile corrections with active workers across a home move · 2 days | team, agent | 31/B9b, 18/T15d, 14/A9, 33/M12 | Move the board during a correction. Only the current home can supersede it. Pause future dependent effects, report any already issued and deliver one new card after reconnect. Partition after a hint, revoke the source and attempt a cache hit. No stale passage enters a new prompt. |
| 34/C16 (M7) | Limit historical forks and speculative judges to then-visible evidence and current permissions · 2 days | agent, team | 30/H13, 30/H17, 34/C15 | Fork before a decision and compare candidates. Preserve then-visible inputs subject to current rights. Future outcomes and another candidate's private memory cannot leak into a judge. |
| 34/C17 (M8) | Compare lexical, vector and hybrid retrieval offline under identical rights and resource limits · 2 days | xtask, agent | 34/C8, 34/C12, 34/C10 | Run held-out tasks with expected sources, revocations and memory limits. Publish recall, verified outcomes, latency, bytes and cost against C8. Reject a backend with leaks or no useful gain. |
| 34/C18 (M8) | Publish a redacted lesson to a named second project by fresh human decision · 2 days | team, agent, node | 34/C7, 34/C12, 34/C15, 17/F5 | Two readers share one source. A third lacks the grant and sees no hint. Revocation removes derived results. A separate redacted edition requires a fresh human decision and records its recipients. |

## Tests

- Capture the final provider request in synthetic tests using the actual family encoders. Compare ordinary, streaming, resident and standalone paths with the same inputs. Decode role, order, tool IDs, schema, media and headroom against independent expectations. A mutated hook and fallback should either deliver a newly admissible request or produce zero transmitted bytes.
- Generate long multilingual branches with parallel tools, pending calls and mixed origins. Compact twice. Exercise an optional oversize group followed by a smaller fit, disabled instruction condensation, one provider retry and a second refusal. Record the first changed byte of the stable prefix.
- Revoke a source while building a summary, then drop the projection and restart. Scan the next request, board results, guest resource, export and fork for a planted private marker. Compare visible results on identical public inputs with and without hidden rows. Retain an unrelated accessible passage. Race a correction against board move and disconnect after an authorization hint.
- Fuzz archive sizes, references, links, cyclic ancestry and truncation. Exercise supported and rejected imports in empty homes. Test the same query against two worktrees with different definitions. The default suite uses fixture transports, temporary repositories and no paid model. Keep opt-in live measurements separate.
- Follow [14](14-agent-core.md#tests) and [02](../02-repo-and-toolchain.md#performance-budgets). Measure under 1 MB marginal idle heap with 200 loaded items, local loop overhead under 1 ms per round trip and opening a 10,000-item thread from snapshot and tail under 20 ms. Report model, network and external lookup time separately. Keep the card's 400-token default and add no polling wakeups. Report selected bytes, verified outcomes, recall, latency and cost for the held-out comparison. A single unauthorized result disqualifies a backend.

## Documentation

Write `docs/concepts/context.md`, `docs/guides/explain-a-request.md`, `docs/guides/project-lessons.md` and `docs/internals/context-revocation.md`. Include the corrected-format example, a denied passage, a stale index, a partial purge and the limits of exported copies. Update `lead-a-team`, `delegate`, `safety-and-approvals` and the built-in context help. Generate command, method, tool, event and setting references with [03](../03-documentation.md).

## Risks and open questions

| Risk | What settles it |
|---|---|
| Family token estimates diverge from the service | Measure retained encoding samples against reported usage by model revision. Increase the safe allowance or refuse a route whose required input cannot be bounded. |
| An extension produces an excerpt with incomplete provenance | Inherit the full accessible input set conservatively or quarantine the result. Revoke one source in every extension fixture. |
| Search scores expose another project | Repeat the public query after inserting and deleting private distractors. Compare permitted bytes, ordering and counts before accepting the implementation. |
| A useful old correction is repeatedly omitted | Trace the actual request and omission reason, amend the working-set fixture and rerun on unseen tasks. No user preference becomes a global instruction by repetition. |
| A stronger index is proposed | C17 measures value and resource cost offline. The owner can then decide whether to plan a runtime change. |
