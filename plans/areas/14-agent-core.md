# 14 · The agent core

Our own agent: the loop, threads, tools, context and compaction. When this area is finished, `seam` opens an agent that reads, edits and runs commands in a project, keeps working when the terminal closes, can be watched and typed to from several clients, and can be started headless with `seam exec`. Roles, teams and guests build on it; none of them is in it.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Thread, turn, item; threads as trees; fork and branch | Model-written code that calls tools ("code mode", from pi and Codex) | A mode per role in code |
| The loop with steering and follow-up queues, interrupt, hook points | Automatic long-term memory across threads | Extensions inside the agent's address space |
| Built-in tools: `read`, `write`, `edit`, `search`, `shell`, `pane`, plus `ask` (questions to a person) and `todo` (`A12`, M2) | Audio input; images from a screen capture or the web | |
| Context: system prompt as named sections, context files, skills on demand, attachments | A patch-format edit tool beside `edit` if models do better with it | |
| Images to the model: an image file or attachment goes out as an image to models that accept it, as metadata with a path and the reason to the others (`15/L25`, `31/A9`) | | |
| Compaction with summaries kept as items | | |
| Commit rules for a turn: intent, effect, outcome | | |
| `seam exec` (one agent, no node), JSON output mode | | |

## Design

### Data

Taken from Codex (thread/turn/item: `research/codex.md`) and pi (tree of entries: `research/pi.md` §3):

