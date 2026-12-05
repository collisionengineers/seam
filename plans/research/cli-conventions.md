# CLI conventions — `/` commands, keys, mentions, pickers, mouse

What the agent CLIs people already know actually do, checked in source, against `../areas/26-interaction-design.md`
("26"). Sources: **pi** (`../../references/pi/packages/coding-agent`, `../../references/pi/packages/tui`), **Codex**
(`../../references/codex/codex-rs/tui`, `codex-rs/config/src/tui_keymap.rs`), and for the ones we have no source for, only what the
tmux-controller repo states: **agy** is well documented in `../../../docs/references/antigravity/` (its own vendor docs, fetched
2026-12-03), **Claude Code** has one indirect source (`../../../docs/references/antigravity/migration/claude-code.md`) and the
skills; **opencode** has nothing here but `../../../skills/agent-teams/opencode.md` (integration behaviour, not UI). Everything
without a citation is marked **not verified** and must not be designed against.

*Revision note: `26-interaction-design.md` was edited while this check ran (21:58); the comparisons use the revision
read at 21:30–21:45 and every 26 line number given was re-checked against the 21:58 revision. The 21:58 revision changed
the Esc-twice row (now "a picker of your earlier messages") and added `@mcp:server/…` to the mention table; the two
rows in §2.3 and §3 that touch them are marked with their 26 line.*

## 1. Slash commands

### 1.1 pi — 24 built-in (`../../references/pi/packages/coding-agent/src/core/slash-commands.ts:19-43`)

Paths in this section are under `../../references/pi/packages/coding-agent/`: dispatch is a chain of string compares in `src/modes/interactive/interactive-mode.ts:3447-3587`; the list below is the one
the autocomplete shows. Commands with an argument hint accept `"/name arg"`.

| Command | What it does | Arguments | Source |
|---|---|---|---|
| `/settings` | Open the settings menu | — | `slash-commands.ts:20`, dispatch `interactive-mode.ts:3447` |
| `/model` | Select model (opens the selector) | `<provider/model>`, with fuzzy argument completion over available models | `:21`, `:3457`, argument completion `interactive-mode.ts:881-898` |
| `/tree` | Navigate the session tree (switch branches) | — | `:22`, `:3525` |
| `/thinking` | Set the thinking level | `<level>`, completed from the model's levels | `:23`, `:3463`, `:901-913` |
| `/scoped-models` | Enable/disable the models Ctrl+P cycles through | — | `:24`, `:3452` |
| `/export` | Export the session (HTML default, or a path: .html/.jsonl) | optional path | `:25`, `:3469` |
| `/import` | Import a JSONL session, keeping its id and cwd | path | `:26`, `:3474` |
| `/share` | Share the session (Radius artifact or GitHub gist) | — | `:27`, `:3479` |
| `/bug` | Report a bug | `<description>` | `:28`, `:3484` |
| `/copy` | Copy the last agent message | — | `:29`, `:3490` |
| `/name` | Set the session display name | name | `:30`, `:3495` |
| `/session` | Session info and stats | — | `:31`, `:3500` |
| `/changelog` | Show changelog entries | — | `:32`, `:3505` |
| `/hotkeys` | Show all keyboard shortcuts | — | `:33`, `:3510` |
| `/fork` | New fork from a previous user message | — | `:34`, `:3515` |
| `/clone` | Duplicate the session at the current position | — | `:35`, `:3520` |
| `/trust` | Save the project-trust decision | — | `:36`, `:3530` |
| `/login` | Configure provider authentication | `<provider>`, completed | `:37`, `:3535`, `:916-928` |
| `/logout` | Remove provider authentication | — | `:38`, `:3541` |
| `/new` | Start a new session | — | `:39`, `:3546` |
| `/compact` | Compact the context now | optional message | `:40`, `:3551` |
| `/resume` | Resume another session | — | `:41`, `:3577` |
| `/reload` | Reload bindings, extensions, skills, prompts, themes, context files | — | `:42`, `:3557` |
| `/quit` | Quit | — | `:43`, `:3582` |

Not in the list but dispatched: `/debug` (`:3562`), two easter eggs (`:3567`, `:3572`). **pi has no `/help`** — `/hotkeys`
and the hints do that job. Skills and prompt templates are commands too: templates by bare name (`:934-940`), skills as
`/skill:<name>` (`:944-957`), extensions by their registered command name (`:949-967`); a name that collides with a built-in
is skipped with a warning (`:859-873`).

### 1.2 Codex — 64 built-in (`../../references/codex/codex-rs/tui/src/slash_command.rs:12-91`)

Enum order **is** popup order ("DO NOT ALPHA-SORT", `:11-12`). `supports_inline_args` (`:175-216`) decides which accept
arguments; the popup shows name + description only, with no argument hint (`bottom_pane/command_popup.rs:243-251`), and
aliases are hidden from the list (`:27-33`).

