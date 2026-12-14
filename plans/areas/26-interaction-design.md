# 26 · Interaction design: how a person uses it

One design for the terminal client, the agent's interface inside it, and the desktop app: what is on screen, what the mouse does, what the keys do, how you talk to an agent, how you find things, how you connect to machines. The owner's words: like the agent CLIs people already know (`/` commands, `@` for files), nice, easy, simple; a multiplexer nobody has to study; connecting that is simple in the terminal and in the app.

This area decides *behaviour*. [areas/13](13-terminal-client.md) draws it in a terminal, [areas/22](22-desktop-app.md) in a window, [areas/23](23-interface-and-observability.md) supplies the views' data, [areas/16](16-config-and-extensions.md) holds keys, themes and commands as files. When this area is finished, a person who has used any agent CLI and never used tmux can start `seam`, give an agent work, split the screen, find a running agent on another machine and answer its approval, with the mouse or the keyboard, without opening the documentation.

## Scope

| In version 1 | Later | Never |
|---|---|---|
| One action list, one command list, one menu, the same in both clients | Voice input | A feature reachable only by a key nobody is shown |
| The composer: `/` commands, `@` mentions, `!` shell, modes, queue, history, pickers | Inline completions while typing prose | A separate "command mode" one has to enter to do ordinary things |
| Mouse for everything in the multiplexer: focus, resize, move, split, close, tabs, scroll, select, menus | Touch gestures (phone, tablet) | Requiring a config file edit for an ordinary preference |
| A visible tab bar, pane titles with buttons, a hints line | Custom widgets drawn by extensions | |
| The overview: everything running, on every machine, in one place | | |
| Automatic layout; team layouts | | |
| Connecting: this machine, a known machine, a new machine over ssh, a device by code | | |
| Settings as a searchable view; a key editor; themes | | |
| Two key presets: `simple` (default) and `tmux` | `vim` and `emacs` presets for the composer beyond the basics | |
| Help in place: hints, the menu, `/help`, first-run welcome | | |

## Principles

