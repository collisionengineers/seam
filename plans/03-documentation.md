# 03 · Documentation

How everything is written down, for three kinds of reader: a person using Seam, an agent using Seam, and a person or agent building Seam. The rule that drives the rest: **a feature is not done until its documentation is, and wherever a document can be generated from the code, it is.**

## The three readers

| Reader | Needs | Gets it from |
|---|---|---|
| A person using Seam | how to start, the concepts, how to do a thing, what a setting means | the book (`docs/`), `seam help`, the views themselves |
| An agent using Seam (ours or a guest) | what tools exist, how to lead a team, how its shell works, what it may not do, the traps | **built-in skills and tool descriptions compiled into the binary**, served on demand; never a web page it has to find |
| A builder (person or agent) | architecture, the contracts between crates, decisions and their reasons, how to test, what is planned | `docs/src/internals/`, `docs/src/decisions/`, crate READMEs, rustdoc, `AGENTS.md`, these plans |

The second row is a lesson from tmux-controller: facts an agent needs go into the skills the agent loads, not into a note for the user. Here the skills ship inside the binary, so every node has the documentation that matches its own code. On a mesh with mixed versions, what a remote node can do is what that node reports (its version and capabilities are shown), not what the local skill text says.

## Where things live

```
docs/src/                      an mdBook (mdBook is Rust; built by `xtask docs`)
├─ index.md                    what Seam is, in one page
├─ start/                      install, first session, first agent, first team, second machine, desktop app
├─ concepts/                   one page per concept: node, panes, agent, teams, safety, mesh, protocol, storage
├─ guides/                     tasks: lead a team, review with another model, run a workflow, add a machine,
│                              write an extension, write a profile, use guests, record and replay, back up a node …
├─ reference/                  GENERATED unless marked
│   ├─ cli/                    every command and flag            ← from the clap definitions
│   ├─ protocol/               every method, event, type, error  ← from seam-proto
│   ├─ config/                 every setting, default, scope     ← from the config types
│   ├─ tools/                  every built-in tool and schema    ← from the tool definitions
│   ├─ profiles/  workflows/   every shipped profile, workflow   ← from assets/
│   ├─ keys/                   default key tables                ← from assets/keys
│   ├─ files.md                every file the node writes        ← partly generated
│   └─ from-tmux.md            tmux command → Seam equivalent (hand-written, from research/tmux-commands.md)
├─ internals/                  for builders: architecture, each crate's contract, the loop, commit rules,
│                              the emulator, the sandbox, the path layer, the platform layer, testing
├─ decisions/                  one short record per decision: context, options, choice, consequences, date
└─ parity.md                   the tmc 0.2.0 function list with the status of each row (from research/tmc-today.md)

assets/skills/                 built-in knowledge for agents (compiled in)
crates/*/README.md             what the crate is for, what it must not depend on, where its tests are
AGENTS.md                      rules for agents working on this repository; short, points into docs/src/internals
CHANGELOG.md                   per release, written for users
plans/                         these plans; see "From plan to documentation"
```

## What the book may contain

The book uses a small, portable dialect so its check can reject broken pages and it can be read from disk. Each chapter appears once in the table of contents and names a Markdown file under `docs/src`; a draft entry has no file. Names use ASCII letters, digits, dots, underscores and hyphens, with lower-case extensions. Static HTML and symbolic links under `docs/` are not allowed.

The only directive is a whole-file include. Every unescaped directive opening must start such an include. Its file must resolve inside the repository, outside `target/`, `.git/` and `references/`. Includes may use source files elsewhere in the repository; included Markdown fragments live outside `docs/` because each Markdown file there is a chapter. The check refuses cycles and partial includes.

Navigation links use relative book files or existing fragments, or external HTTP, HTTPS and mail addresses. HTTP and HTTPS addresses must name a host. Empty targets, root-relative paths, backslashes, directories and empty fragments are refused so links work from disk. Fragments are checked on HTML and SVG pages.