| Command (alias) | What it does | Inline args | Source |
|---|---|---|---|
| `/model` | Choose model and reasoning effort | yes | `:15` (desc `:138`) |
| `/presets` | Run or save reusable prompts and slash commands | | `:16` |
| `/daybreak` | Turn Daybreak on or off | | `:17` |
| `/ide` | Include IDE selection and open files as context | yes | `:18` |
| `/permissions` | Choose what Codex is allowed to do | yes | `:19` (desc `:150`) |
| `/keymap` | Remap TUI shortcuts | yes | `:20` |
| `/vim` | Toggle Vim mode for the composer | | `:21` |
| `/setup-default-sandbox` | Set up the elevated agent sandbox | | `:23` |
| `/experimental` | Toggle experimental features | | `:24` |
| `/approve` (AutoReview) | Approve one retry of a recent auto-review denial | | `:26` (desc `:155`) |
| `/memories` | Configure memory use and generation | | `:27` |
| `/skills` | Use skills | | `:28` |
| `/import` | Import setup, project and recent chats from Claude Code | | `:29` |
| `/hooks` | View and manage lifecycle hooks | | `:30` |
| `/review` | Review current changes | yes | `:31` (desc `:103`) |
| `/rename` | Rename the current thread | yes | `:32` |
| `/new` | Start a new chat during a conversation | yes | `:33` |
| `/archive` | Archive this session | | `:34` |
| `/delete` | Permanently delete this session | | `:35` |
| `/resume` | Resume a saved chat | yes | `:36` |
| `/fork` | Fork the current chat | yes | `:37` |
| `/worktree` | Start or continue in a new worktree | | `:38` |
| `/app` | Continue this session in the Desktop app | | `:39` |
| `/init` | Create an AGENTS.md | | `:40` |
| `/compact` | Summarize to free context | | `:41` |
| `/config` | Configure preferences | | `:42` |
| `/recap` | Summarize the current conversation now | | `:43` |
| `/plan` | Switch to Plan mode | yes | `:44` (desc `:144`) |
| `/voice` | Start/stop voice; `/voice settings` | yes | `:45` (desc `:145`) |
| `/goal` | Set or view the goal for a long-running task | yes | `:46` |
| `/agents` | Open the agent command center | | `:47` |
| `/side`, `/btw` | Start a side conversation | yes | `:48-49` |
| `/copy` | Copy the last response or part of it | | `:50` |
| `/export` | Export the conversation as markdown | yes | `:51` |
| `/raw` | Toggle raw scrollback for copy-friendly selection | yes | `:52` |
| `/tui` | Choose the TUI mode for the next launch | | `:53` |
| `/diff` | Show git diff, untracked included | | `:54` |
| `/mention` | Mention a file | | `:55` |
| `/status` | Session configuration and token usage | | `:56` |
| `/daemon` | Manage the local background server | | `:57` |
| `/rc` (`/remote`) | Manage remote control for the background server | yes | `:58-59` (desc `:123`) |
| `/warnings` | Retained warnings and diagnostics | | `:60` |
| `/cd` | Change the working directory | yes | `:61` |
| `/pwd` (`/cwd`) | Show the working directory | yes | `:62-63` (desc `:127`) |
| `/usage` | Account usage, or a usage-limit reset | yes | `:64` |
| `/debug-config` | Config layers and requirement sources | | `:65` |
| `/title` | Which items appear in the terminal title | yes | `:66` |
| `/statusline` | Which items appear in the status line | yes | `:67` |
| `/theme` | Syntax-highlighting theme | | `:68` |
| `/pets` (`/pet`) | Choose or hide the terminal pet | yes | `:69-70` |
| `/mcp` | List MCP tools; `/mcp verbose`, `/mcp login <name>` | yes | `:71` (desc `:158-160`) |
| `/apps` | Manage apps | | `:72` |
| `/plugins` | Browse plugins | | `:73` |
| `/logout` | Log out | | `:74` |
| `/quit`, `/exit` | Exit Codex | | `:75-76` |
| `/feedback` | Send logs to maintainers or save a ZIP | | `:77` |
| `/rollout` | Print the rollout file path | | `:78` |
| `/ps` | List background terminals | | `:79` |
| `/stop` (`/clean`) | Stop all background terminals | | `:80-81` |
| `/clear` | Clear the terminal and start a new chat | yes | `:82` |
| `/test-approval` | Send a test approval request | | `:83` |
| `/subagents` (MultiAgents) | Switch between this session's subagents | | `:84-85` |
| `/debug-m-drop`, `/debug-m-update` | "DO NOT USE" | | `:87-90` |

### 1.3 Merged: the concept, three names, and what 26 calls it

"26" = `../areas/26-interaction-design.md`; the 26 column names its command or says *missing*.