1. **Type and press Enter.** The first thing on screen is a place to type to an agent. Nothing needs to be learned before that works.
2. **Everything is in the menu, with its key beside it.** One key or one click opens a searchable list of every action. Nobody has to remember a binding; the menu teaches them.
3. **The mouse always works.** Anything that can be pointed at can be clicked, dragged or right-clicked, in the terminal too.
4. **One vocabulary.** An action has one name. The same name is the `/` command, the menu entry, the key binding's target, the desktop's menu item and the word in the documentation.
5. **Familiar first.** Where the known agent CLIs agree on a key or a command, we use it. Where they differ we pick one, say whose it is, and make it rebindable (the table "Where the others disagree" below; the evidence is `research/cli-conventions.md`, from pi's and Codex's source and agy's reference; Claude Code and opencode could not be checked from source here). Where tmux users have habits, a preset keeps them.
6. **Say what is happening.** Every wait shows what it waits for; every error says what to do; every connection shows its state.
7. **Simple by default, all of it changeable.** Every key, colour, command and layout rule is data ([areas/16](16-config-and-extensions.md)).

## Design

### What you see

`seam` in a project folder, first time (terminal):

```
 ≡  ● agent   ○ shell   +                               ⚠ 0   laptop ●   $0.00
 ─────────────────────────────────────────────────────────────────────────────
  seam 1.0 · myproject · model sonnet-5.5 (high) · mode ask

  Try:  ask for something  ·  /help  ·  click + for a shell

 ╭───────────────────────────────────────────────────────────────────────────╮
 │ > _                                                                       │
 ╰───────────────────────────────────────────────────────────────────────────╯
  / commands   @ files and more   ! shell   shift+tab mode   ≡ or ctrl+space menu
```

- **Top row, the tab bar**: `≡` opens the menu; each window is a tab with a state mark (`●` working, `○` idle, `⚠` needs you); `+` makes a new one; on the right the "needs you" count, the node and its link state, cost today. Every part is clickable.
- **Panes** fill the middle. A pane's border carries its title and, on the focused pane, three buttons: `▯` split, `⤢` zoom, `×` close.
- **Bottom row, the hints line**: what the keys do *here*, changing with the focus (composer, terminal pane, copy mode, a menu).
- The same parts exist in the desktop app (below), with a sidebar and a side panel added.

`seam` again in the same folder attaches to that session. Closing the terminal detaches; everything keeps running. `seam` in a folder with no session starts one. `seam ls` or the overview shows all of them.

### Talking to an agent: the composer

| You type | What happens |
|---|---|
| text, Enter | sent. While the agent is working: queued as *steering*, delivered after the current tool call (shown above the composer; click or `×` to edit or remove) |
| Alt+↑ | take the last queued message back into the composer to edit it (pi and Codex both bind this) |
| Alt+Enter while it works | queued as a *follow-up*, delivered when it would otherwise stop |
| Shift+Enter, Ctrl+J, or `\` then Enter | a new line |
| `/` at the start | the command menu: type to filter, arrows or mouse, Enter. Each entry has a one-line description |
| `@` anywhere | the mention menu (next table) |
| `!` at the start | run a shell command in the agent's own shell pane and add its output to the conversation; `!!` runs it without adding |
| `#12` | a link to task 12 (also offered by `@`) |
| Esc | while working: interrupt (queued messages are kept). While idle: clear menus. Esc twice: a picker of your earlier messages with the last one selected; choosing one puts it back in the composer to edit and resend (a new branch; nothing is lost) |
| Shift+Tab | next mode: `plan → ask → edit → auto`; shown in the hints line and on the pane border. `bypass` is never in the cycle |
| ↑ / ↓ at the first or last line | your earlier messages |
| Ctrl+R | search your earlier messages |
| Ctrl+O | show more or less of the transcript (tool output folded, summarised, full) |
| Ctrl+G | edit the message in `$EDITOR` |
| Ctrl+V, or drop a file or image | attach it, shown as a chip. On the desktop: real drag and drop and images from the clipboard. In a terminal: a dropped file arrives as its path and becomes a mention; an image is attached by its path (a terminal cannot hand over clipboard images) |
| Ctrl+C | clear the input; on an empty input, a second press detaches. It never kills the agent |
| Tab | accept the highlighted completion |
| `?` on an empty input | the key overlay: every key that works here, with what it does (also `/keys`) |

**Where the others disagree**, and what we chose. Each is one binding in the key file.

| Key | pi | Codex | agy, Claude Code | Here |
|---|---|---|---|---|
| Shift+Tab | next thinking level | Default ↔ Plan | next permission mode | next permission mode; the hints line names the mode it will switch to. Thinking level is `/effort` |
| Enter while the agent works | steer | submit (Tab queues) | — | steer |
| Alt+Enter | follow-up | new line | — | follow-up while it works; a new line when idle |
| Ctrl+O | more or less of the transcript | copy | — | more or less of the transcript |
| Esc twice | the session tree | back to an earlier message | — | back to an earlier message; `/tree` for the tree |
| help | `/hotkeys` | `?` | `/help` | all three work |

**`@` mentions.** In pi and Codex `@` completes file paths (pi inserts the path as text, Codex an indivisible element). Ours is Codex's kind of element, extended to the objects only this system has. One menu, fuzzy, starting with files; a word after `@` narrows the kind. What is inserted is a chip the node resolves, so the agent gets the content or the reference, with its size shown before sending.

| Mention | Gives the agent |
|---|---|
| `@src/main.rs`, `@src/` | the file, a range (`@main.rs:10-40`), or a folder listing |
| `@pane` → pick | what is on a pane's screen, or the output of its last command |
| `@agent` → pick | nothing attached: it *addresses* the message to that teammate (mail), or with text, quotes its last answer |
| `@task`, `#12` | a ticket and its state (`board/t12` on another board) |
| `@artifact` → pick | an artifact's text, its questions and their **sent** answers, as one version, by reference; a person's unsent answers are never included ([32](32-artifacts.md); the kind is added by `32/A1b` on the mention interface of `U8`) |
| `@thread` → pick | a part of another conversation, by reference |
| `@diff`, `@branch`, `@commit` | the working tree's changes, a branch comparison, a commit |
| `@url` or a pasted link | the page, when a fetch tool is installed and the agent's network rules allow it (the tool is an extension, [areas/16](16-config-and-extensions.md); without one the link stays a link) |
| `@mcp:server/…` | a resource of an MCP server the profile lists |
| `@node/…` | any of the above on another machine |

**`/` commands.** Built in, grouped as the menu shows them. Names follow the other CLIs where they agree (eleven concepts have the same word in pi, Codex and here); aliases cover where they differ: `/permissions` and `/approvals` open `/mode`, `/hotkeys` opens `/keys`, `/ps` opens `/jobs`, `/thinking` and `/reasoning` open `/effort`.

| Group | Commands | First milestone and package for later registrations |
|---|---|---|
| Conversation | `/new`, `/clear`, `/resume`, `/fork`, `/tree`, `/compact`, `/context`, `/copy`, `/rename` | M2 |
| Conversation | `/export`, `/import` | M3b, `34/C11` |
| Conversation | `/attach` (a file or image onto the message, a ticket or a post) | M3a, `31/A8` |
| Agent | `/model`, `/effort`, `/mode`, `/profile`, `/skills`, `/tools`, `/remember` (shows the line it adds to the project's instruction file), `/review`, `/diff` | M2 |
| Agent | `/init` | M3a, `16/C16` |
| Agent | `/mcp` | M3b, `16/C11` |
| Team | `/inbox` (approvals and questions) | M2 |
| Team | `/team`, `/agents`, `/spawn` (with its worktree option), `/mail`, `/jobs` | M3a, `18/T1`, `T3`, `T4`, `T8`, and `W1b` |
| Team | `/tasks` (the board), `/task` (`add`, `idea`, `claim`, `tick`, `accept`, …), `/post` (a board or ticket post) | M3a, `31/A7`, `31/A8` |
| Team | `/worktrees` (the checkouts of this node, what is safe to remove and why, the preview of a release, a cleanup or a discard) | M3a, `18/W5` |
| Team | `/run` (workflows) | M4, `18/T12` |
| Screen | `/split`, `/tab`, `/zoom`, `/float`, `/close` | M2, `26/U7` |
| Screen | `/layout` with preview | M3a, `26/U11` |
| Screen | `/overview` (team overview on one node, extended across nodes in M5) | M3a, `26/U10` |
| Machines | `/connect`, `/nodes`, `/pair`, `/ssh` | M5, `26/U12` |
| This program | `/keys`, `/status`, `/doctor`, `/detach`, `/quit` | M2, `26/U7` |
| This program | `/help` | M2, `26/U15` |
| This program | `/settings`, `/theme` | M2 |
| This program | `/usage` | M3a, `23/V5` |
| Yours | every prompt template and skill as `/name` | M2 |
| Yours | extension commands and an MCP server's prompts as `/server:name` | M3b, `16/C8`, `16/C11` |

M1 exposes local actions through the registry, menu, keys and command prompt. The `/` composer starts in M2. `26/U7` owns the M2 registrations unless another owner is named. `26/U15` registers `/help` and checks the complete M2 command list against the registry, descriptions and scripted tests. `26/U17` exercises the advertised routes for that set. Each alias follows its target's milestone. Later registrations are tested by the named packages. In [31](31-work-and-context.md), `/task add "title" @agent` makes a ticket, `/task add` alone opens `$EDITOR` with a template, `/task idea` captures a thought, and `/post --pin` pins a post.

A command that needs a choice opens the **picker**: one widget everywhere (models, levels, modes, profiles, threads to resume, panes, agents, nodes): a filtered list, arrows or mouse, Enter, Esc. A command with arguments shows their hint as you type.

**Approvals and questions** appear in the transcript as a card with buttons, and in the inbox: `[Allow once] [Allow for this session] [Deny…]`, keys `y`, `a`, `n`; `Tab` adds a message to the answer. The card shows the whole command or the diff, scrollable, whatever the pane's size. A set of questions (an `ask` with many, or an artifact's) is a card of its own: each is answered by key or click, saved at once and counted `n/m` answered (answered means sent; the saved but unsent are shown beside it), and **Send** delivers them together, once. `14/A12` defines the `ask`; area 32 adds the artifact's card around it. An artifact's card also offers *Open* (the page in your browser, read-only), *Paste answers* and, with no browser to start, *save* ([32](32-artifacts.md)).

**The transcript is alive.** Click a tool call to unfold it; click a file path to open it (in `$EDITOR` in a pane; in the diff view on the desktop); click "pane" on a command to see its terminal; select text with the mouse to copy. Right-click (or the `⋯` on a message) offers: copy, edit and resend, fork from here, show in tree.

### The multiplexer, made easy

**Mouse.**

| Do this | Result |
|---|---|
| click a pane, a tab, a button | focus it, switch to it, press it |
| drag a border | resize |
| drag a pane's title | move the pane: drop zones light up (left, right, above, below, swap, into a tab, onto `+` for its own tab). From M3; until then "move to…" in the pane's menu does the same |
| double-click a title | zoom and unzoom |
| wheel | scroll that pane's history; scrolling to the bottom leaves history |
| drag across text | select; release copies. Double-click a word, triple-click a line. Shift+drag when a program in the pane has taken the mouse |
| right-click, or the `⋯` on the title | the pane's menu: split right, split down, new agent here, zoom, float, move to tab…, rename, search, record, close |
| click `+` | a new tab: asks "agent or shell" once, remembers the answer per session |
| drag a tab | reorder; drop it on a pane to merge (from M3, as above) |
| middle-click a tab or `×` | close, with a question only if something is running |
| click `⚠ n` | the "needs you" list |
| click the node name | the connect view |

Some terminals keep the right button for themselves (Windows Terminal pastes with it by default). So nothing is *only* on the right button: the `⋯` button and the menu key do the same.

**Keys.** Two presets; the first run picks `tmux` when it finds a `~/.tmux.conf` and asks once, otherwise `simple`.

| | `simple` (default) | `tmux` |
|---|---|---|
| The menu | Ctrl+Space, or click `≡` | `C-b` then `?` or `:` |
| How bindings work | Ctrl+Space, then one key shown in the menu (`s` split, `t` tab, `z` zoom, `o` overview, `x` close, `/` search, arrows to move focus, `1`–`9` tabs…) | tmux's own prefix table (`C-b %`, `C-b "`, `C-b c`, `C-b z`, `C-b w`, `C-b [`…), from `research/tmux-commands.md` |
| Direct keys | Alt+arrows focus a pane; Alt+1–9 a tab. Each can be turned off, and `Ctrl+Space Ctrl+Space` sends the next key straight to the program | none by default |

**The menu** is the one place for everything: it opens as a panel listing the groups and their keys, and it has a search box, so it is at once the key reminder (press the key shown), the command palette (type a few letters) and the right-click menu's big sibling. It lists every action in the registry, including ones added by extensions, each with its current binding. tmux's command prompt and Codex's and Claude Code's palettes are the same idea; here there is one.

**The overview.** One key (`o` in the menu), one click (the session name, or `≡`), or `seam ls`:

```
 Overview                                         type to filter
 ⚠ Needs you (2)   impl@server: allow `cargo publish`?   planner: question
 ▾ laptop ● this machine
   ▾ myproject                    3 working · 1 idle · $1.20
       ● lead        opus-5.5     thinking 0:42        ┌ preview ──────────┐
       ● impl        sonnet-5.5   tool: cargo test     │ live picture of   │
       ○ shell       zsh          ~/myproject          │ the selected pane │
   ▸ notes                        idle                 └───────────────────┘
 ▾ server ◐ relayed 48 ms
   ▸ release-9                    2 working
 Enter go · m message · x close · d detach others · → open beside
```

Every machine, session, window, pane and agent, with state, and what needs a person at the top. Type to filter; Enter goes there (switching machine if needed); the selected item shows live in the preview (in a terminal the preview is a live crop of the pane at its real cell size; on the desktop a scaled picture). On the desktop the same list is the sidebar, always there, and the same view with pictures is the pane wall. It replaces tmux's `choose-tree`, tmc's dashboard pane and `tmc status`.

**History and decisions.** The transcript action “Undo turn” opens a checked preview. “Look back” opens native thread history or pane replay and offers “Return to live”. The session-wide scrub comes with the M8 timeline in `23/V10`. From an earlier native item, “Fork with files” is a person’s M7 action. It asks for the new model or instruction and shows the captured scope, verified boundary and file conflicts. The existing conversation fork remains available. The overview links to a speculative job's side-by-side results and to each rule's owner, latest firings, dry run and disable action. [Area 30](30-history-and-automation.md) governs missing recording ranges, unavailable files and effect labels.

**Layout that takes care of itself.**

- A new pane opens where there is most room: the largest pane is split along its longer side. `/split right|down` and dragging give control when wanted.
- `/layout` cycles a few arrangements with a preview: columns, rows, main-left, main-top, grid.
- A team arranges itself: the lead large on the left, teammates in a grid on the right; a teammate that needs a person grows; one-task helpers float and close when done. Sub-leads get their own tab with their team beside them. These are rules in a file and can be changed.
- A pane too small to read says so and offers zoom; an agent pane never hides its approval because it is small.

**Search and copy.** `/` in the menu (or Ctrl+F on the desktop) searches the focused pane's history; `n` and `N` step; Enter copies the line. In an agent pane it searches the transcript.

### Connecting, made simple

One **connect view** in both clients (`/connect`, the node name in the bar, "Add" in the desktop sidebar) and one short command for each case:

| I want to | Terminal | Desktop app |
|---|---|---|
| use this machine | `seam` | it finds the node on this PC (also inside WSL) and shows it as "This PC"; one click |
| go to a machine already in my network | `seam @server`, or pick it in the overview | click it in the sidebar |
| add a device on the same network, with nothing to type | start `seam` on the new device and choose "join"; on a node you already have, the hints line shows "laptop-2 wants to join": accept, compare the three words both show, pick what it may do | the same as a card in the sidebar with Accept; local discovery only announces "a Seam device is here", the three words are what make it safe (owner, BRIEF 16: "or even easier than that") |
| add a phone | `seam pair` shows a QR code to scan | the connect view shows the same QR code ([28](28-android-app.md)) |
| add a machine I can ssh to | `seam node add user@host`: connects with ssh, checks the system, copies the right build, starts the node, pairs it, and shows each step as it goes. Asks once before installing | "Add machine", type `user@host`, the same steps as a checklist |
| add this device to my network (no ssh: the desktop app, a laptop elsewhere) | on a node: `seam pair` shows a short code, a QR code and how long it is valid. On the device: `seam join CODE`. The code proves the two are meant for each other; it does not say where the node is. The device finds the node by itself on the same PC or the same local network, or through your coordinator once one is set (its address is entered once per device, or comes with the QR code or the invitation link, which do carry it) | first-run screen: type or paste the code, or scan or paste the link; the node is found the same way |
| open a shell on a plain server without installing anything | `seam ssh user@host`: a managed pane there, saved under a name | "Open shell on…" |
| reach my node from a stock SSH client (M7, `13/T15a`) | `/connect` → "from another device" shows the exact `ssh` line and adds the device's key | the same panel |

Rules that keep it simple:

- **Two confirmations at most** when pairing: both sides show the same three words (derived from the whole exchange, so they only match when no one is in the middle) and the new device's name; the person compares them and, on the node, picks what the device may do from five plain choices: *watch*, *watch and type*, *also approve*, *everything*, and *artifacts* (a PC that may only see and answer the person's artifacts, [32](32-artifacts.md)). The exact exchange, its limits on attempts and what each choice grants are in [areas/20](20-mesh-network.md).
- **The link's state is always visible** and in plain words: `● direct 12 ms`, `◐ relayed 48 ms`, `○ offline for 3 min: reconnecting`. Reconnection is automatic. While a link is down the client shows the last state it knew, with its age, and does not claim more: work on the other machine normally goes on without a client, and what really happened there is shown once the link is back.
- **Errors say what is known and the next step**, and never guess a cause they cannot see: "Cannot reach `server` (no answer directly or through the relay, last seen 14:02). Press d to check why." The check (`seam doctor net`) then tells apart what it can: no network here, relay unreachable, the machine answers ssh but its node does not ("start it? press s"), the device was revoked.
- **Nothing to configure first**: no VPN client, no port to open on the machines being connected, no key files to copy by hand. (The coordinator and relay must exist for machines on different networks: [05](../05-decisions.md) O8. On one network, or over addresses that already work, nothing else is needed.)
- `seam doctor net` explains a failing connection step by step.

