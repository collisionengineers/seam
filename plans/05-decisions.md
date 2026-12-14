# 05 · Decisions

Three lists: what only the owner can decide, what the plan has decided (with the reason and who argued what), and what a spike will decide. When the build starts each entry becomes a short record in `docs/decisions/`.

## For the owner

### Answered on 2026-12-05

The owner answered all sixteen questions. Thirteen followed the recommendation; O4 is put off to M1, O15 goes further than recommended, and O3, O6, O13 and O15 came with notes that change the plan. The name was settled the same day: **Seam**.

| # | Question | Answer | What follows |
|---|---|---|---|
| O1 | Install the build tools on this machine? | **Yes.** | First package of M0: `rustup` for this user with the pinned toolchain, the system packages through apt, the cargo tools ([02](02-repo-and-toolchain.md)). Nothing is installed before M0 is started. |
| O2 | Where does the code live, and what is it called? | **Its own private repository in the same organisation. The name is Seam.** | Repository `seam`, binary `seam`, crates `seam-*`, homes `~/.config/seam` and so on. `tmc` stays a working alias through the migration, because the plugin, its 36 tool names and habits depend on it ([25](areas/25-migration.md)). |
| O3 | What does "all Rust, no exceptions" mean for code we do not write? | **Survey first, then the owner decides.** With the note: connecting must be easy and seamless; the owner wants full control to optimise every element and worries that anything not Rust is slower; "if that's not Rust, say why". | The survey (M0) must answer exactly that, per dependency: see "O3: what the survey has to show" below. The connecting part is BRIEF item 16. |
| O4 | An exception for about twenty lines of shell? | **Decide at M1**, and explain it better. | Explained below ("O4: why this cannot be Rust"). Asked again at M1 with the measured difference between marked and guessed command boundaries. Until then nothing in another language is written. |
| O5 | May a C database (SQLite) be considered? | **No: pure Rust only.** | SQLite is off the candidate list. Projections in `redb` if `11/S5` passes, with `seam store` to inspect and export. |
| O6 | The ssh packet layer: a library, or our own code? | **A library under our own layer**, with our own packet layer as a later plan. | `21/S9` picks the library. "Our own ssh packet layer" is added to the list after version 1 ([04](04-roadmap.md), M8) with its conditions. See "O6: what slower means" below. |
| O7 | How do native agents reach models? | **API keys for native agents; subscriptions through guests.** | As planned in [15](areas/15-models.md) and [19](areas/19-guest-agents.md). Subscription logins for native agents are revisited per provider after reading their terms. BRIEF 26 and 27 revised this on 2026-12-06 (N6 to N8 below). |
| O8 | Where do the coordinator and the relay run? | **Decide at M5; plan on one small rented server for both.** | As planned in [20](areas/20-mesh-network.md). |
| O9 | Who holds the key that admits devices? | **The first node, with an offline recovery copy.** | As planned; moved offline when there are more than a handful of machines. |
| O10 | How are releases signed? | **Our own release key from M5; the Windows certificate only when someone else installs the app.** | Until then builds for the owner's machines are installed by hand. |
| O11 | Recording: on by default? | **On by default, limited.** | 50 MB and 14 days per pane, visible and changeable, never exported unless asked, one switch to turn it off. |
| O12 | Is the scope and order of version 1 right? | **As planned: all of it, in that order.** | The cut list stays what it was: the order to cut in if a milestone slips, not a plan. |
| O13 | The cutover: which work first, how long side by side? | **One real project for two weeks, with 0.2.0 kept installed. The project: an Android controller app for Seam.** | New area [28](areas/28-android-app.md). The app is built with Seam's own teams during the side-by-side period, which makes it both the test of the cutover and a product the owner wants. |
| O14 | Where are Windows builds made? | **On the real Windows machine, as a build runner.** | `cealex-may25` (reachable over ssh today). Set up in M1 with the toolkit spike. |
| O15 | How many agent teams, and on what? | **More tracks, with a second Linux build machine: `rowan` on the tailnet.** The work runs through issues and pull requests. Reviewers are GLM and GPT; Opus is the final reviewer before a merge, unless the owner names Fable. | New file [06](06-build-process.md). `rowan` needs a login and the toolchain before it can be used: asked below. |
| O16 | Licence | **Private now, kept compatible with opening it later.** | Dependency policy as in [02](02-repo-and-toolchain.md): no licence that would block opening it. |

The owner also asked for two things outside the questions: a look at `oh-my-pi` for ideas (`research/oh-my-pi.md`), and a plan for how agents interact, communicate and work together, down to whether they can send each other files (new area [27](areas/27-agent-collaboration.md)).

### O3: what the survey has to show

Every line we write is Rust, and every dependency is a Rust crate. The question is only what is *inside* a few of those crates. As far as we looked, the cryptography under the usual TLS and QUIC libraries is partly hand-written assembly and C. It is there for two reasons, and neither is laziness:

- **Speed.** The fastest AES, ChaCha20 and elliptic-curve code on a given processor is written against that processor's special instructions. Hand-tuned assembly is usually faster than what a compiler makes from portable code. Here the non-Rust code is the faster choice, not the slower one.
- **Timing safety.** Cryptographic code must take the same time whatever the secret is. A compiler is free to rearrange portable code in ways that break this; assembly is not rearranged.