| Concept | pi | Codex | 26 | Note |
|---|---|---|---|---|
| new conversation | `/new` `slash-commands.ts:39` | `/new` `slash_command.rs:33` | `/new` | agree |
| clear the screen/session | `/new` (no separate clear) | `/clear` `:82` (also Ctrl+L clear terminal, `keymap.rs:2012`) | `/clear` | Codex splits *clear* from *new*; pi does not; 26 has both, fine |
| resume a session | `/resume` `:41` | `/resume` `:36` | `/resume` | agree |
| fork / branch from here | `/fork` `:34`, `/clone` `:35`, `/tree` `:22` | `/fork` `:37` | `/fork`, `/tree` | pi distinguishes fork-from-a-message from clone-at-position; 26 does not name the clone |
| compact | `/compact` `:40` | `/compact` `:41`, `/recap` `:43` | `/compact` | Codex adds a read-only recap; 26 **missing** `/recap`-like |
| export | `/export` `:25` (HTML/**jsonl**) | `/export` `:51` (markdown) | `/export` | same word, different formats |
| copy the last answer | `/copy` `:29` | `/copy` `:50` (also a `/copy` picker for part of it) | `/copy` | agree |
| rename | `/name` `:30` | `/rename` `:32` | `/rename` | 26 follows Codex |
| model | `/model` `:21` + Ctrl+L `keybindings.ts:50` + Ctrl+P cycle `:42` | `/model` `:15`, no key | `/model` | pi has keys for it, Codex does not |
| reasoning level | `/thinking` `:23` + Shift+Tab cycle `:34` + Ctrl+T toggle `:52` | `/model` carries effort; Alt+, / Alt+. `keymap.rs:2027-2034`; Shift+Up/Down | `/effort` | three different words for one concept; 26's `/effort` matches none |
| permissions / mode | none (no permission modes; project trust only, `../../references/pi/packages/coding-agent/docs/security.md:3`) | `/permissions` `:19`; Shift+Tab = collaboration mode `shortcut_overlay.rs:223-226` | `/mode` (aliases `/permissions`, `/approvals`) | **26 adds `/approvals`,** which neither has; agy calls it `/permissions` (`../../../docs/references/antigravity/cli/commands/permissions.md`) |
| project trust | `/trust` `:36` | `/setup-default-sandbox` `:23` (sandbox, not trust) | *missing* | 26 has no trust command though it has `trust` in the areas |
| create AGENTS.md | none | `/init` `:40` | `/init` | 26 follows Codex |
| review my changes | none | `/review` `:31` | `/review` | 26 follows Codex |
| git diff | (via `!git diff`) | `/diff` `:54` | `/diff` | 26 follows Codex |
| mention a file | `@` only | `/mention` `:55` **and** `@` | `@` only | Codex has a command *and* the sigil |
| skills | `/skill:<name>` `interactive-mode.ts:942-957` | `/skills` `:28` | `/skills` | pi's are per-skill commands, Codex's is one browser |
| MCP | (none in the composer; MCP tools are tools) | `/mcp` `:71` | `/mcp` | 26 follows Codex |
| tools | (none) | (none — `/mcp` lists MCP) | `/tools` | **26 is the only one** |
| agents / subagents | (team tools, not commands) | `/agents` `:47`, `/subagents` `:85` | `/agents` | agree enough |
| side conversation | (none) | `/side`, `/btw` `:48-49` | *missing* | 26 has no side conversation |
| plan mode | (no mode) | `/plan` `:44` | `/mode → plan` | 26 reaches Plan through `/mode`; Codex has a command *and* Shift+Tab |
| worktree | (no concept in the composer) | `/worktree` `:38` | *missing* | 26 has no `/worktree` |
| move to another app | (none) | `/app` `:39` (Desktop app) | *missing* | 26 has `/connect` but no "open in the desktop" |
| background shells | `!cmd` only | `/ps` `:79`, `/stop` `:81` | *missing* | 26 has no list of running shells |
| settings | `/settings` `:20` | `/config` `:42` | `/settings` | 26 follows pi |
| key map | `/hotkeys` `:33` (read-only) | `/keymap` `:20` (remap), `/tui` `:53` | `/keys` | all three differ; 26's `/keys` does remap, like Codex |
| theme | (a selector in `/settings`) | `/theme` `:68`, `/statusline` `:67`, `/title` `:66` | `/theme` | Codex splits three; 26 has two of them |
| status / usage | `/session` `:31` | `/status` `:56`, `/usage` `:64` | `/status`, `/usage` | agree with Codex |
| diagnostics | (none) | `/debug-config` `:65`, `/warnings` `:60` | `/doctor` | word is 26's own; agy has no doctor either |
| help | **none** (`/hotkeys` `:33`) | **none** | `/help` | **neither has `/help`**; agy does (`reference.md:36`) |
| quit / detach | `/quit` `:43`; Ctrl+D `keybindings.ts:29` | `/quit`, `/exit` `:75-76` | `/quit`, `/detach` | detach is a multiplexer idea, correct for 26 |
| share / publish | `/share` `:27` | (none) | *missing* | 26 has no share |
| import from another tool | `/import` `:26` (JSONL) | `/import` `:29` (from Claude Code) | *missing* | 26 has no import of an existing session |
| feedback / bug | `/bug` `:28` | `/feedback` `:77` | *missing* | 26 has no feedback command |
| interpolate a prompt template | bare `/name` `:934-940` | `/presets` `:16` | "every template as `/name`" | 26 follows pi |
| namespaced commands | `/skill:<name>` | `/mcp login`, `/voice settings` (sub-args) | `/server:name` for MCP prompts | 26's `server:name` is like Claude's `/<plugin>:<name>` (`../../../docs/references/antigravity/migration/claude-code.md:64`), not like either of these |

## 2. Keys in the composer

### 2.1 pi

| Key (Windows/WSL in brackets) | Action | Source |
|---|---|---|
| Enter | submit (`turn/start`); while streaming it **steers** | `../../references/pi/packages/tui/src/keybindings.ts:144`; steer path `interactive-mode.ts:3625` |
| Alt+Enter (**Ctrl+Q**) | queue a **follow-up** (waits until the agent finishes) | `core/keybindings.ts:68-71`; `interactive-mode.ts:4819-4826` |
| Shift+Enter, Ctrl+J | insert a newline | `../../references/pi/packages/tui/src/keybindings.ts:143` |
| Esc | abort the run and put queued messages back in the editor; also aborts a running `!` shell, or leaves `!` mode | `../../references/pi/packages/coding-agent/src/core/keybindings.ts:27`; `interactive-mode.ts:3312-3320` |
| Esc, then Esc within 500 ms (empty editor) | the configured double-escape action: **`tree` (default)**, `fork` (a user-message picker) or `none` | `interactive-mode.ts:3311-3338`; default `core/settings-defaults.ts:43`; setting `settings-selector.ts:606-611` |
| ↑ / ↓ at the first / last line | prompt history | `tui.editor.historyPrevious`/`Next` declared `../../references/pi/packages/tui/src/keybindings.ts:74-81` (no default key of their own: the editor falls back to up/down at the boundaries) |
| Ctrl+X | copy selection or last assistant message | `:64-67` |
| Ctrl+O | **toggle tool output** (verbosity) | `:51` |
| Ctrl+T | toggle thinking blocks | `:52-55` |
| Ctrl+G | open the message in `$EDITOR` | `:60-63` |
| Ctrl+V (**Alt+V**) | paste files/images/clipboard | `:76-79` |
| Ctrl+C | clear the editor (`app.clear`) | `:28`; handler `interactive-mode.ts:3341` |
| Ctrl+D | exit when the editor is empty | `:29`; `interactive-mode.ts:3342` |
| Ctrl+Z | suspend to background (not Windows) | `:30-33` |
| Shift+Tab | **cycle thinking level** | `:34-37` |
| Ctrl+P / Alt+P | cycle model forward / backward | `:42-49` |
| Ctrl+L | open the model selector | `:50` |
| Alt+↑ (**Alt+Q**) | restore queued messages into the editor | `:72-75` |
| Ctrl+R | rename the session (**not** history search) | `:108-111` |
| Ctrl+Shift+F (**Ctrl+F**) | search the transcript (alt screen) | `../../references/pi/packages/tui/src/keybindings.ts:192-195` |
| Ctrl+Shift+↑/↓ (**Ctrl+↑/↓**) | jump to previous / next semantic prompt | `../../references/pi/packages/tui/src/keybindings.ts:184-191` |
| — no key — | new session, session tree, fork, resume (commands only) | `:80-83` (`defaultKeys: []`) |

### 2.2 Codex

| Key (defaults) | Action | Source |
|---|---|---|
| Enter | submit | `keymap.rs:2042` |
| **Tab** | **queue** the message while running (the same key when idle = send) | `keymap.rs:2043`; label `shortcut_overlay.rs:213-221` |
| Ctrl+J, Ctrl+M, Enter, Shift+Enter, Alt+Enter | insert a newline (all wired by default) | `keymap.rs:2054-2060` |
| Esc | interrupt the turn | `keymap.rs:2026` |
| Esc, then Esc | **backtrack**: browse earlier user prompts, ←/→ to choose, Ctrl+T for details, Enter reverts to before that prompt and reopens it in the composer | `app_backtrack.rs:1-16`; gate `chatwidget.rs:1845` |
| Ctrl+C | interrupt while running, quit when idle (double-press quit exists but is compiled **off**) | `shortcut_overlay.rs:240-247`; `bottom_pane/mod.rs:255-266` |
| Ctrl+R / Ctrl+S | history search previous / next | `keymap.rs:2048-2049` |
| Shift+Left, Alt+↑ | edit a queued message | `keymap.rs:2037` |
| Shift+Right, Alt+↓ | prompt-stack back | `keymap.rs:2038` |
| Ctrl+O | **copy** (not verbosity) | `keymap.rs:2011` |
| Ctrl+T | open the transcript | `keymap.rs:2005` |
| F3 / F4 / F2 | find text / inspect activity / warnings | `keymap.rs:2006-2009` |
| Ctrl+G | external editor | `keymap.rs:2010` |
| Ctrl+V, Ctrl+Alt+V | paste image | `keymap.rs:3123-3124` |
| Ctrl+L | clear the terminal | `keymap.rs:2012` |
| Alt+R | toggle raw output | `keymap.rs:2015` |
| Ctrl+/ | toggle side conversation | `keymap.rs:2016` |
| Shift+Tab | **cycle collaboration mode** (Default ↔ Plan), only when the server offers modes | `shortcut_overlay.rs:223-226`; `collaboration_modes.rs:1-24`; `protocol/src/config_types.rs:687-699` |
| Alt+, / Alt+. (also Shift+Down / Shift+Up) | less / more reasoning effort | `keymap.rs:2027-2034` |
| Ctrl+] | skip a question | `keymap.rs:2039` |
| F8 / F9 | voice on/off, mute | `keymap.rs:2023-2024` |
| **no key** | previous/next **permission** mode — `default_bindings![]` | `keymap.rs:2035-2036` |
| `?` | the keyboard shortcut overlay | `keymap.rs:2044-2047` |
| Alt+Z (Ctrl+Z on Windows) / F7 | undo | `keymap.rs:1967-1976` |
| Vim mode | full modal editing when `/vim` is on (normal/operator/text-object/search contexts) | `keymap/bindings.rs:407-470` |

### 2.3 Merged against 26's composer table (`../areas/26-interaction-design.md:61-78`)

| 26 says | pi | Codex | Verdict |
|---|---|---|---|
| text + Enter sends; while working it is queued as *steering* | same (Enter = steer while streaming) | **Enter submits, Tab queues**; a queued message is a follow-up-style queue, not a steer | **26 follows pi**; Codex gives the queue its own key |
| Alt+Enter queues a *follow-up* | same (`:68-71`) | Alt+Enter = **newline** | **26 follows pi**; on Codex this key is dangerous to copy only because it also inserts a newline there — do not reuse Alt+Enter for newline if 26 keeps it for follow-up (26 does; fine) |
| Shift+Enter, Ctrl+J, `\`+Enter = newline | Shift+Enter, Ctrl+J | Ctrl+J, Ctrl+M, Enter, Shift+Enter, Alt+Enter | 26 matches pi; the **`\`+Enter "universal slash escape"** is agy's, not pi's or Codex's (`../../../docs/references/antigravity/cli/prompting.md:39`) |
| Esc interrupts, Esc twice = a picker of earlier messages, the chosen one back in the composer to edit and resend (`26:70`) | Esc aborts; **Esc Esc opens the session tree** by default (or a user-message picker) | Esc interrupts; **Esc Esc backtracks**: browse earlier prompts, Enter reverts to before that prompt and reopens it in the composer | **26 now follows Codex exactly** (its 21:58 revision); pi's double-Esc goes to a *tree navigator*, a different destination |
| Shift+Tab cycles modes `plan → ask → edit → auto` (`26:71`) | Shift+Tab cycles **thinking level** | Shift+Tab cycles **collaboration mode** (Default/Plan); permission modes have **no key** | **26 follows Claude Code/agy** (agy: `default → accept-edits → auto → plan`, `cli/modes.md:33`), not pi or Codex; naming it "mode" for *permissions* collides with Codex's use of the word for Plan/Default |
| ↑/↓ at the boundaries = history | yes | yes, plus Ctrl+R **history search** | agree; 26's Ctrl+R for history search follows **Codex** (pi uses Ctrl+R for *rename*) |
| Ctrl+R searches messages | Ctrl+R **renames the session** | Ctrl+R history search | 26 follows Codex |
| Ctrl+O toggles verbosity (`26:74`) | Ctrl+O = toggle tool output | Ctrl+O = **copy** | 26 follows pi |
| Ctrl+G external editor | yes | yes | agree (agy too: `cli/reference.md:89`) |
| Ctrl+V / drop = attach | Ctrl+V (Alt+V on Windows) | Ctrl+V, Ctrl+Alt+V | agree |
| Ctrl+C clears input, second press detaches | Ctrl+C clears; Ctrl+D exits | Ctrl+C interrupts/quits | 26's two-stage Ctrl+C is nearest pi+agy (`cli/reference.md:80`: Ctrl+C interrupts, twice exits) |
| Tab accepts a completion | Tab = autocomplete | Tab = **queue** when the popup is closed; in a popup Tab accepts | a conflict 26 does not have (its popup-accept Tab is the same, and it has no queue key) |
| (no row) | Alt+Enter follow-up, Alt+↑ dequeue | Tab queue, Shift+Left/Alt+↑ edit a queued message, Shift+Right/Alt+↓ stack back | **26 is missing "edit/remove a queued message" by key** — it offers click/`↑`/`×` in the transcript (`26:75`) but no key, while both others bind one |
| (no row) | — | `?` shortcut overlay | 26 calls this ⌘/Ctrl+Space menu; Codex's `?` is a *display*, pi's `/hotkeys` likewise; 26's single menu is a superset |
| (no row) | — | Vim mode (`/vim`) | 26 says "vim and emacs presets later" (`26:17`); Codex ships Vim **now** |

## 3. Mentions and prefixes

| Sigil | pi | Codex | 26 | Verified? |
|---|---|---|---|---|
| `@` | fuzzy **file** picker anywhere in the line, backed by `fd`, quoted `@"path with spaces"` supported; inserts the **path text** into the prompt (docs: "Type `@` … instead of entering its full path") | **file search** popup; the path is inserted as an **atomic element** with a binding (sigil, mention, path) so it round-trips as a mention, and it takes precedence over the slash popup so `/review @docs/...` works | one fuzzy menu over files **and** panes, agents, tasks, threads, diffs, urls, `@mcp:server/…` and other nodes; inserts a **chip** the node resolves | pi `../../references/pi/packages/tui/src/autocomplete.ts:319-334, 501-515`; pi docs `../../references/pi/packages/coding-agent/docs/quickstart.md:88`; Codex `bottom_pane/chat_composer.rs:2636, 2825, 2956-2990`; Codex help "Mention files" `shortcut_overlay.rs:204` |
| `!` at line start | run a bash command, output **added to the context** | enter shell mode (`is_bash_mode`) and run it; the `!` is kept as a prefix in history | run in the agent's shell pane, output added | pi `interactive-mode.ts:3589-3604`; Codex `chat_composer.rs:3692-3700`; Codex help "Shell command" `shortcut_overlay.rs:205` |
| `!!` | run bash **excluded from the context** | **not found** | same as pi (excluded) | pi `interactive-mode.ts:3590-3591` |
| `$` | not found | **tool mention** (`TOOL_MENTION_SIGIL = '$'`), resolved and injected by the core | not found | Codex `utils/plugins/src/mention_syntax.rs:6`; resolution `core/src/plugins/mentions.rs:25-27` |
| `#` | not found | not found | `#12` = a task link | **26 only** |
| `/` at line start | command menu | command popup | command menu | both |
| `\` at end of line + Enter | not found | not found | a newline | **agy only** (`cli/prompting.md:39`) |
| thread/task mention by name | — | `@name` resolves a **thread** path (`task_mentions::valid_thread_path`) | `@thread`, `@task` | Codex `chat_composer.rs:2977-2981` |
| image/file drop or paste | Ctrl+V / Alt+V | Ctrl+V, Ctrl+Alt+V | Ctrl+V, drag and drop | both have paste; **drag and drop unverified in both** |

## 4. Pickers and menus

| Picker | pi | Codex | 26 |
|---|---|---|---|
| command menu | editor autocomplete under the line: fuzzy over name; each row shows `argumentHint — description`; skills match on the bare name too; max rows from a setting | a popup **above** the composer, two columns (name, description), max **8** rows, fuzzy `match_command_name`, aliases hidden, no argument hints | "panel with groups and keys, search box"; "a command with arguments shows their hint as you type" |
| model | `/model` selector (fuzzy over id/provider/name, `[provider]` badge, current and default markers, sort current→default→provider) and a Ctrl+P cycle; `scoped-models` limits the cycle | `/model` popup: model list with descriptions, then a reasoning-effort popup for models that need it | `/model` → the one picker widget |
| reasoning level | `/thinking` + Shift+Tab + Ctrl+T | effort is part of `/model` and Alt+, / Alt+. | `/effort` |
| session resume | `/resume` list: fuzzy **tokens or a regex**, sort `threaded/recent/relevance`, scope current/all, age column, Ctrl+P path toggle, Ctrl+S sort, Ctrl+R rename, Ctrl+D delete | `/resume` picker with cwd filter, provider filter, filter mode, a **transcript preview** pane, paginated loading | `/resume` |
| permissions/mode | none | `/permissions` overlay; approval overlay with `approve / approve for session / approve for prefix / deny / decline` (`keymap/bindings.rs:521-529`) | `/mode`; approval card with `y / a / n` + Tab for a message |
| theme | inside `/settings` | `/theme` (`/statusline`, `/title`, `/pets`) | `/theme` |
| agents | team tools (`msg_send`, …), no picker | `/agents` command center, `/subagents` switcher, an `agents` keymap context | `/agents` |
| keyboard help | `/hotkeys` prints the table | `?` draws a **keyboard diagram** with the live binding on each key (`shortcut_overlay/keyboard.rs`), `Ctrl+Space` starts a selection | `≡`/Ctrl+Space menu = action list with bindings |
| file/mention popup | file names from `fd`, directories included | file search popup with match list | files + the extra kinds |
| transcript search | Ctrl+Shift+F, then Enter/Ctrl+G forward, Shift+Enter/Ctrl+Shift+G back | F3 in the transcript overlay | `/` in the menu |

## 5. Mouse

| What | pi | Codex | 26 |
|---|---|---|---|
| capture | **alt screen only**: enables 1000/1002/1003/1004/1006 (`../../references/pi/packages/tui/src/tui-alt-screen.ts:67-69`); in the main screen the terminal keeps the mouse (selection is the terminal's) | `MouseCapture::Inherit` = capture **only when the TUI owns the screen**, or Enabled/Disabled by config (`tui.rs:700-720`) | always, "in the terminal too" |
| wheel | scrolls the viewport, with acceleration heuristics per platform and per terminal (`tui/wheel-scroll.ts:1-30`); the alt screen multiplies by 5 | scrolls the transcript (PageUp/PageDown are the keys) | scrolls the pane's history |
| selection | **app-owned in the alt screen**: character/word granularity, double-click word (500 ms), copy-on-select, OSC 52 (`tui-alt-screen.ts:81-83, 175-199`) | the terminal's (mouse not captured in inline mode); Ctrl+Space *starts a selection* in the transcript | app-owned, double/triple click, Shift+drag to bypass |
| clicks on UI | one: the header logo (`interactive-mode.ts:275-283`) | link hover and clicks in the transcript (`tui.rs:736` link_hover) | everything: tabs, borders, buttons, titles, menus |
| drag | not found | not found | borders, panes, tabs |
| right-click menus | not found | not found | an explicit part of the design (with a fallback because some terminals keep the button) |

26's claim "the mouse always works" is **ahead of both**: neither CLI has pane-style mouse affordances; pi's is limited to
selection/scroll in the fullscreen view, Codex's to whatever the terminal does plus transcript links.

## 6. Where 26 differs from both, and what 26 is missing

### 6.1 26 differs from both

| 26 does | both others do |
|---|---|
| Shift+Tab cycles **permission** modes | pi cycles *thinking level*; Codex cycles *collaboration mode* (Default/Plan) and has **no key** for permissions (agy and Claude use Shift+Tab for permission modes, which is where 26's choice comes from) |
| Alt+Enter = follow-up | pi agreees; Codex uses Alt+Enter for a **newline** |
| Ctrl+O = verbosity | pi agrees; Codex's Ctrl+O is **copy** |
| Ctrl+R = history search | Codex agrees; pi's Ctrl+R is **rename** |
| Enter while working = **steer** | pi agrees; Codex needs **Tab** to queue at all and Enter always submits |
| one menu (`≡`/Ctrl+Space) for every action | Codex has `?` (a diagram, no action) and the `/` popup; pi has `/hotkeys` (a printed table) and the `/` popup |
| `!` runs in "the agent's own shell pane" and *adds* output | pi/Codex run it locally in the session, and pi's `!!` is the way to keep output out of the context |
| `@` covers panes, agents, tasks, threads, diffs, urls, nodes | both others: files only (`@`), plus Codex's separate `$` for tools and `@name` for a thread |
| `#12` for a task | neither has any `#` meaning |
| `/help` | **neither has `/help`** (agy does) |
| `/detach` as a command | neither has a detach concept (a multiplexer idea) |
| `/split`, `/tab`, `/zoom`, `/float`, `/layout`, `/overview`, `/connect`, `/nodes`, `/pair`, `/ssh`, `/run`, `/jobs`, `/team`, `/tasks`, `/mail`, `/inbox`, `/spawn` | neither has any of these — they have no panes, teams or network (correct for 26, but they are not "conventions") |

### 6.2 26 is missing (things both others have a row for)

| Missing in 26 | pi | Codex |
|---|---|---|
| **A key to edit/remove a queued message** (26 offers click, `↑` or `×` in the transcript only) | Alt+↑ dequeue `keybindings.ts:72-75`; Esc puts all queued text back `interactive-mode.ts:3313` | Shift+Left / Alt+↑ edit, Shift+Right / Alt+↓ stack back `keymap.rs:2040-2041` |
| **A shortcut overlay that *shows* keys** | `/hotkeys` `slash-commands.ts:33` | `?` keyboard diagram `keymap.rs:2044`, `shortcut_overlay/keyboard.rs:1-5` |
| **Session tree / branch navigation** (26 has /tree, but no key and no "branches" view) | `/tree`, double-Esc default action, Ctrl+←/→ fold `keybindings.ts:84-91` | `/fork`, `/archive`, `/delete`, resume picker, Esc-Esc backtrack |
| **Export/import of a session** | `/export` (HTML/jsonl), `/import` | `/export` (markdown), `/import` (from Claude Code), `/rollout` |
| **Transcript raw/copy mode** | Ctrl+Shift+F search + copy-on-select | `/raw`, Ctrl+O copy, Ctrl+Space selection |
| **A "side conversation"** | — | `/side`, `/btw`, Ctrl+/ |
| **Worktree from the composer** | — | `/worktree` |
| **"Continue in the desktop app"** | — | `/app` |
| **List/stop background shells** | `!` only | `/ps`, `/stop` |
| **A goal for a long task** | — | `/goal` |
| **Voice** | — | `/voice`, F8/F9 (agy: F5 for dictation, `cli/reference.md:99`) |
| **Vim keys in the composer** | — | `/vim`, full modal keymap `keymap/bindings.rs:407-470` |
| **A trust command** | `/trust` | (sandbox setup only) |
| **Feedback/bug** | `/bug` | `/feedback` |
| **Share** | `/share` | — (one only, so not "both") |
| **A named preset library of prompts/commands** | prompt templates as `./name` | `/presets` |
| **A `/help`-like "what can I type"** | `/hotkeys` | `?` |

## Not verified (no source here)

- **Claude Code**: only `../../../docs/references/antigravity/migration/claude-code.md` and `../../../skills/` say anything — that
  its slash commands are markdown files in `~/.claude/commands/*.md` with `$ARGUMENTS`/`$1` placeholders, imported as
  `/name` (`:64`), that plugins give namespaced `/<plugin>:<name>` commands (`:95`), that skills are
  `~/.claude/skills/*/SKILL.md`, that subagents are `~/.claude/agents/*.md`, that instructions are `CLAUDE.md`, and its
  tool names (Read/Glob/Grep/Edit/MultiEdit/Write/Bash/WebSearch/WebFetch, `:66-71`). `../../../skills/agent-teams/SKILL.md:18`
  gives its permission-mode names (`default`, `plan`, `acceptEdits`, `bypassPermissions`) and `../../../skills/delegate/SKILL.md`
  adds `dontAsk`. **Its keys, its `/` command list, its `@` behaviour, its pickers and its mouse are not verified.** 26's
  Shift+Tab cycle and its `/permissions` claim are therefore inherited from convention, not from a checked source.
- **opencode**: nothing here describes its interface. `../../../skills/agent-teams/opencode.md` covers its **permission modes**
  (`plan`/`manual`/`acceptEdits`/`auto`/`dontAsk`), that it has **no sandbox**, that subagents run in the background, and
  that tmc's tools appear to it as `tmc_<tool>`. **No `/` commands, keys, mentions or mouse of opencode are verified.**
- **agy** is the one of the three we can check: 50+ slash commands with categories and aliases
  (`../../../docs/references/antigravity/cli/reference.md:11-55`, 48 entries), `@` file completion (`cli/using.md:21`), `\`+Enter newline
  (`cli/prompting.md:39`), Esc/Ctrl+C/Ctrl+L semantics (`reference.md:72-75`), Enter/Shift+Enter/Ctrl+J, Shift+Tab modes,
  Ctrl+V paste, Ctrl+O detail toggle, Ctrl+R artifact review, Ctrl+G editor, Ctrl+K approve, Alt+J next waiting subagent
  (`reference.md:83-89`), and the typeahead command menu (`reference.md:9`).

## Counts

- pi: **24** built-in slash commands (plus 3 hidden), **43** app keybindings and **47** TUI keybindings, each with a default (some deliberately empty) and a description.
- Codex: **66** slash commands (64 real + 2 "DO NOT USE"), **13** keymap contexts (`keymap/bindings.rs:35-46, 330-529`), the `?` overlay listing 23 shortcuts in three groups (`shortcut_overlay.rs:199-273`).
- Merged table 1: **37** concepts. **11** use the same word in all three (`/new`, `/resume`, `/fork`, `/copy`, `/compact`,
  `/export`, `/model`, `/init`, `/review`, `/diff`, `/quit`); **8** match one of the two (`/clear`=Codex, `/rename`=Codex,
  `/settings`=pi, `/status`=Codex, `/usage`=Codex, `/theme`=Codex, `/skills`=Codex, `/mcp`=Codex); the other **18** are
  words of 26's own (`/effort`, `/mode`, `/keys`, `/doctor`) or concepts only it has (panes, teams, machines, `/help`,
  `/tools`) or that only the others have (`/plan`, `/worktree`, `/app`, `/ps`, side conversation, `/share`, `/import`,
  `/bug`).
- Composer: **15** rows against 26's table. 26 matches **pi** on 7 (Enter=steer, Alt+Enter=follow-up, Shift+Enter/Ctrl+J newline,
  Ctrl+O verbosity, Ctrl+G editor, Ctrl+V paste, Esc interrupt then a second Esc) and **Codex** on 4 (Ctrl+R history search,
  Ctrl+C's two stages, Ctrl+G, Ctrl+V); **4** match neither (Shift+Tab's meaning, the queue key, `/help`, `#`); **2** are traps
  where copying the other CLI would break 26 (Codex's Alt+Enter = newline, Codex's Ctrl+O = copy).
- "26 is missing": **17** items both-or-one others have and 26 has no row for; of those, **9 are in both** others.