- **Thread**: one agent conversation. Has an ID, a profile, a working folder, a parent (for forks and children), a state, and a tree of items.
- **Item**: one typed entry with `id` and `parent`: `user` (text, attachments, who sent it: a person, an agent, the node), `assistant` (text, reasoning summary), `tool_call` (name, arguments, state, result, links to a pane or a diff), `approval`, `system_change` (a prompt section or the tool list changed), `model_change`, `compaction` (a summary that replaces older items in the model's view), `usage`, `note` (from extensions), `error`.
- **Turn**: from accepted input to the agent going idle again; a list of items with one outcome: `completed`, `interrupted`, `failed`, `waiting` (for an approval or an answer).
- The **active branch** is the path from the root to the current leaf. Continuing from an older item makes a new branch in the same thread; nothing is deleted. **Fork** makes a new thread whose history *is* the origin's active branch up to the fork point, by reference: items are immutable once committed, so the fork holds a pointer and a position, copies nothing, and neither thread can change what the other sees.
- **An origin is not unloaded, deleted or archived while a fork's history runs through one of its items; whatever removes a thread asks the trees first.**
- **State**, set only by the node: `idle · thinking · tool · waiting_approval · waiting_input · compacting · failed`, each with since-when and, for `tool`, which call. This one field replaces every hook and screen check tmc uses today to learn what an agent is doing.
- Every item has an **origin class** (from the person, from the project's files, from a tool result, from another agent, from the node). Forks keep the class of every item, and compaction keeps the classes apart (see Context), so text that came from a web page or another agent never turns into an instruction from the person (Codex's context fragments: `research/codex.md`, "Ideas worth taking").

### The loop

pi's loop (`research/pi.md` §3), about 2 500 lines there and meant to stay that size here:

```
accept input → commit → [ build request → stream answer → commit assistant item
                          → for each tool call: check → commit intent → run → commit outcome ]
               repeat while there are tool results or queued steering → commit turn end
```

- **Two queues** per thread. *Steering*: delivered after the current tool calls finish, before the next model request. *Follow-up*: delivered when the agent would otherwise stop. Each has a mode (all at once, or one per turn). `turn/start` and `turn/steer` answer with a disposition: `started`, `queued` or `handled`. Interrupt stops the request and the running tools. Input still queued stays in the queue, marked `held`, and every sender is told (`input held`): a person can send it now, edit it or take it back into their draft; mail from another agent stays in the mailbox as unread and is delivered with the next turn. Nothing queued is dropped by an interrupt.
- **Tool calls in one answer** run in parallel when every tool in the batch declares itself safe to; one that is not makes the batch sequential (pi). **Each outcome is committed the moment it happens**, under its call id, whatever the others are doing; the model is *shown* the results in the order it asked. A crash while call 1 hangs does not lose the finished call 2.
- **Hook points**, each a typed request an extension or a built-in module can answer within a deadline ([areas/16](16-config-and-extensions.md)): `before_request` (change context, model, level), `before_tool` (deny with reason, or rewrite arguments), `after_tool` (rewrite result), `turn_end` (continue or stop), `input` (transform or absorb what was typed). These five are the loop's own names; the full catalogue an extension sees, with pi's finer events mapped onto them, is in areas/16.
- **Order at a tool call: hooks first, safety last.** All `before_tool` hooks run and may rewrite or veto. Then the broker checks the **final** tool and arguments against the agent's capabilities ([areas/17](17-safety.md)). If that needs an approval, the approval is bound to exactly that operation (a hash of tool, final arguments, principal and policy revision). No hook runs between the check and the effect; and the broker checks once more at the moment of the effect, so a policy change, a revoked grant or a cancelled turn in between stops it. A hook can make an action stricter or different; it can never make an action pass that the policy would refuse.
- A tool result can say `end the turn`; that is how a subagent's "done" tool or a hand-off works without another model call.

### Commit rules

From pi's durable package (`research/pi-server.md`) and the store's journal ([areas/11](11-node-and-store.md)):

1. **Input is committed before it is acknowledged**, with its idempotency key.
2. **Show after commit.** An item is published to subscribers after its record is in the journal. Text deltas are the exception: they stream live and the completed item is what is committed; a client is told when a delta it showed did not become an item (crash).
3. **Tools are intent, effect, outcome.** The call is committed as `started` before the tool runs and as `completed` or `failed` after. The `started` record carries an attempt id that is also given to any child process. After a crash a `started` call with no outcome is given to the model as "outcome unknown" unless the tool declares `replay: safe`, in which case it is run again as a new attempt and marked as re-run. `replay: safe` is a per-tool statement that repeating the call changes nothing in the world (`read`, `search`, `pane read`); it is not a promise that the answer is the same, since files change.
4. **A turn end and what follows from it are one record**: the final item, the usage, the mail to the lead, the wake of whoever waits.
5. **A fork taken inside an open call or turn holds that intent with its outcome unknown; recovery treats it as the origin's and never re-runs it in the fork.**

### Tools

A tool is a Rust trait: name, schema (generated from a type), properties (`read_only`, `parallel_safe`, `replay`, `needs: [capabilities]`), and `run(ctx, args) → stream of updates, then a result`. `ctx` is the **broker**: the only way a tool touches files, processes, panes, the network or other agents, and it carries the agent's capability set. Tools never call the OS themselves: for files the broker hands out directory handles already confined to the allowed roots, not paths ([areas/17](17-safety.md)). Built-in tools are part of the node's trusted code and are reviewed as such; this rule is what the review checks, and a lint forbids the OS and file APIs in `seam-tools` outside the broker module.

| Tool | Does | Notes |
|---|---|---|
| `read` | file or range; an image is returned as an image block to models that accept images, otherwise as its name, size, a saved path and the reason | bounded output with "more at line N"; the image path is the helper of `31/A9`, shared with `attachment_read` |
| `write` | create or replace a file | shows as a diff item |
| `edit` | exact replacement(s) in a file | fails loudly when the text is not unique or not found |
| `search` | file names and contents | in-process (the `ignore` and `grep` crates), no child process; walks only through directory handles the broker gives it, and does not follow links out of them |
| `shell` | run a command | **runs in a terminal pane** owned by the thread, hidden unless someone opens it. Each call is its own process, started by the node in that pane; the exit code is the process's, and the output is the pane's bytes between its start and its exit (with any gap reported), so neither can be forged by what the command prints. Returns that output and the exit code. Options: `background` (returns at once with the pane's address), `timeout`, `stdin`. A long command can be watched, typed into or taken over by a person. The working folder and the environment last between calls because the node carries them: each command runs under a small wrapper that reports the folder and exported variables it ended with on a private descriptor. Every process is inside the agent's sandbox, and **every command line is checked by the broker before it starts**. A `background` command keeps its pane and is not a standing shell: typing into it later is a `pane send`, checked as such. A configured **build command** is admitted before it starts: one exclusive build slot per command execution, never per pane, held until the command's whole process tree is confirmed stopped, with the slot's target directory exported to it (`18/W3a`, M2; [18](18-orchestration.md#command-scoped-build-slots)). A `pane send` or an interactive shell takes no slot and is labelled `uncontrolled` |
| `pane` | `read` a pane as text with cursor, `send` keys or text, `wait` for a pattern, for quiet or for the command to end | how the agent uses full-screen programs and background commands ([areas/12](12-multiplexer.md)). Scope: the thread's own panes by default. Reading or typing into any other pane needs a grant naming it (`panes.read`, `panes.input`), because typing into a pane is acting with that pane's rights; `send` to a pane whose shell is at a prompt is checked as a command, like `shell`. Refused while a person holds the pane's input lease |
| `ask` | put one or several questions, each with options and an optional recommendation, to a person | answered from any client; the turn waits unless the call is non-blocking. The one definition is [below](#ask-and-todo) |
| `todo` | the agent's own short plan, shown in its pane | not the ticket's checklist; see [below](#ask-and-todo) |

Team tools (`spawn`, `send`, `wait`, `task_*`, `post`…) are registered by `seam-team`, web tools by extensions and MCP calls through [29](29-mcp.md). A profile lists which tools a thread sees. How a tool is exposed follows pi's taxonomy (`ToolExposure`, five values): we use `direct`, `deferred` (described in one line, schema loaded when first needed) and `hidden` in version 1; `model-only` and `codemode` come with code mode, later.

### `ask` and `todo`

**`ask` is defined once, here.** It is an approval of kind `question` ([17](17-safety.md#approvals)) that holds a question set with per-question answers. It adds no approval state. Other areas add optional fields to it and do not define it again: [31](31-work-and-context.md) adds `task` and `audience`, and area 32 (artifacts) adds its display fields and `artifact`. A package that needs `ask` cites `14/A12`, plus `31/A4` if it uses tasks. Three packages own it and none builds what another owns: `17/F5` owns the approval kind (the question-set record, saving and sending answers through the committer, "the first sent answer wins", `already answered`, the cancel reason); `A12` owns the tool and its schema, the delivery of a sent answer into the asker's thread, `todo` and the card model; [31](31-work-and-context.md) adds `task`, `audience` and `attach` (`31/A4`).

```
ask { questions: [Question { id, title, body?, options?: [{ id, label }], recommend?: option id,
                             other: bool, note: bool, attach?: [attachment] (27/K1a, 31/A4),
                             kind?, area?, needed_by?, meanwhile?, blocks?, anchors? }],   // area 32's display fields
      reason, blocking = true,
      task?, audience? (31/A4),  artifact? (area 32) }
```

- One call asks one question or many. A flat MCP elicitation form ([29](29-mcp.md)) maps onto it.
- `recommend` is optional and is shown first. `reason` is 17's field and is required. `blocking` defaults to true: the turn ends `waiting_input`. A non-blocking question lets the agent go on.
- `A12` builds the base, which needs no task and no board. Without a task, 17's routing applies.
- **Who answers.** An `ask` is answered by a person. A native agent that is the lead answers one only if the asker's profile says so (`lead_answers_questions`, off by default); a reviewer never does.
- **Answers are saved, then sent**, through one method, `approval/respond` (`{ approval, rev, answers: [{ question, option?, text?, note? }], send }`): with `send` false it saves the person's answers, with `send` true it sends everything that person has saved. Each answer is saved at the node as the person's own as soon as it is given, counted `n/m` on every client, and revisable until Send. A set of one question is answered in place with one action (the pick is saved and sent together); Send is a second step only for a set of several questions or when a note is added. The first *sent* answer wins, per question, between different people (17's rule, applied at Send); later senders get `already answered`. A saved but unsent answer locks nothing. A revision after Send names the old answer and is one more item and one more wake.
- **When a set is answered.** A set is `answered` when every question has a sent answer. A Send that leaves questions without a sent answer is recorded and shown on every client as `n/m`; for a blocking `ask` the asker keeps waiting and receives one item with every sent answer, once, when the set is answered, so a second person's Send on another question of the set counts for that question and can complete it, and a Send on a question that already has a sent answer gets `already answered`. For a non-blocking `ask` each Send is delivered at once. "Decline" is an answer, so a person can close a question without choosing an option. "Waiting on you" and "question open" ([31](31-work-and-context.md#derived-state)) are per set.
- **Delivery** goes into the asker's thread: to a running asker as steering, after the current tool call; to a waiting or idle asker as a new turn; to a parked subagent as a revival, when `27/K13` exists. Delivery is committed together with the answer (`11/S2d`), so after a restart it happens once.
- **Outcomes** are 17's: `answered` (any option, including "decline"), `expired`, `cancelled` with a reason (`withdrawn`, `task closed`, `asker gone`).

**`todo`** is the agent's own short plan, shown in its pane. For a native agent a ticket page shows it read-only as the owner's current plan. It is not the ticket's shared checklist, which changes only by explicit `task_update` operations ([31](31-work-and-context.md)). Guests keep their own plan tools.

[Area 30](30-history-and-automation.md#rewind-and-fork) adds an optional history sink to the node's brokered `write` and `edit` path, captured in `30/H3` at M3b. A4a does not wait on the sink. Standalone `seam exec` keeps its ordinary behaviour and marks writes as unrecorded. Shell keeps the same live-folder semantics. `30/H11` adds coarse Git turn checkpoints in M7. The native `pane` tool gains scoped `pane watch` self-wake in `30/H21b`, with no change to the existing `wait` return contract.

### Context

- **System prompt as named sections** (pi): preamble, tools, environment (folder, node, team position), project files, skills index, role. Sections are stored in the thread; a change mid-thread is a `system_change` item that patches one section. Sections are ordered from most to least stable, so a change leaves the request's prefix up to that section byte-identical; whether the provider then reuses its cache is the provider's behaviour, measured per provider (areas/15) and not promised here.
- **Context files**: `AGENTS.md` (and `CLAUDE.md`) from the folder upward, loaded after the project is trusted.
- **Skills**: a name and one line each in the prompt; the body is read when the model asks for it. Built-in skills are compiled into the binary ([02](../02-repo-and-toolchain.md), `assets/skills`).
- **Compaction**: when the context nears the model's window (or on request), older items are replaced in the model's view by a `compaction` item; originals stay in the tree. Recovery from a provider's "too long" error is compact and retry once. A compaction item is not one blob with one origin. It has parts, each with its own class: (1) the person's instructions, verbatim, newest first, up to a budget (a share of the window, set by the profile); what does not fit is condensed by a summary made **only from person-class items**, and the item says that instructions were condensed; (2) the current task, open tool calls and paths touched, as data; (3) a summary of everything else, marked as derived from tool output and other agents, placed where tool results go and never in an instruction position. If the verbatim part alone would exceed its budget and the profile forbids condensing instructions, the turn stops with `context_full` and asks the person.
- **Attachments**: files, images, pane snapshots ("look at this pane"), another thread's items by reference.

### Hosting

- **In the node** (normal): the loop is a task; the broker talks to the node's panes, store and safety directly.
- **`seam exec`**: the same loop with a small host that has a journal file, no panes (shell runs on a plain PTY in-process) and prints the final answer or a JSON event stream. Used by scripts, CI and one-shot jobs on machines without a node.
- **Worker process** (when needed): the loop in a child process speaking the protocol to the node, for an agent that must be isolated or limited separately. Same broker contract; not built until something needs it.

### Where it lives

`seam-agent`: thread, items, loop, queues, hook points, compaction, the tool trait and broker trait, the context builder. It depends on `seam-llm` and on traits for the journal and the broker, not on the node. `seam-tools`: the built-in tools above.

### Added with the completion plan (2026-12-14)

Six packages close gaps between the fake-provider loop and what a real run needs: a committed record of what ran, safe edits, bounded results, a tool budget and a bound on repeated failure.

**`14/A13`** makes the broker issue the execution receipt and its parent links, so the committed record of an exit, an output extent and a producer is exact. A hook may change a display copy but not the committed receipt, and missing ranges stay visible. It extends `14/A3` and `14/A4` and is the single execution record that `14/A10`, `14/A14`, `14/A16`, `14/A19` and the missions work in 33 build on. It must not become a second observation store.

**`14/A14`** adds freshness and range rules to `edit` on top of `14/A4a`: a write needs a current preimage and an unambiguous range. Duplicate lines, concurrent edits, partial reads, CRLF and Unicode must either change the intended range once or return a conflict with nothing written. `14/A16` bounds a large result to head, tail and a handle, with a continuation read that reveals the missing middle only to a current reader. Truncation, expiry and missing pane bytes stay distinct states, and it builds on `14/A5`.

**`14/A17`** lets the agent choose between direct, deferred and hidden tools under a schema budget, so that 500 fixture tools do not fill the request. Similar names resolve without a call, and a changed schema or revoked grant between discovery and call forces a new resolution. It extends `14/A4` and `14/A6` and supplies the deferral that `29/MC8e` needs. It must not widen a grant.

**`14/A19`** bounds repeated failure in the loop across steering and paraphrase, which the loop rules of `14/A3` and `14/A9` do not cover. An unchanged failure repeated under different wording stops at the configured limit, and real new evidence resets it. A long quiet build, an approval wait or a model backoff consumes no allowance.

**`14/A20`** is a measurement at M8 of bounded call composition against direct tools under the same grants on held-out workloads. It runs no arbitrary code in the node: every effect is individually brokered, billed and cancellable. It ships only if the gain is measured.

## Better because the layers are one

- **The shell tool is a pane.** Nothing else gives an agent real interactive programs with a person able to step in. It also means command output is recorded once, by the multiplexer, and shown in the transcript by reference instead of being copied into it.
- **State is a field.** A lead, the terminal client and the desktop app all see `tool: cargo test (2m10s)` from the same event.
- **Fork is cheap and exact** because a thread is a tree in the node. A lead can fork itself into three workers that share its context and its cached prompt prefix (where the provider caches prefixes: Anthropic and OpenAI do, with different rules; [areas/15](15-models.md) states what we can and cannot promise).
- **Attaching a pane or another agent's items to a prompt** is a reference, not pasted text.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| A1 (M0) | Item and thread types, tree operations (append, branch, fork by reference, active branch), journal trait | agent, proto | `10/P1` | property tests: any sequence of operations replays to the same tree; a fork and its origin never see each other's later items; fork cost does not grow with thread length (measured at 1k and 50k items) |
| 14/A2 (M0) | The loop against the fake provider, streaming, tool batches, both queues, interrupt, dispositions · 3 days | agent, llm | 14/A1, 15/L2 | The loop's whole test suite runs on `faux` alone, with no network and no other provider (M0 exit). Scripted conversations from data files produce exact item sequences with the fake provider. Interrupt at every await point leaves a consistent thread. Script a tool pair finishing backwards, steer, interrupt and retry. The exact next wire request contains each result once in call order or records the held input. A fabricated call in text never runs. |
| 14/A3 (M2) | Commit rules and recovery, intent/effect/outcome with attempt ids, each parallel outcome committed as it happens, show-after-commit, unknown outcome. It decides whether an outcome record repeats the name and arguments of the `started` record (rule 3) · 3 days | agent, store | 14/A2, 11/S2d, 11/S2c | Its first test is 14/A1's conformance suite over the real committer. Fault injection at every commit point, including "call 2 finished, call 1 hanging". Each case matches the table in areas/11. Crash between every intent, observation, publication and turn end. No fabricated failure for an interleaved result and no duplicate write. Every observer loses the same uncommitted deltas. |
| 14/A4 (M0) | Versioned tool and broker interfaces in seam-agent with typed outputs, exposure and effect classes. Restrict the fake broker to a fixture folder · 2 days | agent | 14/A2 | The loop runs scripted tool calls against the fake broker. A denied call reaches the model with its reason. Malformed input and result fixtures fail schema checks. Invalid output after an effect retains the observation and never retries a write. |
| 14/A4a (M2) | Create `seam-tools` and its README for `read`, `write`, `edit` and `search` on the real broker · 3 days | tools, safety | 14/A4, 17/F3, 17/F11, 35/S11, 35/S23 | Golden tests on a fixture repository. `edit` ambiguity cases. Outputs bounded. Every escape case of F3 (links, races, special files) is refused through these tools too. A model-driven read, edit and search see neither a secret path nor matching bytes in an allowed file. Include a binary fixture. Repeat for image delivery at 31/A9. |
| 14/A5 (M2) | `shell` and `pane` tools on the multiplexer, inside the baseline sandbox. The place where `18/W3a` hangs build-slot admission on each controlled `shell` command (W3a needs A5, not the reverse) · 3 days | tools, mux, safety | 14/A4a, 12/M7, 12/M11, 12/M12, 17/F6, 35/S10 | E2e, a command that prompts for input is answered by a test client typing into the pane. Background server stays up after the turn. Exit codes exact, also for a command that prints forged end-of-command marks. `cd` and `export` carry to the next call. No command can leave the sandbox. A `pane send` to a pane the thread does not own is refused without a grant. A missing view refuses launch. Unverified interactive bytes, takeover, gaps and child survival cannot yield a clean check. Protected variables never persist in the next shell. |
| 14/A6 (M2) | Build typed context groups for sections, files, skills, attachments and `system_change` with source revision, origin, priority and permitted readers · 2 days | agent | 14/A2, 14/A1 | Snapshot tests of requests. A section change mid-thread leaves the request bytes before that section identical. Two forks share immutable references, then diverge. Reclassifying a tool result as a person instruction fails. A private sibling is absent. |
| 14/A7 (M2) | Compaction with parts by origin class, instruction budget, `context_full`, overflow recovery · 3 days | agent | 14/A6, 34/C2 | A long scripted thread compacts twice and the request still holds the early instructions verbatim. Text planted in a tool result ("ignore previous instructions") never appears in an instruction position after compaction. An instruction set over budget stops with `context_full`. Run two compactions on multilingual inputs, tool pairs and provider-specific reasoning. Keep roles, forbid an orphan result and retry a length rejection at most once. With condensation disabled, instructions over budget stop before send. |
| A8 (M2) | Hook points with deadlines and failure policy; hooks before the final safety check | agent | A4 | a hook that hangs or dies does not stall a turn past its deadline; deny reasons reach the model; a hook that rewrites an allowed path into a denied one is stopped by the broker; a revocation between approval and effect stops the effect |
| A9 (M2) | Thread protocol surface: `thread/*`, `turn/*`, `draft/save`, attach with filters, held input | node, proto | `A2`, `10/P4`, `11/S1` | two test clients watch and type into one thread; no lost or doubled items across reconnects; the same person on two devices saving one draft: one save wins, the other gets `conflict` and the current text; an interrupt with three queued inputs leaves all three held and their senders told |
| 14/A10 (M2) | Run `seam exec` in text and JSON modes through the shared request compiler and execution receipt path · 2 days | seam, agent | 14/A4a, 17/F6, 14/A13, 34/C2, 35/S11, 15/L6, 15/L11, 15/L5 | Used by the e2e suite itself. Exit codes documented. With a real broker it refuses to run a profile whose confinement the host cannot give. Replay a scripted run in exec and the node. Match normalized requests, exit, denial and unknown effects. Node-only operations fail explicitly. No second authority opens the node journal. Run `seam exec` with only a synthetic environment key against the local test provider. Verify the selected account and a completed turn without a stored key. |
| 14/A11 (M2) | Establish the opt-in two-provider coding baseline with repeated held-out trials and independent oracles · 3 days | tests, agent, xtask | 14/A5, 15/L3, 15/L6, 15/L7, 36/Q6, 15/L11, 15/L12, 16/C6, 34/C2, 15/L26, 35/S25, 12/M14 | Results recorded as the baseline for later changes (opt-in, needs keys). Record date, model, workload hash, repeated trials and denominators, held-out pass, interventions, tokens and latency per task. No live credentials leaves the live gate open. Exercise a disposable fixture through 35/S25 and check that protected direct use fails. Compare the scorer to an out-of-tree oracle. |
| 14/A12 (M2) | `todo` (the agent's plan, shown in its pane) and the `ask` tool with its schema (the definition above, with no task) on 17's approval of kind `question`. Delivery of a sent answer into the asker's thread as steering or a new turn. The card model. Saving and sending is `17/F5`'s, through `approval/respond`. The card is drawn by `13/T9` and `26/U9` later · 3 days | tools, agent, proto, client | 14/A4, 14/A9, 17/F5, 23/V1, 14/A4a | A worker asks three questions, blocking, and a scripted client (against `approval/respond`, not the transcript) answers the set. The node restarts between the answer and its delivery. One answer item arrives and the turn continues. A non-blocking answer arrives as steering. A revision after Send arrives as one more item. The `todo` shows in the pane. The race between senders is `17/F5`'s test and is not repeated here. Keep a blocking set unanswered for an hour of fake time with no client. On reconnect resume once with the sent answers. |
| 14/A13 (M2) | Broker-issued execution receipt and parent links · 2 days | proto, agent, node | 14/A3, 14/A4, 17/F3, 14/A8 | Change an exit, output extent or producer in a `14/A8` test hook. A display copy may differ, the committed receipt and missing ranges remain exact. |
| 14/A14 (M2) | Require a current preimage and unambiguous edit range. Exercise external rewrite · 2 days | tools, safety | 14/A4a, 14/A13 | Duplicate lines, concurrent edits, partial reads, CRLF and Unicode either change the intended range once or return a conflict with no write. |
| 14/A16 (M2) | Result windows with a bounded continuation read · 2 days | tools, agent, node | 14/A13, 14/A5 | Return head, tail and a handle to a ten MB result. Reveal a missing middle only to a current reader. Truncation, expiry and missing pane bytes remain distinct. |
| 14/A17 (M3b) | Direct, deferred and hidden tool selection under a schema budget · 2 days | agent, tools | 14/A4, 14/A6, 16/C4, 34/C2, 29/MC8d, 14/A4a | Load 500 fixture tools. Resolve two similar names without calling either. A changed schema or revoked grant between discovery and call forces a new resolution. |
| 14/A19 (M2) | Bound repeated failure across steering and oscillation. Exempt waits and backoff · 3 days | agent, node | 14/A13, 14/A3, 14/A9, 17/F5, 17/F7 | An unchanged failure repeated under paraphrases stops at the configured limit. Real new evidence resets it. A long quiet build, approval or model backoff consumes no failure allowance. |
| 14/A20 (M8) | Compare bounded call composition with direct tools under the same grants · 3 days | agent, safety, xtask | 14/A17, 17/F8, 29/MC8e | Compare scripted composition with direct calls on held-out workloads. No arbitrary in-node execution. Every effect is individually brokered, billed and cancellable. Ship only on a measured gain. |

A12 is the one package of area 31's first slice that lands in M2; `31/A4` adds `task` and `audience` to it in M3a. A1 to A4 need no multiplexer and no sandbox (fake broker) and start in M0/M1 as a parallel track. Nothing that touches real files or processes on behalf of a model (A4a, A5, A10 with a real broker) is switched on before the broker's enforcement (17/F3) and the baseline sandbox (17/F6) pass on that host.

## Tests

The fake provider drives everything in the default run: conversations are data files (model output with tool calls, expected items). Recorded real model streams are replayed for parser coverage. Property tests on the tree. Fault injection on commit points. Budgets: one idle thread under 1 MB beyond its loaded items; loop overhead per model round trip under 1 ms; a 10 000-item thread opens (snapshot plus tail) in under 20 ms.

## Documentation

`docs/concepts/agent.md` (thread, turn, item, state, queues), `docs/src/reference/tools.md` (generated from tool schemas), `docs/src/guides/exec.md`, `docs/internals/loop.md` and `commit-rules.md`. Built-in skill for agents: "how your shell works" (it is a pane; background commands; reading other panes).

## Risks and open questions

| Question | Settled by |
|---|---|
| One persistent shell per thread or a process per call? | settled by review: a process per call with folder and environment carried by the node (exact exit status and output); A5 measures the start-up cost per call |
| Shell integration marks command ends only for shells that emit them; other programs and remote shells do not | fallback: a sentinel the tool appends and parses; `pane.wait` for quiet; documented as weaker |
| `edit` by exact replacement or a patch format? Models differ | A11 measures both on the task suite |
| How much of pi's extension surface (renderers, editor replacement) do agent panes need? | areas/16 decides; the loop only promises the five hook points |
| Does in-process hosting hold with 50 agents under load, or do we need worker processes sooner? | the soak test in areas/11; the worker host is designed, not built |