Under `docs/src`, only Markdown and PNG, JPEG, GIF and WebP images are allowed. Raw HTML is limited to `a`, `img`, `br`, `em`, `strong`, `code`, `kbd`, `sub` and `sup`; attributes are limited to `id` and `title`, `href` on links, and `src` and `alt` on images. A data address is allowed only as an image source with a raster media type. Source CSS, scripts, custom themes and preprocessors are refused. The configuration is allowlisted; search and runnable playgrounds are disabled. Summary titles are plain text. Resources use relative book files or allowed image data addresses, never the network. Resource fragments are checked on HTML and SVG pages. The built book has no 404 page or base element. Each emitted file must be a checked page, an allowed source image, a byte-identical static file from an empty book with the same configuration, or mdBook's chapter-derived table of contents script.

## Generated reference

`xtask docs` regenerates everything under `docs/src/reference/` marked as generated and builds the book. `xtask check-generated` runs in CI and fails when the committed files differ from what the code produces. So:

- a new command, flag, protocol method, setting or tool **cannot merge without its reference page**, because the page is its doc comment. A generator would happily print an empty comment, so `check-generated` also compares the *running* program with the pages: every method the node registers, every command the binary accepts, every setting and every tool must appear, with a non-empty description and, for methods, its permission, whether it takes a key, and its errors. The conformance tests ([areas/10](areas/10-protocol.md)) are what check that those statements are true;
- the doc comment is therefore reviewed like code: one sentence saying what it does, then what a caller needs to know (errors, permissions, idempotency).

## Built-in documentation for agents

| Piece | What | How an agent gets it |
|---|---|---|
| Tool descriptions | one or two sentences and the schema per tool | in every request, from the tool definition (the same text as `reference/tools`) |
| Skills | `SKILL.md` files with a name, a one-line description and a body: `lead-a-team`, `delegate`, `workflows`, `profiles`, `your-shell-is-a-pane`, `other-machines`, `guests` (one section per vendor CLI with its traps), `safety-and-approvals`, `cleanup`, `setup` | the names and one-liners are in the prompt; the body is read when needed (`skill` tool or `seam skill show <name>`) |
| `seam help <topic>` and `seam docs <page>` | the book's concept, guide and reference pages, compiled in and compressed; if they cost more than about 1 MB of the binary, the long guides stay out and `seam docs` says where the full book is | a shell command; works offline and on any node |
| Role instructions | the prompt sections of each shipped profile | part of the profile; shown by `seam profile show` |

The six skills of tmux-controller (start, agent-teams, delegate, team-workflows, agent-profiles, setup) are the starting text for these, and their six names stay findable as aliases, so a guest or a habit that asks for `agent-teams` gets `lead-a-team`; `research/tmc-today.md` lists what each teaches. Each is rewritten for the native path when its area is built and keeps a "guests" part where the old behaviour still applies.

Skills are tested: a small set of scripted tasks per skill is run with a real model in the nightly opt-in suite ("given only the built-in skills, can a lead create a team, hand out two tasks, collect and shut down"), and a failure is a documentation bug.

## Style

One style for the book, the skills, the plans, commit messages and error messages:

- Plain words and short sentences. Say what a thing does before how it works.
- One term per concept, used the same everywhere; the list is `00-vision.md`, "The words we use", which becomes `docs/src/concepts/words.md`.
- Every guide starts with what the reader will have at the end and ends with how to check it worked.
- Error messages say what happened, why, and the exact command or setting that fixes it. `seam doctor` output follows the same rule.
- Examples are real: a command block marked as runnable is run by a doc test against a scripted node in a temporary home with no network and no outside effect (`xtask docs --test`), and its expected output or error is checked. Blocks that cannot be run that way (interactive, administrative, on another machine) are marked as illustrations and at least parsed against the command definitions.
- No statement about performance or safety without the measurement or the test that backs it.

## From plan to documentation

Each area plan has a "Documentation" section naming its pages. When an area's milestone starts:

1. Its plan's "Design" section becomes the first draft of the `concepts/` and `internals/` pages (moved, then kept current; the plan file then shrinks to its work packages and open questions).
2. Each work package's pull request includes the pages or skill text it touches. Review checks this the same way it checks tests.
3. A decision taken during the work gets a record in `docs/src/decisions/` (five to fifteen lines). The spikes named in the plans write theirs with the measurements.
4. When the milestone ends, a person follows the `start/` and `guides/` pages for that area on a clean machine; what they trip over is fixed before the milestone is called done.
5. Guides that people will read when something has gone wrong are written by hand, reviewed by a person, and rehearsed: moving from tmux-controller 0.2 (both engines side by side, what is not retried automatically, how to go back, what stays with 0.2: [areas/25](areas/25-migration.md)); repairing a store; an effect whose outcome is unknown; gaps in recordings; what a sandbox cannot enforce on a given machine. The migration guide has a compatibility table per version and is followed once by a real person with a clean home and both engines before M4 is called done.

