# 14 · The agent core

Our own agent: the loop, threads, tools, context and compaction. When this area is finished, `seam` opens an agent that reads, edits and runs commands in a project, keeps working when the terminal closes, can be watched and typed to from several clients, and can be started headless with `seam exec`. Roles, teams and guests build on it; none of them is in it.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| Thread, turn, item; threads as trees; fork and branch | Model-written code that calls tools ("code mode", from pi and Codex) | A mode per role in code |
| The loop with steering and follow-up queues, interrupt, hook points | Automatic long-term memory across threads | Extensions inside the agent's address space |
| Built-in tools: `read`, `write`, `edit`, `search`, `shell`, `pane`, plus `ask` (a question to a person) and `todo` | Image and audio input beyond attached files | |
| Context: system prompt as named sections, context files, skills on demand, attachments | A patch-format edit tool beside `edit` if models do better with it | |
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

### Tools

A tool is a Rust trait: name, schema (generated from a type), properties (`read_only`, `parallel_safe`, `replay`, `needs: [capabilities]`), and `run(ctx, args) → stream of updates, then a result`. `ctx` is the **broker**: the only way a tool touches files, processes, panes, the network or other agents, and it carries the agent's capability set. Tools never call the OS themselves: for files the broker hands out directory handles already confined to the allowed roots, not paths ([areas/17](17-safety.md)). Built-in tools are part of the node's trusted code and are reviewed as such; this rule is what the review checks, and a lint forbids the OS and file APIs in `seam-tools` outside the broker module.