### The desktop app's layout

```
┌───────────────┬──────────────────────────────────────────────┬─────────────────┐
│ ▾ This PC   ● │  ● lead   ○ shell   +                        │ Needs you (2)   │
│  ▾ myproject  │ ┌──────────────────────┬───────────────────┐ │ ⚠ impl          │
│    ● lead     │ │ lead                 │ impl ● cargo test │ │  cargo publish  │
│    ● impl     │ │  (transcript)        │                   │ │  [Allow] [Deny] │
│    ○ shell    │ │                      ├───────────────────┤ │ ? planner …     │
│ ▾ server    ◐ │ │                      │ shell             │ ├─────────────────┤
│  ▸ release-9  │ │ ╭──────────────────╮ │                   │ │ impl            │
│               │ │ │ > _              │ │                   │ │ model, cost,    │
│ + Add machine │ │ ╰──────────────────╯ │                   │ │ files changed   │
├───────────────┴─┴──────────────────────┴───────────────────┴─┴─────────────────┤
│ ≡   ⚠ 2  ·  3 working  ·  $1.20 today  ·  This PC ● direct                      │
└──────────────────────────────────────────────────────────────────────────────────┘
```

- **Left: the overview as a sidebar.** Machines, sessions, agents; drag an agent into the middle to open it beside what is there.
- **Middle: the same tabs and panes as the terminal**, with the same mouse actions and the same composer (`/`, `@`, `!`, Shift+Tab all work; `@` also by dropping a file).
- **Right: "needs you" on top, details of the selected thing below** (an agent's model, cost, files changed, tasks; a pane's command history; a node's links).
- Each side can be hidden; with both hidden the app is just the panes.
- Ctrl+K (and Ctrl+Space) opens the same menu. Every key preset applies here too, with the platform's own keys for copy, paste and windows.
- The pane wall, the diff view, notifications and drag and drop are specified in [areas/22](22-desktop-app.md).

### Settings, keys, themes

- `/settings` opens a searchable list of every setting, generated from the same schema as the reference: its meaning in one line, its value, and where that value comes from (default, your file, the project). Changing it writes your user file. On the desktop it is a form.
- `/keys` lists every action with its binding; "press the key you want" rebinding; conflicts are shown before saving.
- `/theme` previews themes live; light or dark follows the terminal or the system. State is never shown by colour alone (a mark and a word go with it).
- Everything remains a plain file for those who prefer that ([areas/16](16-config-and-extensions.md)).

### Help where you are

- The hints line; the menu; `/help` (what can be typed here, and the ten things worth knowing).
- `/help how do I…` hands the question to the agent, which has the built-in documentation as skills ([03](../03-documentation.md)).
- A first-run welcome of five lines, never shown again.
- For tmux users: `docs/src/reference/from-tmux.md` and the `tmux` preset; `seam` accepts the common tmux command names as aliases (`seam attach`, `seam new`, `seam ls`, `seam kill-session`).

### One registry behind all of it

An **action** has a name, a one-line description, arguments, and a place it applies (anywhere, a pane, an agent pane, the composer). Shared action descriptors and typed arguments are exported through `seam-proto`. `seam-client` provides their menu and binding views, and the node invokes the corresponding brokered methods through the handler table in `30/H35`. A descriptor says if the node can invoke it from a rule. Client-only actions have no rule handler. `/` commands that act on the screen, menu entries, key bindings, mouse menus and the desktop's menus are all views of it, so a new action appears in every one of them at once, with its binding, and in the generated reference.

### Added with the completion plan (2026-12-14)

The completion plan added one package, at M2.

**`26/U17`** answers a gap the planners found: a command can be documented and still be unreachable. It walks every installed action and calls it from each route the registry advertises for it (the `/` command, its alias, the menus and the command line, where the action has them). A registration without an implementation fails the check. It extends `26/U7` and `26/U8`, which define the commands and mentions, and `03/X2`, which generates the reference. It also checks the `seam` command line: completion works offline, and each command offers `--json` output or is marked interactive by name. Completion must perform no action, and a preview must never start a child or spend a grant.

## Better because the layers are one

- `@pane`, `@agent`, `@task` and `@node/…` exist because panes, agents, tasks and machines are objects of one node. In a CLI on top of tmux, `@` can only mean a file.
- The overview is one list across machines because the mesh is ours; the preview is live because the multiplexer is ours.
- `seam node add user@host` is one command because ssh, install, pairing and the network are one program.
- A pane's menu can offer "new agent here" and an agent's tool call can offer "show its terminal" because both are the same kind of thing.

## Work packages

| ID | Package | Crates | Needs | Done when |
|---|---|---|---|---|
| U1 (M1) | The action registry: compiled-in defaults, shared names, typed arguments, scopes and node dispatch eligibility; bindings resolve to actions; generated reference | proto, client | `13/T1`, `03/X2`, `10/P6` | every built-in action available in M1 is in the reference with its default binding in both presets; a test fails when an action has no description or way to reach it by menu. Actions shipped later register and test their own entries using the same contract. A UI-only action must export no node-handler eligibility |
| 26/U2 (M1) | Build the menu panel with groups, keys, search and mouse support. Reuse it for the pane menu · 2 days | client, tui | 26/U1, 13/T8, 13/T13a | Run every installed action from the menu through the headless driver, once by keyboard alone and once by mouse alone. |
| 26/U3 (M1) | Tab bar, title buttons, hints line and local session overview on the terminal client’s compositor · 2 days | client, tui | 13/T4, 23/V2, 13/T13a | Click each part through the headless driver. Snapshot the hints line for each focus context. List the local sessions and jump to the selected pane. |
| 26/U4 (M1) | Mouse input in the terminal client, including focus, border drag, wheel history, selection, menus and the fallback for terminals that keep the right button · 2 days | tui | 13/T5, 12/M8, 13/T13a | Run the mouse table above, excluding drag-to-move, through the headless driver and in three terminals including Windows Terminal, a GNOME or KDE terminal and one over host SSH. Use fixture targets for actions that ship later and check their dispatch. |
| U4a (M3a) | Drag a title to move a pane with drop zones; drag tabs (M3) | tui, base | `U4`, `12/M8` | the two drag rows of the mouse table, scripted; a drop never loses a pane |
| U5 (M1) | Key presets `simple` and `tmux`; first-run choice; pass-through; all direct keys optional | tui | U1, `13/T3` | a tmux user's twenty most common prefix keys work in the `tmux` preset; in `simple`, vim and a shell inside a pane lose no key except the menu key, and that one can be sent with the pass-through |
| 26/U6 (M2) | Composer behavior including the key table, steering and follow-up queue display, modes with Shift+Tab, history and its search, `$EDITOR` and attachments · 3 days | client, tui | 13/T10, 14/A9, 13/T13a | Run the composer table above as a script through the headless driver. Nothing typed is lost on interrupt, detach or reconnect. |
| 26/U7 (M2) | Register M2 `/` commands over the composer, including the M1 screen and program actions. Support aliases, templates and skills as commands, argument hints and the picker. `26/U15` registers `/help` and `26/U11` registers `/layout` · 3 days | client, config | 26/U1, 16/C4, 13/T10, 13/T13a, 13/T8, 13/T12, 15/L9, 14/A7, 16/C5, 34/C3, 15/L10, 11/S8, 17/F4, 23/V3, 16/C7, 26/U13, 14/A9 | Run each command registered through M2 except `/help` with the headless driver, including `/compact`, `/context`, `/effort` and its aliases, and `/doctor`. Check the resulting action against its implementation. Require a description and one test per command. List the remaining registrations by milestone and owner. An unknown command suggests the nearest match. Select a production model route through the `13/T8` picker with the real `15/L9` catalogue. Verify the selected route on the submitted request. `26/U17` checks complete M2 coverage. |
| 26/U8 (M2) | Resolve `@` mentions on the node and return chips with sizes. Register files with ranges, folders, panes, threads, diffs, commits and URLs in M2. Provide the resolver interface for an MCP server or extension to supply a URL fetch tool · 3 days | client, node, agent | 14/A6, 14/A9, 12/M12, 13/T10, 13/T13a | In a scripted conversation attach the right content or reference for each M2 kind. For `@url` and a pasted link, a fixture resolver returns the allowed page and size. Without a resolver the link stays a link. Refuse a forbidden mention before Send. When network policy denies a fetch, the fixture records zero calls. Use no live network. |
| U8a (M3a) | Add local agent and board-task mention resolvers | client, node, agent | `U8`, `18/T4`, `31/A1` | Scripted conversation attaches the correct agent or board task; wrong grants fail on typing, before Send. |
| U8b (M5) | Add the other-node mention resolver over the nodes view | client, node | `U8`, `23/V9` | An allowed remote node attaches its reference and a forbidden node is refused before Send. |
| U9 (M2) | Transcript interaction: fold and unfold, open file, show a command's pane, copy, edit and resend, fork from here; approval cards with buttons and keys | client, tui | 13/T9, 13/T13a, 17/F5 | each interaction in the transcript table runs by mouse and by key through the headless driver; an approval and a question are answerable in a 20×6 pane |
| U10 (M3a) | The overview: tree on one node, state, "needs you" on top, filter, live preview, actions | client, tui | `U3`, `13/T4`, `23/V4`, `12/M10`, `17/F5` | with three sessions on one node: find and jump to any pane in under five keystrokes; the preview is live. The two-node form is `13/T11`'s test at M5 (T11 needs `23/V9`; the M3a overview does not wait for it) |
| 26/U11 (M3a) | Automatic layout with smart split, `/layout` with preview, team layout rules as data and handling for a screen that is too small · 3 days | base, mux, team | 12/M8, 18/T3, 26/U7, 31/A1 | Register `/layout` with a description. Run it through the command menu and verify that preview leaves the layout untouched until confirmation. Snapshot one lead and five workers arranged readably at 120×40 and 240×60. Change the rules by file and verify the change. |
| U12 (M5) | The connect view and the commands behind it: `seam @node`, `node add`, `pair`/`join`, `ssh`, link state, errors with fixes, `doctor net` | client, tui, net, ssh, seam | 13/T15, 20/N5, 20/N14, 21/S7 | each connecting row available by M5 runs from a clean machine, timed; each of ten injected failures (node down, wrong code, expired code, relay unreachable, ssh refused…) shows a message that names the fix |
| U13 (M2) | Settings view, key editor with conflict check, theme preview | client, tui, config | 16/C1, U1, `13/T3` | a setting changed in the view is in the user file with the right origin; a conflicting key is refused with both actions named |
| U14 (M6) | Desktop: sidebar, side panel, the same menu, composer, mouse table and connect flow | desktop | `22/D4a`, `U1`, `U2`, `U3`, `U4`, `U4a`, `U5`, `U6`, `U7`, `U8`, `U8a`, `U8b`, `U9`, `U10`, `U11`, `U12`, `U13`, `26/U15`, `22/D3b` | Run the scripted tests of U2, U4, U6–U10 and U12 against the desktop app. On first launch check the hints and open `/help` in the desktop composer. Compare the available commands and aliases with the same context in `26/U15`. |
| 26/U15 (M2) | Terminal agent first run, hints, `/help` and tmux aliases. The M1 local preset choice and hints are `26/U5` and `26/U3` · 2 days | tui, client | 26/U7, 13/T13a, 26/U5, 26/U3 | Register `/help` with a description. Run it in the headless composer, check the commands for the current context and verify the tmux aliases. Check every command listed through M2 against the registry, descriptions and scripted tests, including `/help`. Exercise the first-run and help tasks of the usability pass below. |
| U16 (M1) | **M1 usability pass** and its task-list format, reused by U16a to U16e: the owner, and a person who has not seen it, each do a list of ten tasks without documentation; separately a model given only the screen text does the same list | all | `U2`, `U3`, `U4`, `U5`, `13/T13a` | every task done; each stumble is fixed or becomes an issue with a decision |
| 26/U16a (M2) | Run the M2 native-agent usability pass under U16, including production two-client recovery and the week of real use · 3 days | tui, client, node, xtask | 26/U16, 26/U6, 26/U7, 26/U8, 26/U9, 26/U13, 26/U15, 36/Q25, 14/A11, 11/S21, 35/S13, 18/W3c, 26/U17 | Race drafts, independent size owners and an approval while one client skips clipboard events. Stall a client, kill the node and verify input and disk state. Complete the agent tasks. Log the week separately from author time, fix the findings and rerun the failures before M2 exit. Require the `26/U17` route checks on this build. An unreachable advertised command blocks the pass. |
| U16b (M3a) | M3a team and board usability pass, using U16's procedure | all | `U16`, `U8a`, `U10`, `U11`, `31/A10`, `18/W5`, `32/A4` | Complete the team, boards, artifacts and worktrees task list, fix failures or record a decision. |
| U16c (M3b) | M3b short usability pass, using U16's procedure | all | `U16`, `16/C11`, `30/H8` | Complete five tasks using the MCP pickers and thread history view, fix failures or record a decision. |
| U16d (M5) | M5 remote usability pass, using U16's procedure | all | `U16`, `U8b`, `U12`, `13/T11` | Complete the remote task list, fix failures or record a decision. |
| 26/U16e (M6) | Run the M6 desktop usability pass under U16 and compare the terminal, desktop and phone on one task · 3 days | desktop, mobile, client, xtask | 26/U16, 26/U14, 22/D12, 28/R8a, 36/Q16, 30/H29, 36/Q26, 11/S8a | Exercise keyboard, mouse and input methods with installed clients. Race a stale phone action with a desktop answer. Show a failed rule without exposing a private cause. Verify each effect through an independent node reader and resolve or record each usability finding. |
| 26/U17 (M2) | Check registrations, offline completion, preview, JSON output or interactive exception · 3 days | client, seam, xtask | 26/U7, 26/U8, 03/X2, 26/U15, 13/T13a | After `/help` is registered, select every command in the table through M2 and compare it with the live registry, generated descriptions and scripted test inventory. Require one registration, description and covering case per command. List later commands with their owning packages. Invoke each action due by M2 from all its advertised M2 routes. Each later owner repeats the check on registration. A missing implementation fails. Completion works offline and performs no action, and a preview never starts a child or spends a grant. Each `seam` command gives `--json` output or is marked interactive by name; a command with neither fails. |

The U packages are behaviours and their scripted tests; the machinery they run on is built in 13 (terminal), 22 (desktop) and 12, which is why they list those packages as needs. Order: U1 to U5 with the multiplexer (M1); U4a with teams (M3a); U6 to U9 and U13 with the agent (M2); U8a, U10 and U11 with teams (M3a); U8b and U12 with the mesh (M5); U14 in M6. U8 owns the local resolver interface; other packages register their kinds and run the same scripted checks as they ship.

## Tests

Every table in this file is a scripted test: the terminal client is driven through its headless mode (`13/T13a`) with real key and mouse sequences, and the desktop app through its test driver. The task list for the usability passes is kept in the repository and grows with each milestone ("split the screen and run the tests beside the agent"; "find the agent that is waiting and answer it"; "add the build server"; "send the agent a file and a pane's output"). The model-as-user run is a cheap nightly check that the screen explains itself.

## Documentation

`docs/start/first-session.md` and `first-agent.md` are this file's flows as a walk-through; `docs/src/reference/commands.md`, `actions.md` and `keys/` are generated from the registry; `docs/src/guides/mouse.md`, `connect.md`, `from-tmux.md`. The hints line and the menu are documentation too and are reviewed as such.

## Risks and open questions

| Question | Settled by |
|---|---|
| The menu key: Ctrl+Space is taken by some input methods and by Emacs users; Alt keys are taken by some programs and terminals | U5 tests the candidates in the terminals we care about; the owner picks in the M1 usability pass; whatever is chosen is one setting |
| How much mouse a terminal gives us (hover, right button, drag outside the window) | U4's three-terminal test; nothing depends on hover or on the right button alone |
| Too many `/` commands to scan | groups, search, and the most used five shown first; measured in the usability pass |
| The mouse design is new ground: pi and Codex take the mouse only when they own the whole screen, for scrolling and selection | the M1 usability pass decides what stays on by default; every mouse action also has a menu entry and a key, so turning mouse actions off loses nothing |
| "Smart" layout that surprises | it only chooses where a *new* pane goes; it never moves existing panes without being asked, except for a team's own tab |
| Two presets doubling the documentation and tests | bindings are generated into the reference; behaviour tests name actions, not keys |