## Per feature area

| Area | Concept and guide pages | Generated | Skill text |
|---|---|---|---|
| 10 protocol | concepts/protocol, guides/writing-a-client | reference/protocol | — |
| 11 node and store | concepts/node, concepts/storage, guides/backup-and-move, internals/store | reference/files | setup |
| 12 multiplexer | concepts/panes, guides/sessions-windows-panes, guides/shell-integration, internals/emulator | reference/keys, from-tmux | your-shell-is-a-pane |
| 13 terminal client | start/first-session, guides/keys-and-themes | reference/keys | — |
| 14 agent core | concepts/agent, guides/exec, internals/loop, internals/commit-rules | reference/tools | your-shell-is-a-pane |
| 15 models | guides/models-and-keys, internals/providers | reference/config (models) | profiles (choosing models) |
| 16 config and extensions | concepts/configuration, guides/write-a-profile, guides/write-an-extension | reference/config | profiles |
| 17 safety | concepts/safety, guides/approvals, internals/sandbox | reference/modes, reference/rules | safety-and-approvals |
| 18 orchestration | concepts/teams, concepts/worktrees, guides/lead-a-team, guides/workflows, guides/worktrees-and-cleanup (hand-written and rehearsed, rule 5 above) | reference/profiles, reference/workflows, parity, the `worktree` and `host capacity` commands, methods, tools and settings | lead-a-team, delegate, workflows, cleanup |
| 19 guests | guides/guests (one section per vendor) | — | guests |
| 20 mesh | concepts/mesh, guides/pair-a-device, guides/run-coordinator-relay, guides/named-ports | reference/protocol (mesh) | other-machines |
| 21 ssh | guides/add-a-machine, guides/ssh-into-a-node | — | other-machines |
| 22 desktop | start/desktop, guides/desktop | reference/desktop-keys | — |
| 23 interface | guides/watching-a-team, guides/recording-and-replay | reference/views | lead-a-team (reading state through tools) |
| 24 windows | guides/windows, internals/platform-layer | — | — |
| 25 migration | guides/moving-from-tmc-0.2 (rehearsed), reference/compatibility | parity | — |
| 26 interaction | start/first-session, start/first-agent, guides/mouse, guides/connect, reference/from-tmux | reference/commands, reference/actions, reference/keys | — (the hints line and the menu are the documentation) |

## Work packages

The table below describes the work. The rows that `cargo xtask check` reads, with milestone and needs for each (`03/X1` to `03/X10`), are in the second table of [areas/36](areas/36-qualification-release-support.md#work-packages): a change is made there. `03/X8` (#80), `03/X9` (#81) and `03/X10` were added after this table was written and are defined only there.

| ID | Package | Done when |
|---|---|---|
| X1 | Book skeleton with the folder layout above, `xtask docs`, CI build | the book builds from an empty workspace; the check enforces [what the book may contain](#what-the-book-may-contain) |
| X2 | Generators: CLI, protocol, config, tools, actions and commands; `xtask check-generated` in CI, including the comparison with what the running program registers | changing a doc comment without regenerating fails CI; a method registered without a description or permission fails CI |
| X3 | Doc-test runner for blocks marked runnable, in an isolated temporary home; parser check for illustration blocks | one page with a tested example, one with a tested expected error, one illustration that fails the check when its flag is misspelled |
| X4 | Skills compiled into the binary, `seam skill list/show`, `seam help`, `seam docs` | works with no network and no files beside the binary |
| X5 | `docs/src/decisions/` template and the first records: the decisions in [05](05-decisions.md) | each settled decision has its record |
| X6 | `AGENTS.md` and crate README template | an agent given only the repository can find the rules for a change in any crate |
| X7 | `parity.md` seeded from `research/tmc-today.md` §3: per row the owner area, the milestone, the deterministic test that closes it and, where a vendor's CLI is involved, the dated live result with version and platform | every row has an owner area, a milestone and a named test; a row cannot be marked closed while its test is skipped |