| Tool | Does | Notes |
|---|---|---|
| `read` | file or range, images as attachments | bounded output with "more at line N" |
| `write` | create or replace a file | shows as a diff item |
| `edit` | exact replacement(s) in a file | fails loudly when the text is not unique or not found |
| `search` | file names and contents | in-process (the `ignore` and `grep` crates), no child process; walks only through directory handles the broker gives it, and does not follow links out of them |
| `shell` | run a command | **runs in a terminal pane** owned by the thread, hidden unless someone opens it. Each call is its own process, started by the node in that pane; the exit code is the process's, and the output is the pane's bytes between its start and its exit (with any gap reported), so neither can be forged by what the command prints. Returns that output and the exit code. Options: `background` (returns at once with the pane's address), `timeout`, `stdin`. A long command can be watched, typed into or taken over by a person. The working folder and the environment last between calls because the node carries them: each command runs under a small wrapper that reports the folder and exported variables it ended with on a private descriptor. Every process is inside the agent's sandbox, and **every command line is checked by the broker before it starts**. A `background` command keeps its pane and is not a standing shell: typing into it later is a `pane send`, checked as such |
| `pane` | `read` a pane as text with cursor, `send` keys or text, `wait` for a pattern, for quiet or for the command to end | how the agent uses full-screen programs and background commands ([areas/12](12-multiplexer.md)). Scope: the thread's own panes by default. Reading or typing into any other pane needs a grant naming it (`panes.read`, `panes.input`), because typing into a pane is acting with that pane's rights; `send` to a pane whose shell is at a prompt is checked as a command, like `shell`. Refused while a person holds the pane's input lease |
| `ask` | put a question with choices to a person | answered from any client; the turn waits |
| `todo` | the agent's own short plan, shown in its pane | |

Team tools (`spawn`, `send`, `wait`, `task_*`…) are registered by `seam-team`, web tools by extensions and MCP calls through [29](29-mcp.md). A profile lists which tools a thread sees. How a tool is exposed follows pi's taxonomy (`ToolExposure`, five values): we use `direct`, `deferred` (described in one line, schema loaded when first needed) and `hidden` in version 1; `model-only` and `codemode` come with code mode, later.

[Area 30](30-history-and-automation.md#rewind-and-fork) extends the node's brokered `write` and `edit` with before-images and post-effect versions in the intent/outcome path. A fork with restored files refers to the selected item and its retained workspace anchor. The existing conversation-only branch still keeps the original prefix by reference. The shell uses the original command-pane evidence and adds a reversible file result only for a qualified staged workspace under `30/H12` and `30/H12a`. Outside or unknown effects stay visible on their tool items.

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

## Better because the layers are one

- **The shell tool is a pane.** Nothing else gives an agent real interactive programs with a person able to step in. It also means command output is recorded once, by the multiplexer, and shown in the transcript by reference instead of being copied into it.
- **State is a field.** A lead, the terminal client and the desktop app all see `tool: cargo test (2m10s)` from the same event.
- **Fork is cheap and exact** because a thread is a tree in the node. A lead can fork itself into three workers that share its context and its cached prompt prefix (where the provider caches prefixes: Anthropic and OpenAI do, with different rules; [areas/15](15-models.md) states what we can and cannot promise).
- **Attaching a pane or another agent's items to a prompt** is a reference, not pasted text.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| A1 | Item and thread types, tree operations (append, branch, fork by reference, active branch), journal trait | agent, proto | areas/10 P1 | property tests: any sequence of operations replays to the same tree; a fork and its origin never see each other's later items; fork cost does not grow with thread length (measured at 1k and 50k items) |
| A2 | The loop against the fake provider: streaming, tool batches, both queues, interrupt, dispositions | agent, llm | A1, areas/15 L1 | scripted conversations (data files) produce exact item sequences; interrupt at every await point leaves a consistent thread |
| A3 | Commit rules and recovery: intent/effect/outcome with attempt ids, each parallel outcome committed as it happens, show-after-commit, unknown outcome | agent, store | A2, areas/11 S2d | fault injection at every commit point, including "call 2 finished, call 1 hanging"; each case matches the table in areas/11 |
| A4 | Tool trait and the broker *interface* (defined in `seam-agent`; the fake broker for tests allows a fixture folder only) | agent | A2 | the loop runs scripted tool calls against the fake broker; a denied call reaches the model with its reason |
| A4a | `read`/`write`/`edit`/`search` on the real broker | tools, safety | A4, `17/F3`, `30/H3` | golden tests on a fixture repository; write/edit publish the captured before-image with intent before changing files; `edit` ambiguity cases; outputs bounded; every escape case of F3 (links, races, special files) is refused through these tools too |
| A5 | `shell` and `pane` tools on the multiplexer, inside the baseline sandbox | tools, mux, safety | A4a, areas/12 (pane core, command blocks, `pane/wait`), areas/17 F6 | e2e: a command that prompts for input is answered by a test client typing into the pane; background server stays up after the turn; exit codes exact, also for a command that prints forged end-of-command marks; `cd` and `export` carry to the next call; no command can leave the sandbox; a `pane send` to a pane the thread does not own is refused without a grant |
| A6 | Context builder: sections, context files, skills index, attachments, `system_change` | agent | A2 | snapshot tests of requests; a section change mid-thread leaves the request bytes before that section identical |
| A7 | Compaction with parts by origin class, instruction budget, `context_full`, overflow recovery | agent | A6 | a long scripted thread compacts twice and the request still holds the early instructions verbatim; text planted in a tool result ("ignore previous instructions") never appears in an instruction position after compaction; an instruction set over budget stops with `context_full` |
| A8 | Hook points with deadlines and failure policy; hooks before the final safety check | agent | A4 | a hook that hangs or dies does not stall a turn past its deadline; deny reasons reach the model; a hook that rewrites an allowed path into a denied one is stopped by the broker; a revocation between approval and effect stops the effect |
| A9 | Thread protocol surface: `thread/*`, `turn/*`, `draft/save`, attach with filters, held input | node, proto | A2, areas/10 P4 | two test clients watch and type into one thread; no lost or doubled items across reconnects; the same person on two devices saving one draft: one save wins, the other gets `conflict` and the current text; an interrupt with three queued inputs leaves all three held and their senders told |
| A10 | `seam exec` and JSON mode | seam, agent | A4a, areas/17 F6 for anything but the fake broker | used by the e2e suite itself; exit codes documented; with a real broker it refuses to run a profile whose confinement the host cannot give |
| A11 | First real-model runs: a task suite on a fixture repository with two providers | tests | A5, areas/15 L3 | results recorded as the baseline for later changes (opt-in, needs keys) |

A1 to A4 need no multiplexer and no sandbox (fake broker) and start in M0/M1 as a parallel track. Nothing that touches real files or processes on behalf of a model (A4a, A5, A10 with a real broker) is switched on before the broker's enforcement (17/F3) and the baseline sandbox (17/F6) pass on that host.

## Tests

The fake provider drives everything in the default run: conversations are data files (model output with tool calls, expected items). Recorded real model streams are replayed for parser coverage. Property tests on the tree. Fault injection on commit points. Budgets: one idle thread under 1 MB beyond its loaded items; loop overhead per model round trip under 1 ms; a 10 000-item thread opens (snapshot plus tail) in under 20 ms.

## Documentation

`docs/concepts/agent.md` (thread, turn, item, state, queues), `docs/reference/tools.md` (generated from tool schemas), `docs/guides/exec.md`, `docs/internals/loop.md` and `commit-rules.md`. Built-in skill for agents: "how your shell works" (it is a pane; background commands; reading other panes).

## Risks and open questions

| Question | Settled by |
|---|---|
| One persistent shell per thread or a process per call? | settled by review: a process per call with folder and environment carried by the node (exact exit status and output); A5 measures the start-up cost per call |
| Shell integration marks command ends only for shells that emit them; other programs and remote shells do not | fallback: a sentinel the tool appends and parses; `pane.wait` for quiet; documented as weaker |
| `edit` by exact replacement or a patch format? Models differ | A11 measures both on the task suite |
| How much of pi's extension surface (renderers, editor replacement) do agent panes need? | areas/16 decides; the loop only promises the five hook points |
| Does in-process hosting hold with 50 agents under load, or do we need worker processes sooner? | the soak test in areas/11; the worker host is designed, not built |