So the worry "not Rust means slower" runs the other way for this one layer. For everything else it holds, and the plan already follows it: the parser, the grid, the multiplexer, the protocol, the journal, the agent loop and the clients are our own Rust, because those are the paths we want to tune.

The survey (`02`, M0) reports, for TLS, QUIC, ssh and the desktop toolkit: what non-Rust code each candidate contains and why; the measured speed of the pure-Rust alternative against it on our machines (handshakes per second, bytes per second per core); how well reviewed each is; and what control we give up. The owner then chooses between strict, "pure Rust except audited cryptography primitives", and anything in between. Two rules hold whatever the answer: no dependency sits on a path we measure as hot unless we could replace it, and every dependency is behind a trait of ours so that replacing it is a contained change.

### O4: why this cannot be Rust

A terminal shows a stream of characters. To know that *this* line is a prompt, *that* is the command you typed and *this* is where its output ends, something has to mark those points in the stream. For an agent's commands Seam starts each command itself, so it knows. In **your own** interactive shell, bash decides when a prompt is drawn and when a command starts, and the only code bash will run at those moments is code written in bash's own language, placed in its start-up file. The same is true of zsh, fish and PowerShell.

A Rust program cannot stand in for that: it is not inside the shell. The smallest possible version is one line per shell that calls our Rust binary at each prompt, and that line is still shell. Done properly (prompt start, command start, command end with its exit code, the folder) it is about twenty lines per shell.

The alternatives are to guess from the screen (prompts look like prompts until someone has an unusual one), or to write our own shell, which is not in scope. What the marks buy: jumping between commands, copying one command's output, a reliable "this command failed" on a pane, and named ports. Nothing else in the plan depends on them. At M1 we measure how often guessing is wrong on the owner's shells and ask again.

### O6: what "slower" means

Slower to build, not slower to run. A packet layer of our own (key exchange, ciphers, channels, the rekeying rules, the many quirks of other implementations) is months of work that a person using Seam never sees, and it is where ssh implementations have their security bugs. At run time the speed of an ssh connection is set almost entirely by the ciphers, which are the same cryptography code either way.

It is recorded as a later plan, after version 1, to be started when one of these is true: the library cannot do something our server needs; a measurement shows the library, not the cipher, limiting throughput or connection time; or the library stops being maintained. Because the library sits behind our own trait (`21/S9`), replacing it later does not disturb what is built on top.

### Answered on 2026-12-06

The owner answered the five questions that were open after the first round. M0 started the same day.

| # | Question | Answer | What follows |
|---|---|---|---|
| N1 | Start M0? | **Yes.** | Toolchain installed on this machine; the private repository `seam` created in the organisation; milestones, labels and one issue per M0 package; the first tracks start ([04](04-roadmap.md), [06](06-build-process.md)). |
| N2 | `rowan` as the second build machine | **Use the existing login; the toolchain may be installed there.** The owner's note: "rowan is on the tailnet on this machine and ssh auth'd so agents can run there through tmc". | The login is the one tmux-controller already has for the host `rowan` (user `rowan`). The same user-level toolchain as here plus `mold`, `clang` and `musl-tools`. Agents are started there with `--host rowan`. |
| N3 | The shell snippets (O4), now that it is explained | **Still decide at M1, with the measurement.** | `12/M11` measures what the snippet adds over what the node sees by itself; the owner decides then. Until then no snippet ships. |
| N4 | Android and "all Rust" | **Let the spike list what cannot be Rust, then the owner decides.** | `28/R0` ends with that list as an `owner` issue. No Java or Kotlin is written before the answer. |
| N5 | Which models write the code? | **As proposed in [06](06-build-process.md).** | Authors per track by tier; the reviewers stay as the owner set them (GLM and GPT, then Opus). |

### Answered on 2026-12-07

The owner decided these when the work-tracking design, the artifacts design and the worktrees design came back from two rounds of review. N15 to N21 are the seven decisions of the work-tracking design ([research/work-tracking-design.md](research/work-tracking-design.md), section 11 and its open question 14); N22 to N24 adopt the designs and set the order. N25 to N29 are the five answers on artifacts ([area 32](areas/32-artifacts.md); the design is [research/artifacts-design.md](research/artifacts-design.md)): the first means artifacts need no host page, and N13, about the host page for MCP Apps, stays open. N30 to N33 are the four answers to the open questions of the worktrees design ([research/worktree-lifecycle-design.md](research/worktree-lifecycle-design.md); the plan is [area 18](areas/18-orchestration.md#worktrees-review-checkouts-and-build-space)). N35 to N39 are the five build-process answers (the pull request of the process rulings).

| # | Question | Answer | What follows |
|---|---|---|---|
| N15 | Where does the work state of Seam's own build live, and what happens to GitHub issues? | **Seam holds the work state and links GitHub read-only.** No new GitHub issues once Seam's own teams take over at the M4 cutover. | Issues until the cutover, then Seam tickets; pull requests stay. `31/S1a` and `S1b` are the read-only link, through the GitHub link that S1a defines, which `18/W6` also uses (explicit links only; a merge raises a suggestion and never sets `done`), `02/S2` imports the packages and `31/S2` is the workflow ([area 31](areas/31-work-and-context.md)). The change to [06](06-build-process.md) is a prerequisite of `31/S2` and is written there ("What changes with boards and at the cutover"). BRIEF 18 has the note. |
| N16 | Where do review verdicts live? | **Review verdicts are Seam objects**, published to the pull request once both reviewers have submitted. | The `27/K4` verdict objects, held until both reviewers have submitted and then published together by `31/S2`; reviewers are not board members; neither reviewer sees the other first. The wording of [06](06-build-process.md) changes with the M4 workflow file (it is `31/S2`'s prerequisite), not before. |
| N17 | How does the owner get asked? | **Questions for the owner are Seam questions**, in "needs you" on every client, and the answer returns to the agent that asked. Answers that change a plan still reach this file by pull request. | `14/A12` (with `17/F5`) and `31/A4`. Until boards exist (M3a) the `owner` label of 06 stays the way; from then on the `owner` issue is replaced by a question, and 06 says so ("What changes with boards and at the cutover"). |
| N18 | When does the phone get push notifications with the app closed? | **M5**, moved from M8. | `28/R11` and `R11b` are in M5 with the coordinator (`20/N6`, `20/N7`; [areas/28](areas/28-android-app.md)); attachments from the phone stay later (`28/R11a`, M8). [04](04-roadmap.md) M5 and M8 changed. |
| N19 | Where does a board live? | **The board's home machine is configurable. By default it is the owner's own machine, and it may sleep.** | Settings of the board; `31/B8a`, `B8b` and `31/B9a` to `B9c` (M5): replicas, writes that wait while the home sleeps, `board move`, and promoting a replica as an explicit act under a home epoch. No automatic failover. |
| N20 | Should boards be exported to files? | **On demand only.** | `31/B7` (M4). The journal is the source; Markdown is never the source of truth. |
| N21 | Should agents see images in the first version? | **Yes**, for the provider families that accept images. | `15/L25` and `31/A9`, 4 to 6 agent-days with the read path. The plan text of [14](areas/14-agent-core.md) and [15](areas/15-models.md) changed. Without it an agent gets an image's name and path only. |
| N22 | Are the three designs of this round adopted? | **Yes**: work tracking and shared context, artifacts, and worktrees and orchestration. | [Area 31](areas/31-work-and-context.md); area 32 and the `18/W` packages of [18](areas/18-orchestration.md), each written by its own pull request. |
| N23 | Does M3 stay one milestone? | **No. M3 is split.** M3a: boards, artifacts, local worktrees and core teams. M3b: the MCP client, provider logins, extensions and undo. | What the owner asked for comes first. [04](04-roadmap.md) is restructured; where another plan file says M3 without a letter for a team, board or worktree package it means M3a, and the roadmap lists what is M3b. |
| N24 | What comes before the new scope? | **Build capacity**: issue #35 (`02/B1`) and `18/W3a` come before the rest of the new scope. | **The delivery milestones do not move**: `02/B1` is M0 and `18/W3a` is M2. "First" is a gate, and this row is its one statement: no package of the scope added on 2026-12-07 (areas 31 and 32, the `18/W` packages, `27/K1a`, `15/L25` and their phone and desktop packages) is assigned before #35 is closed; no M3a package of that scope is assigned before `18/W3a` is done; `14/A12` (M2) may run beside `18/W3a`. Without it, more agents building at once would exhaust the machines before the new packages are started. [04](04-roadmap.md) M0 and M3a say the same. |
| N25 | Where is a page shown: the system browser (A), a web view in the app (B), or no pages (C)? | **A: the system browser, read-only.** Seam writes no HTML or script of its own, and the desktop app never renders HTML. | No host page is needed for artifacts (N13 stays open for MCP Apps, `29/MC15a` and `29/MC15e`). [22](areas/22-desktop-app.md) says "the app never renders HTML; it may serve an artifact to the system browser", and its Later column says a web view is looked at again after M6, only if leaving the window hurts. `seam-preview` and `seam-sys::open_url` (`32/A3b`). |
| N26 | How are the answers entered? | **In Seam's own controls, or typed in the page, pasted and confirmed in Seam** (*Paste answers*). | The one `ask` of `14/A12` and `32/A3a`. A page can never answer for the operator; what counts as the operator's answer is shown by Seam, in Seam's words, bound to the question the person saw, before it is saved. |
| N27 | What does "on any PC" mean? | **A paired Seam client with an artifacts-only grant, at M5b.** Copy the `seam` program to the PC, `seam join CODE`. | `20/N17` adds the fifth pairing choice; the client is the M3a client. The relay stays blind. A Windows PC uses the desktop app (`22/D13`, M6) until [24](areas/24-windows.md) builds a terminal client. |
| N28 | What stays for a PC that can run no program, and is a client built to run in a browser? | **A read-only share through the owner's own proxy or an ssh forward. No browser-based client.** | `32/A5`. A browser client would be first-party HTML and a second mesh implementation. |
| N29 | Answering on a PC that can run nothing? | **Not for now.** | `32/A6` (unscheduled), a script-free answer page drawn by Seam, is built only if the owner says they often need it. It would be Seam's first HTML, so it also needs the owner's word on that. |
| N30 | How are build slots bounded when they first exist? | **Without a hard byte limit.** The screen says `unbounded / admission-only`. | `18/W3a` admits one Cargo build command per slot and counts slots, not bytes; its status says `unbounded / admission-only` from the first installation, and `seam host capacity` (`18/W3c`) prints that for any pool or cache that has no tested quota behind it. A number in a setting that nothing enforces is never shown as a limit. |
| N31 | May an administrator set a quota on a build machine? | **Yes, once, and only on a machine set up for builds.** | `18/W3b` probes whether a quota or a size-limited backing store is really there and says `bounded` only then and only on a host an administrator set up for builds; a working quota on another machine changes nothing. `cargo xtask setup` never runs `sudo` (`AGENTS.md`); the one-time quota step is written down for the administrator and done by hand. On any other machine slots stay admission-only. A profile that needs a hard bound refuses to run where the probe fails. |
| N32 | May Seam adopt a worktree in a repository where tmux-controller's allocator still runs? | **Only after the recorded exclusive handoff of [area 25](areas/25-migration.md).** | `18/W2d` refuses adoption, and with `18/W2a` cleanup and discard, of a tree in a shared repository until the handoff is recorded; a missing or stale record keeps it external even after the legacy allocator has stopped. Parallel work before that uses separate clones with their own Git directories. The rule of 25 is unchanged; no new coordination mechanism is planned. |
| N33 | What does Seam show for such trees until then? | **They show as external.** | `18/W1a` lists them with the Git facts it can read and no claim of owner, quiet writers or safe removal. They have no cleanup verdict and no discard. |
| N35 | What stands in when a GLM or GPT reviewer is blocked? | **A Gemini model**, under the rule in [06](06-build-process.md) and [AGENTS.md](../AGENTS.md). The GPT review of #58 was refused twice by the provider's safety filter. | It applies from the review of the next pull request with a blocked reviewer. |
| N36 | #39: where do the checks run during M0? | **On GitHub's hosted runners.** | The CI row of the Machines table in [06](06-build-process.md) names them for M0. |
| N37 | #34: when is the dependency survey finished? | **Before the owner rules on O3.** | The O3 question above waits for the survey's result. |
| N38 | #41: which AppArmor setting does `rowan` keep? | **Ubuntu's stock setting, until gate G3.** | The setting is recorded for `rowan` in the Machines table of [06](06-build-process.md); gate G3 is in [04](04-roadmap.md). |
| N39 | In what order are the open pull requests finished? | **#51, #57, #58, #59, #56, #60.** #57 goes before #59, on the condition that the one that lands second carries the cross-version proof: v1 and v2 complete records, every torn prefix, malformed and unknown versions, and keyed replay across sync and reply failures. Gate G1 is not closed on either alone. | The unfinished review fixes of #57 are on branch `11/s2b-idempotency-recovered` (clippy fails on two missing semicolons). |

### Open now

Build work can proceed on the common paths. The provider switches, compatibility options, remote issuer, embedded App options and file-history defaults below need the owner's decisions before they are enabled.

| # | Recommendation | Owner's question | Needed by |
|---|---|---|---|
| N6 | Qualify the vendor app-server first. Consider Seam's public Responses SIWC login where the deployment and terms qualify. Require explicit provider support before enabling the private route. | Is stock app-server the only subscription path, or may native agents also use Seam's own Sign in with ChatGPT on public Responses? Should the private Codex backend also be considered? Other tools use it; authorization for a third-party client is unverified. Seam eligibility and shared-mesh topology on the public preview are also unverified. The SIWC terms say “Use your app’s own name during sign-in and activation.” [Codex study and terms](research/providers-and-logins.md#3-the-codex-subscription) · [OpenAI SIWC Terms](https://openai.com/policies/sign-in-with-chatgpt-terms/) | M4, before live use of `15/L23` and `15/L24`. The vendor bridge in `19/G15` can be qualified first. |
| N7 | Keep subscriptions inside the unmodified Claude Code guest with direct user sign-in. If Seam is offered as a product that preinstalls or runs Claude Code, confirm the Commercial Terms and product conditions for all Claude credential modes. | Confirm the guest route and how the product conditions apply, or identify provider permission for a different route. Unless separately agreed, Anthropic says preinstalling or running Claude Code in a product “requires agreeing to our Commercial Terms of Service”. Keep all built-in authentication methods available and require users to authenticate and pay directly. Published terms bar Seam from offering its own Claude.ai login or intermediating Claude usage. [Study terms table](research/providers-and-logins.md#3-the-codex-subscription) · [Claude Code legal and compliance](https://code.claude.com/docs/en/legal-and-compliance) | M4, before enabling the applicable Claude guest route in `19/G4` or `19/G5`. |
| N8 | Use the vendor CLI and its published protocol from Rust, with user-authorized GitHub App or OAuth credentials and org policy. Require GitHub confirmation before using internal routes directly. | Official CLI and its published protocol only, or also internal Copilot routes? The SDK documents user subscription billing. A published grant for Seam's direct use of internal inference is unverified. [Copilot terms in the study](research/providers-and-logins.md#3-the-codex-subscription) · [SDK OAuth setup](https://docs.github.com/en/copilot/how-tos/copilot-sdk/setup/github-oauth) · [GitHub terms](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service) | M4, before live Copilot qualification in `19/G18` and `19/G19`. |
| N9 | Old HTTP+SSE on the client as fallback. Add the server side if a real host needs it. | Should the node also serve old HTTP+SSE? Without it a 2024-11-05-only HTTP client needs another supported connection, such as stdio where the host offers it. [MCP compatibility study](research/mcp.md#for-seam) | M4, before server transport qualification in `29/MC2`. |
| N10 | Offer legacy roots, sampling and logging for old servers and leave them off by default with grants per profile. | Include these deprecated client features, or leave them out? [MCP compatibility study](research/mcp.md#for-seam) | M3b, before enabling the deprecated capability fixtures in `29/MC8g` and `29/MC8h`. |
| N11 | Qualify one conforming external authorization server first. Keep the node as resource server and keep local seats for local clients. | Which authorization server fronts remote `/mcp`: external, node-issued, or both? If both, which is first in discovery for hosts that use one issuer? [MCP authorization study](research/mcp.md#33-server-exposed-over-http) | M5, before the opt-in external HTTPS listener in `29/MC12c`. Loopback and paired forwarding can proceed. |
| N12 | Keep Kimi, Google, xAI and Meta subscription logins out of version 1 unless the owner names one. Check the terms and supported route for each named provider. | Which providers should get a separate review for interactive use, unattended use and Seam's client registration? Kimi member-issued subscription keys count as interactive only. Authorization for the exact third-party subscription routes is unverified. Kimi says “Kimi Code subscriptions are for interactive use only.” [Provider questions](research/providers-and-logins.md#for-the-owner-to-decide) · [Kimi guidelines](https://www.kimi.com/en/help/kimi-code/community-guidelines) · [oh-my-pi risk notes](research/omp-providers-and-logins.md#b12-terms-of-service-bans-risk) | Before enabling any of these switches in `15/L19`, starting at M4. |
| N13 | Allow a small, audited HTML and JavaScript host page as an explicit exception to all Rust, opened in the system browser. Full App interaction on the client requires a host page. | Allow a minimal page we write or a named audited third-party page, keep client Apps text-only permanently, or decide at M6 after measuring what text-only leaves out? A web view inside the desktop is a separate later choice. Artifacts no longer depend on this question (N25). Until the owner answers, the node serves `ui://` resources to capable hosts, and Seam's clients only list Apps and show standard text. [MCP Apps study](research/mcp.md#25-mcp-apps-apps-stable-2026-01-26-sep-1865-final) | Before work on the host page in `29/MC15a`. `29/MC15d` gives the M6 measurement if deferred. |
| N14 | Enable exact file-tool history by default within each project's byte budget and age limit. Keep coarse Git turn checkpoints opt-in. | Choose exact by default with coarse opt-in, both off by default as now, or both on by default. Exact retains before- and after-images of changed files and their scoped metadata. Coarse also retains a Git turn's start/end manifests and changed contents. Repeated bytes deduplicate. Disk use per turn depends on the amount of changed content and retention. Secret-pattern paths and contents are excluded. Use the measured costs from `30/H1` and `30/H34` for limits rather than promising a fixed size. [Capture scope](areas/30-history-and-automation.md#rewind-and-fork) | M3b, before choosing the default for `30/H3`. Coarse capture arrives in M7. |

Four earlier decisions still come back with a result. Each becomes an issue with the label `owner`.

| When | Decision | What the owner gets first |
|---|---|---|
| M0 | Cryptography inside dependencies (O3) | the dependency survey: per dependency, what is not Rust in it, why, and the measured cost of avoiding it |
| M1 | The shell snippets (O4, N3) | the measurement from `12/M11` |
| M4 | What an Android app needs that is not Rust (N4) | the list from the spike `28/R0` |
| M5 | Where the coordinator and relay run (O8) | the cost and the options, with one small rented server as the plan |

## Decided in this plan

| # | Decision | Reason | Who argued what |
|---|---|---|---|
| 1 | One node process per user per machine; agent loops are tasks in it | idle agents cost almost nothing; one place for state; exact events | lead and partner independently; reviewer: keep, but it is not isolation (→ 2) |
| 2 | The node and its built-in tools are the trusted base, where the broker is an enforced discipline (handles instead of paths, lints, review); all code we did not write runs as a sandboxed child process with nothing inherited; refuse when a policy cannot be enforced. The broker and a baseline sandbox exist before the first real tool | a task is not a boundary, and a trait is not a sandbox | reviewer's blockers in both reviews, accepted |
| 3 | Three kinds of pane: terminal (cells), agent (items), view (state). Agent panes are drawn by each client from items | rich display on the desktop, local typing without lag, real input methods, no "whose size wins" | partner first proposed node-drawn cells for everything, then withdrew after the argument; if the owner pictured agents strictly as terminal programs whose screen is streamed, guests still work exactly that way |
| 4 | Drafts are per person, edited locally, saved in the node; the thread's queue is the one shared input | two writers on one draft need an owner; a queue does not | reviewer raised it; partner proposed a lease; lead chose per-person drafts as simpler |
| 5 | Clients lay out windows; the node owns the layout tree and computes PTY sizes from the client holding the size lease; the layout arithmetic is one shared pure function | lets clients differ without disagreeing with the node by a row | partner's condition, accepted |
| 6 | One protocol, JSON control messages in version 1, binary data streams, attach = snapshot + cursor + events, bounded queues, resync | one thing to learn and test; measure before adding an encoding | Codex's design; partner and reviewer on JSON-only |
| 7 | Terminal panes on the wire: synchronised display, ordered side-effect events, bounded raw recording; one size with a lease | a grid alone cannot replay, carry a bell, or give exact command output | reviewer's blocker, accepted |
| 8 | One journal is the truth, written by one committer that validates every proposal against committed and staged state (expected revisions, idempotency keys); a commit may change several objects; sync before answer; stop on a failed sync; projections rebuildable | a crash between two files loses a wake or doubles a claim; two stale decisions in one batch would both commit | reviewer's blockers in both reviews; partner's "one canonical log" |
| 9 | The agent: thread/turn/item (Codex) with a small loop, two queues, tree threads and prompt sections (pi); tools commit intent, effect, outcome | smallest core that every role can be built on | research notes on pi, Codex and pi's durable package |
| 10 | Roles are profiles (files), never code paths; capabilities shrink down the tree | "varied and powerful in all areas" without a pile of modes | all |
| 11 | Extensions: files first, then sandboxed processes speaking a subset of the protocol, first-party modules compiled in; no scripting language or WASM in version 1; hook messages are event in, decision out | all Rust; crash and privilege isolation; a later WASM host is a transport swap | partner wanted one interface for both hosts; agreed on the message shape |
| 12 | Guests through a structured bridge where one exists, a screen bridge otherwise; guarantees stated per tier; the node serves MCP with today's tool names | other vendors' CLIs must keep working, honestly | reviewer: do not promise for guests what only native agents can give |
| 13 | Mesh: keys as identity, membership from a coordinator or a static file, links with a path layer, relay over TCP/TLS; no administrator rights; no virtual IP network in version 1 | every harness need is covered by streams and forwards; the Windows app cannot install a driver | lead, partner and reviewer's Tailscale study all reached this |
| 14 | The mesh promises reattachment and idempotent retries, not unbroken connections | not proven that a QUIC connection survives a move between a TCP relay and direct UDP | reviewer's blocker, accepted |
| 15 | ssh in three uses: the `ssh` program as a pipe first; our server in the node; our client for plain sshd. Never between our own nodes. Plain clients authenticate with SSH keys mapped to a person | value is in integration; a phone is not a mesh member | reviewer's blocker on identity |
| 16 | A holder process that is the only reader and writer of the PTYs, so panes can outlive a node restart or crash. A design until the spike has measured it. Planned handoff and restart follow the spike in M1. Crash take-back follows in M2 | also covers crashes, has the same shape on Windows, simpler than re-exec | reviewer preferred it to restart-by-exec, then found the first design read one PTY twice |
| 17 | Everything OS-specific behind `seam-sys`; Windows CI for client crates from M0; a full Windows node planned after version 1 | owner: Linux first, Windows planned, not designed out | owner |
| 18 | Crates are created when their track starts; the list in [01](01-architecture.md) is the target | twenty crates before a working flow is rigidity without proof | reviewer |
| 19 | Performance figures are targets with a workload until measured in the named milestone | no Rust has been built | reviewer |
| 20 | Version 1 = M0 to M7; automatic placement, moving an agent between nodes (`18/T16`), mesh-wide budgets, session and team timeline (`23/V10`), global search, IP mode, Windows node are after | scope | reviewer's "over-built" list |
| 22 | Hooks run before the safety check, never after; an approval is bound to the exact final operation and re-checked at the effect | a hook must not be able to turn an approved action into another one | reviewer's blocker |
| 24 | The agent's `shell` tool runs one process per command; the node carries the folder and environment from one call to the next; exit status comes from the process and output from byte offsets. Shell marks serve people's interactive shells | a program can print marks, so marks cannot prove which command ran or what it returned | reviewer's blocker |
| 25 | One behaviour spec for both clients ([areas/26](areas/26-interaction-design.md)): one action registry behind `/` commands, the menu, keys and mouse; `simple` keys by default, `tmux` as a preset | the owner: like the known agent CLIs, easy, mouse, overview | owner |
| 26 | The third gate is confinement, not "two clients" | the two-client rules are settled; whether a command is really confined on each machine is not | partner, against reviewer; lead ruled |
| 27 | A plain `ssh` login into a node is served by a child process per login: the ordinary terminal client in headless mode, bound to the ssh channel, with a short-lived credential for that person. Not a renderer inside the node | the login is then a client like any other, with a client's rights and no more, and drawing for a network peer stays out of the node's process | reviewer terra, against the lead's first ruling |
| 23 | The cutover from tmux-controller is conditional and local first; the old version stays installed until every parity row is closed by a test | daily work depends on it | reviewer |
| 21 | Documentation is generated where possible, agents' knowledge ships inside the binary as skills, a feature is not done without its pages | tmux-controller's lesson: what agents must know goes where agents read it | owner's standing preference |
| 28 | The name is Seam: repository, binary and crates. `tmc` stays as an alias through the migration | the system has become its own thing; a new name also means the old and new installations never compete for one command | owner (2026-12-05) |
| 29 | Pure Rust storage only: no SQLite | owner's answer to O5 | owner |
| 30 | The ssh packet layer is a library behind our own trait; our own packet layer is a plan for after version 1 with stated conditions | slower to build, not to run; the security risk sits in that layer | owner's answer to O6; partner and both reviewers advised the same |
| 31 | The build runs through issues and pull requests; every pull request is reviewed by a GLM model and a GPT model, then by Opus as the last review before the merge (Fable only when the owner says so) | owner's answer to O15 | owner |
| 32 | The cutover's real project is an Android controller app for Seam, built with Seam | it tests the cutover on real work and produces something wanted | owner's answer to O13 |
| 33 | Agents can pass each other files, not only text: mail carries attachments by reference, with the same grants as everything else | owner asked how agents collaborate; today a path in a message only works when both sit in the same folder on the same machine | owner; design in [27](areas/27-agent-collaboration.md) |
| 34 | Full MCP in both eras, client and server, with the modern and legacy contract on one endpoint | keep installed hosts usable and give newer peers the full negotiated surface | owner, BRIEF 23; [MCP study](research/mcp.md#for-seam) argued for dated conformance and host-specific claims |
| 35 | Model routes, quirks, capabilities and prices as data with provenance and a last-known-good copy | a small number of wire families can cover many providers and local hosts | [Provider study](research/providers-and-logins.md#6-for-seam) proposed model-level routing; [opencode study](research/opencode.md#for-seam) proposed the pinned catalogue overlay |
| 36 | One node custodian per login, bound to user, account and host | a rotating refresh grant has one durable successor and stays with its authorised user | [Provider study](research/providers-and-logins.md#5-secrets) drew on coordination in pi, Codex, opencode and oh-my-pi |
| 37 | Drive opencode 2.x through its private server, with separate qualification per guest tier | typed replies and recovered history make more of a guest turn attributable | [opencode study](research/opencode.md#how-seam-can-integrate) proposed the private adapter and limited SDK probe |
| 38 | Qualify the vendor Codex app-server first for the Codex subscription | the vendor owns sign-in, storage and inference; Seam qualifies the thread and approval bridge | owner, BRIEF 26; [Provider study](research/providers-and-logins.md#3-the-codex-subscription) recommended app-server first and asked about native routes per N6 |
| 39 | Rewind is a read-only historical projection. Undo uses exact file-tool effects or a coarse Git turn checkpoint, and a historical fork gets an independent workspace. | Recover useful work without rewriting a live thread or claiming to reverse outside effects. | The owner asked for rewind-and-fork in BRIEF 31. The lead proposed scrub, undo and fork as separate actions. [Area 30](areas/30-history-and-automation.md#rewind-and-fork) |
| 40 | Speculative variants are jobs in one group with a shared checkpoint, separate confinement and one budget. | Reuse best-of-N and debate workflows, show the costs and use the existing branch or diff hand-over. | The owner asked for speculative runs in BRIEF 31. The lead proposed independent workspaces and a test, reviewer or person as judge. [Area 30](areas/30-history-and-automation.md#speculative-runs) |
| 41 | Reactive rules consume committed events and dispatch typed actions as journaled jobs. | Preserve the owner's authority and make recovery and feedback loops visible without polling. | The owner asked for reactive rules in BRIEF 31. The lead proposed the action registry, scoped owner and firing history. [Area 30](areas/30-history-and-automation.md#reactive-rules) |

## Ideas taken from oh-my-pi

The owner asked for a look at oh-my-pi (BRIEF item 22). The note is `research/oh-my-pi.md`. These are the lead's proposals from it; like areas 27 and 28 they have not been through the reviewers.

| Idea | What we do with it | Where |
|---|---|---|
| Anchored edits: line-addressed patches against a tagged snapshot of the file, refusing to edit lines the model was never shown | a third candidate in the edit-format comparison, measured on our own task suite before choosing (its stated gains are unverified) | `14/A11` |
| Mail rules: receipts that say how a message landed, progress apart from answers, no automatic reply to broadcasts, a wake budget | adopted as message kinds and a budget | `27/K13` |
| References as the hand-over between agents | adopted as addresses for node objects, with a rights check on every read | `27/K2` |
| Finished subagents stay addressable and are revived by a message | adopted for native subagents | `27/K13` |
| Structured child results: a closing tool, a schema check, incremental sections | folded into delegate and subagent results | area 18 |
| Copy-on-write workspaces merged by patch or branch | git worktrees stay the default; a reflink or overlay backend is an option to measure later. Its default of carrying ignored files such as `.env` into every workspace is not copied | `18/T11`, after version 1 |
| Model roles (a fast one, a slow one, custom) named by profiles | user-defined aliases in the model registry, so one line retargets a team | area 15 |
| Fallback chains between models, apart from retries | in the scheduler; each switch takes a fresh budget reservation | area 15, `17/F9` |
| An advisor: a second model reads the transcript as it grows and files notes by severity | a shipped observer profile; it gets no tools that change anything | area 18, M3a |
| Stream rules: a pattern in the live output aborts the request, injects a rule and retries | considered for the loop after version 1 | area 14 |
| **Not taken:** its safety model. Approvals are off by default, subagents always run without them, there is no OS sandbox and plugins run inside the process | the opposite of [17](areas/17-safety.md) | |

## Ideas taken from opencode

| Idea | What we do with it | Where |
|---|---|---|
| Typed guest schema, buffered event attach and explicit inbox admission/delivery | Qualify opencode at the pinned guest boundary. Generate native references from Seam's types and keep the native attach barrier. | `19/G16`, `19/G16a`, `19/G16b`, `10/P4`, `10/P6` |
| Correlate approvals, attempts and pane state on attach | Use the existing committed approval and pane recovery. A combined recovery-view fixture from the study is not planned yet. | `17/F5`, `11/S12` |
| Pinned provider catalogue, overlays and coordinated refresh | Use config data with provenance and node secret custody. | `15/L15`, `15/L15a`, `15/L18`, `15/L18a` |
| A narrow SDK-compatible read-only surface | Probe the cost for one real consumer. A full API clone is not planned. Seam needs its own durable barrier, cursors and authenticated routing. | `19/G17` |
| Composer references, queues and pending questions | Use the existing native queue view and references, with exact guest reply IDs where qualified. | `26/U6`, `26/U8`, `17/F5`, `19/G16a` |
| Undo/context fixtures and deferred MCP tooling | Exact native undo is planned. Separate context fixtures remain unplanned. Deferred MCP code execution needs its own workload and broker proof. | `30/H3` to `30/H6`, `14/A11` |
| Provider token rows, host-imported extensions and copied Plan/Explore rules | Not taken. Seam needs scoped secret handles, confined extension processes and broker-enforced effects. | `15/L18`, `16/C8`, `17/F3` |

[opencode study proposals](research/opencode.md#for-seam) · [What the study leaves out](research/opencode.md#not-taken-and-why)

## Decided by a spike or a measurement

| Question | Spike or package | Milestone |
|---|---|---|
| Does the journal give atomic cross-object commits under crashes? (gate) | `11/S2d` | M0 |
| Does a link work unprivileged on Linux and Windows through NAT and a TCP relay; does a live stream survive a path change? (gate) | `20/N0` | M0–M1 |
| Is an agent's command confined on every machine configuration we support, WSL2 included? (gate) | `17/F3`, `F6`, `F7` | M2, before the first real tool |
| Do sizes, drafts, input order and frame skipping hold with two clients on one pane and one agent? | joined prototype, then M2 exit check | M1, M2 |
| Can a Rust node wake and converse with each of the five vendor CLIs well enough for the cutover? | early probes from `19` | M1–M2 |
| Keep the `vte` parser or write ours; cell runs or damage rectangles on the wire | area 12 first packages | M0 |
| `redb` as the only projection store (O5: pure Rust only) | `11/S5` | M0 |
| Is JSON fast enough for control messages? | `10/P3` | M0 |
| Is the holder worth its cost per byte, and do panes survive restarts and crashes through it? | `11/S11` (spike), `S12`, `S13` | M1, M2 |
| Which GUI toolkit for the desktop app | `22/D0` | M1 |
| `edit` by replacement, patch or anchored lines (the last from oh-my-pi) | `14/A11` | M2 |
| Can a model write a working extension in one turn? | `16/C10` | M3b |
| Do fifty agents hold in one process, or is the worker-process host needed? | soak test | M3a |
| How much of each guest can be driven through a structured interface? | area 19 probes | M4 |
| What Linux sandbox features are available on each of our machines (and under WSL)? | `17/F6` probe | M2, before the first real tool |
| What a strict pure-Rust dependency tree costs (TLS, QUIC, ssh, GUI; Linux, musl, Windows) | dependency survey for O3 | M0 |
| Can the chosen ssh library do what our server needs (custom host key, principal mapping, sftp, certificates)? | `21/S9` | before M7 |
| How wrong is guessing command boundaries in the owner's own shells without marks? (for O4) | measurement in `12/M11` | M1 |
| Which toolkit carries the Android app, and what on Android cannot be reached from Rust? (for N4) | `28/R0` | M4 |
| Which Rust MCP wire implementation meets both eras within O3's control and performance requirements? | `29/MC1` | M2 |
| What does before-image capture add to edit latency and disk use, and what retention fits our workloads? | `30/H1` | M3b |
| Which independent workspace copies are cheap and enforceable on Linux and each WSL2 filesystem we use? | `30/H14` | M8 |
| What does a Git baseline and a real build's post-turn diff and pin cost under a bounded capture policy? | `30/H34` | M7 |
| What would staged shell execution expose to other tools and the person, and how do background work and publication behave? | `30/H12` | M8 |

## Hardening noted for later

Not planned in version 1, written down so they are not forgotten: a separate key-holder process so the node's main process never has raw private keys; encrypted journal and recordings at rest; a signed audit log; a second relay and coordinator for availability; reproducible builds. (Signed releases are not here: they are required from M5, see O10.)
