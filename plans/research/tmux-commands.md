# tmux inventory — commands, notifications, hooks, sequences, options

Source: `references/tmux` (3.8 dev tree). Commands: every `const struct cmd_entry` in `cmd-*.c`, cross-checked against
`cmd.c:123` `cmd_table[]` (92 entries both ways). Verdicts: `v1` = needed by a person or an agent in our first version;
`later` = keep the slot, do not build now; `drop` = legacy, or replaced by a typed call in our node.
In §4 the `Evidence` column names the program whose bench recording contains the sequence — `references/tmux/bench/
recordings/<program>-<cols>x<rows>.out.gz`, 17 recordings of btop, emacs, fzf, less, neovim, top and vim, scanned by
final byte / prefix. "none" means no recording contains it (not that no program ever sends it).

## 1. Commands (92, all from `cmd_table[]` in `cmd.c`)

### 1.1 Sessions (`cmd-new-session.c`, `cmd-attach-session.c`, `cmd-kill-session.c`, `cmd-rename-session.c`, `cmd-list-sessions.c`, `cmd-lock-server.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `new-session` | `new` | Create a session (`-A` attach if it exists, `-d` detached, `-s` name, `-c` cwd, `-x/-y` size) | v1 | the entry point for everything; agents get a session per team or per job |
| `attach-session` | `attach` | Attach the client to a session (`-r` read-only, `-f` flags, `-C` control mode) | v1 | the TUI client and the desktop app both attach; `-C` is how a program attaches |
| `attach-session -C` | — | control mode: line protocol over stdin/stdout (see §2) | v1 | replaced by our typed subscription, but the *capability* is v1 |
| `kill-session` | — | Destroy sessions (`-a` all but one, `-t`) | v1 | agent/team teardown; must be safe and idempotent |
| `rename-session` | — | Rename (`-t`, `-n` no-renumber) | v1 | cheap; names are how people find a team |
| `list-sessions` | `ls` | List sessions, `-F` format | v1 | becomes `session.list` (typed), same capability |
| `has-session` | `has` | Exit status 0 if a session exists | drop | replaced by `session.get`; a status-only command is a scripting crutch |
| `switch-client` | `switchc` | Point a client at another session (`-n/-p` next/prev, `-r` read-only, `-T` key table) | v1 | several clients, one server: the core of "many clients" |
| `detach-client` | `detach` | Detach clients (`-a` others, `-s` session, `-P` kill parent, `-E` exec a command) | v1 | detach without killing work is the multiplexer's whole promise |
| `suspend-client` | `suspendc` | `SIGTSTP` a client | later | interactive only; no agent needs it |
| `lock-client` | `lockc` | Lock one client (`-t`) | later | needs the OS auth we replace with our own identity |
| `lock-session` | `locks` | Lock every client on a session | later | same |
| `lock-server` | `lock` | Lock every attached client | later | same |
| `server-access` | — | Manage the server's uid/gid ACL (`-a/-d/-l/-r`) | later | we have a network identity; a local ACL is a different feature (`server-acl.c`) |

### 1.2 Windows (`cmd-new-window.c`, `cmd-kill-window.c`, `cmd-move-window.c`, `cmd-select-window.c`, `cmd-resize-window.c`, `cmd-respawn-window.c`, `cmd-rename-window.c`, `cmd-swap-window.c`, `cmd-find-window.c`, `cmd-list-windows.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `new-window` | `neww` | Create a window (`-n` name, `-c` cwd, `-d` detached, `-P/-F` print) | v1 | a window is where panes and agent panes live |
| `kill-window` | `killw` | Destroy windows | v1 | teardown |
| `select-window` | `selectw` | Make a window current (`-n/-p/-l` and `-t` with `{start}`… ) | v1 | |
| `next-window` | `next` | Next window, `-a` alerting only | v1 | trivial, and every key table uses it |
| `previous-window` | `prev` | Previous window | v1 | same |
| `last-window` | `last` | Last (previously current) window | v1 | same |
| `link-window` | `linkw` | Link an existing window into another session (`-d` move) | later | windows shared between sessions is tmux's `winlink`; our model should not need it in v1 |
| `unlink-window` | `unlinkw` | Remove a window from a session, not destroy it (`-k` destroy) | later | same |
| `move-window` | `movew` | Move a window to another index/session (`-r` renumber) | later | falls out of `link`+`unlink`; defer with them |
| `swap-window` | `swapw` | Swap two windows (`-d` detach) | later | UI conveniences |
| `rename-window` | `renamew` | Rename a window | v1 | agent panes must be labelable; cheap |
| `resize-window` | `resizew` | Set a window's size (`-x/-y`, `-A` largest, `-a` smallest) | v1 | needed for headless/detached agent windows (`window-size manual`) |
| `respawn-window` | `respawnw` | Restart every pane in a window (`-k` kill first) | later | `respawn-pane`-only is enough in v1 |
| `find-window` | `findw` | Find a window by name/content (`-C` content, `-T` title, `-N` name, `-r` regex, `-Z` zoom) | later | a search UI; agents index their own state |
| `list-windows` | `lsw` | List windows of a session, `-F` format | v1 | becomes `window.list` |

### 1.3 Panes (`cmd-split-window.c`, `cmd-kill-pane.c`, `cmd-select-pane.c`, `cmd-swap-pane.c`, `cmd-join-pane.c`, `cmd-break-pane.c`, `cmd-resize-pane.c`, `cmd-respawn-pane.c`, `cmd-rotate-window.c`, `cmd-list-panes.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `split-window` | `splitw` | Split a window to make a pane (`-h/-v`, `-l`/`-p` size, `-b` before, `-f` full, `-d` detached, `-P/-F`, `-c` cwd, `-e` env) | v1 | the primitive an agent uses to get a terminal |
| `new-pane` | `newp` | Create a **floating** pane (`-x/-y/-X/-Y`, `-w/-h`, `-T` title, `-B` border lines, `-O` modal, `-W` wait, `-Z` over zoom) | v1 | our popups, approval prompts and the agent's own overlays |
| `kill-pane` | `killp` | Destroy panes (`-a` all others) | v1 | |
| `select-pane` | `selectp` | Make a pane active (`-d` ignore input off, `-e` enable input, `-m`/`-M` mark, `-T` title, `-P` style) | v1 | focus is a first-class thing for agents (which pane does a key go to) |
| `last-pane` | `lastp` | Previously active pane (`-d/-e`) | v1 | trivial |
| `swap-pane` | `swapp` | Swap two panes (`-d` detached, `-D` drag style) | later | layout UI |
| `join-pane` | `joinp` | Move a pane into another window (`-h/-v`, `-b`, `-l/-p`, `-s`/`-t`) | later | needed only once windows are shared/relinked |
| `move-pane` | `movep` | Move/reposition a pane (also floating: `-x/-y/-X/-Y`) | later | ditto (floating repositioning could be v1 via `resize-pane`) |
| `break-pane` | `breakp` | Pane into its own window, or make it floating (`-d`, `-n`, `-P`) | later | convenience |
| `rotate-window` | `rotatew` | Rotate panes in a window (`-D` reverse, `-Z` zoom) | later | UI |
| `resize-pane` | `resizep` | Resize a pane (`-x/-y/-L/-R/-U/-D`, `-Z` zoom toggles, `-M` mouse, `-T` trim) | v1 | `-Z` zoom is how a person reads a long agent output; sizes must be settable by an agent |
| `respawn-pane` | `respawnp` | Restart a pane's command (`-k` kill, `-c` cwd, `-e` env) | v1 | restart an agent's shell after it exits, without losing the pane position |
| `list-panes` | `lsp` | List panes (`-a` all windows, `-s` session, `-F`) | v1 | becomes `pane.list`; the state query agents need most |

### 1.4 Layout (`cmd-select-layout.c`, `cmd-rotate-window.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `select-layout` | `selectl` | Apply a layout preset (`even-horizontal/vertical`, `main-*`, `tiled`) or a layout string (`-E` spread, `-o` last, `-n` next) | v1 | our typed layout tree covers this; keep the *presets* as helpers |
| `next-layout` | `nextl` | Cycle layouts | later | UI |
| `previous-layout` | `prevl` | Cycle layouts backwards | later | UI |

### 1.5 Clients (`cmd-list-clients.c`, `cmd-refresh-client.c`, `cmd-switch-client.c`, `cmd-detach-client.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `list-clients` | `lsc` | List clients (`-F`, `-t`) | v1 | becomes `client.list`; the desktop app, TUI and control clients all appear here |
| `refresh-client` | `refresh` | Resize/flag a client: `-C XxY` (control-mode size), `-A pane:state` (stream on/off/pause/continue), `-B name:what:format` (subscribe), `-f flags` (`read-only`, `ignore-size`, `no-output`, `pause-after[=N]`, `wait-exit`, `new-layouts`), `-r pane:report`, `-c/-D/-l/-L/-q/-R/-S/-U` | v1 | **the control-mode API**: size, per-pane streams, subscriptions. Becomes our `subscription.*` and `client.resize` |
| `switch-client` | `switchc` | See §1.1 | v1 | |
| `detach-client` | `detach` | See §1.1 | v1 | |

### 1.6 Input: keys and paste (`cmd-send-keys.c`, `cmd-paste-buffer.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `send-keys` | `send` | Send keys to a pane or a client: key names, `-l` literal, `-H` one hex byte, `-N` repeat, `-M` mouse event, `-X` copy-mode command, `-R` reset palette, `-K`, `-F`, `-c` client | v1 | **the agent's keyboard**. Needs an ack (tmux has none) — our `pane.input{bytes, ack}` |
| `send-prefix` | — | Send the prefix key to a pane (`-2` secondary prefix) | v1 | trivial, and a client without it cannot type the prefix |
| `paste-buffer` | `pasteb` | Paste a buffer into a pane (`-d` delete after, `-p` bracketed, `-r` raw, `-s` separator) | v1 | bulk input; also how an agent "types" a file |

### 1.7 Buffers (`cmd-set-buffer.c`, `cmd-load-buffer.c`, `cmd-save-buffer.c`, `cmd-list-buffers.c`, `cmd-choose-tree.c` for `show-buffer`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `set-buffer` | `setb` | Create/append a named buffer (`-a`, `-b`, `-n`, `-w`) | v1 | the clipboard and inter-pane data channel; agents move text with it |
| `show-buffer` | `showb` | Print a buffer (`-b`) | v1 | reading a buffer back is how a program gets text out without `capture-pane` |
| `delete-buffer` | `deleteb` | Delete (`-b`) | v1 | |
| `list-buffers` | `lsb` | List buffers (`-F`, `-f` filter) | v1 | becomes `buffer.list` |
| `load-buffer` | `loadb` | Load a file into a buffer (`-b`, `-w`, `-` = stdin) | v1 | file → pane, and the streaming `MSG_READ_*` path |
| `save-buffer` | `saveb` | Save a buffer to a file (`-a` append, `-b`, `-`) | v1 | pane → file |

### 1.8 Copy mode (`cmd-copy-mode.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `copy-mode` | — | Enter copy mode (`-e` exit at bottom, `-H` hide position, `-M` mouse, `-q` quiet, `-u` page up) | v1 | people must scroll back; agents may use it to select |
| `clock-mode` | — | Big clock in a pane | drop | toy; 1 file, zero agent value |

### 1.9 Capture and pipe (`cmd-capture-pane.c`, `cmd-pipe-pane.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `capture-pane` | `capturep` | Capture pane content: `-a` alt screen, `-e` SGR, `-C` escape non-printables, `-T/-N/-J` trailing space handling, `-P` pending partial sequence, `-L` line numbers, `-I` line times, `-F` line flags, `-H` hyperlinks only, `-R` dump the grid (diagnostics), `-M` mode's screen, `-E/-S` range, `-p/-b` | v1 (as `pane.grid`) | **the scraping API we replace**: v1 keeps a `capture` for people/tools, but the node's answer is the cell model, not a re-render |
| `clear-history` | `clearhist` | Clear a pane's history (`-H` also hyperlinks) | v1 | long-running agents accumulate megabytes |
| `pipe-pane` | `pipep` | Pipe a pane's raw output into a command's stdin (`-o` only if no other, `-t` toggle, `-I` pipe-command) | v1 | the cheapest way to ship pane bytes to an agent or a file; keep, but on our `pane.subscribe` |

### 1.10 Options and environment (`cmd-set-option.c`, `cmd-show-options.c`, `cmd-set-environment.c`, `cmd-show-environment.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `set-option` | `set` | Set a server/session/window option (`-s`, `-w`, `-p`, `-g`, `-a/-u/-U/-o`, `-q`, `-t`) | v1 | our config is typed, but *per-scope* options and arrays are the customisability the brief asks for |
| `set-window-option` | `setw` | Same, window scope (legacy alias of `set-option -w`) | drop | one command, typed scopes |
| `show-options` | `show` | Show options (`-g`, `-s`, `-w`, `-p`, `-A`, `-H`, `-v`, single name) | v1 | introspection; also how a client learns what it may rely on |
| `show-window-options` | `showw` | Same, window scope (legacy) | drop | as above |
| `set-environment` | `setenv` | Set/remove an environment variable (`-g`, `-F`, `-r`, `-h` hidden, `-u`) | v1 | every pane's `env` comes from here; agents need per-session env |
| `show-environment` | `showenv` | Show variables (`-g`, `-h`, `-s`, `-t`, single name) | v1 | |

### 1.11 Key bindings (`cmd-bind-key.c`, `cmd-unbind-key.c`, `cmd-list-keys.c`, `cmd-send-keys.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `bind-key` | `bind` | Bind a key in a table (`-n` root, `-T` table, `-r` repeat, `-N` note, `-w`…) | v1 | the multiplexer's own input layer; our TUI client needs it |
| `unbind-key` | `unbind` | Remove bindings (`-a` all, `-n`, `-T`) | v1 | |
| `list-keys` | `lsk` | List bindings (`-a`, `-N`, `-T`, `-1`) | v1 | |

### 1.12 Hooks and events (`cmd-set-option.c` for set/show-hook, `cmd-wait-for.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `set-hook` | — | Set/remove a hook (`-g`, `-a`, `-u`, `-R`, `-p`, `-w`, `-t`) | v1 | our event stream's command-shaped face; agents hang on `pane-command-finished` |
| `show-hooks` | — | Show hooks (`-g`, `-t`) | later | introspection of our own event config |
| `wait-for` | `wait` | Block on / signal a named channel, or wait on an **event** (`-S` signal, `-L/-U` lock/unlock, `-E` event with `-F` filter, `-l` list, `-w` wake, `-v`) | v1 | the only sync primitive tmux has; we keep the shape as `signal.wait/signal.send` |

### 1.13 Formats and display (`cmd-display-message.c`, `cmd-list-commands.c`, `cmd-command-prompt.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `display-message` | `display` | Show a message, or print an expanded format (`-p`, `-a`, `-c`, `-d` delay, `-F`, `-l`, `-N`, `-v`) | v1 | `display -p '#{...}'` is the state query of record today; v1 keeps the message, our typed `query` replaces the `-p` use |
| `list-commands` | `lscm` | List commands or one command's usage (`-F`) | later | introspection; useful for our own `--help` |
| `command-prompt` | — | Open a prompt that runs a command on Enter (`-I` initial, `-p` prompts, `-T`, `-1`, `-N`, `-F`) | v1 | people need it; agents can use it for approvals in a TUI |

### 1.14 Shell and jobs (`cmd-run-shell.c`, `cmd-if-shell.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `run-shell` | `run` | Run a shell command in the background (`-b`, `-d` delay, `-C` in the client's cwd, `-t`) | v1 | job runner with `job.c`; agents shell out constantly |
| `if-shell` | `if` | Run a command if a shell command succeeds or a format is true (`-b`, `-F`, `-t`) | v1 | conditionals in config and key bindings |

### 1.15 Popups, menus, modes and pickers (`cmd-display-menu.c`, `cmd-display-panes`/`choose-*`/`customize-mode`/`switch-mode` in `cmd-choose-tree.c`, `cmd-confirm-before.c`, `cmd-show-prompt-history.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `display-popup` | `popup` | Floating pane (compatibility wrapper over `new-pane`): `-w/-h/-x/-y`, `-b` border lines, `-B`, `-s` style, `-S`, `-T` title, `-E` close on exit, `-C` close, `-k` capture all keys, `-d` cwd, `-e` env | v1 | our approval prompts and agent overlays |
| `display-menu` | `menu` | Interactive menu (`-T` title, `-x/-y`, `-s` style, `-c`, `-C` starting choice) | later | a UI widget; our clients draw menus |
| `display-panes` | `displayp` | Show pane numbers for a moment (`-b`, `-d` duration, `-t`) | later | human-only |
| `choose-tree` | — | Browse sessions/windows/panes (`-s` sessions, `-w` windows, `-Z` zoom, `-F`, `-f`, `-K`, `-N`, `-O` sort, `-t`) | later | human-only; replaced by our UI listing |
| `choose-client` | — | Pick a client | drop | |
| `choose-buffer` | — | Interactive buffer picker | drop | UI; our clients draw their own |
| `customize-mode` | — | Browse/edit options and keys (`-Z`, `-F`, `-f`) | drop | |
| `switch-mode` | — | Switch the pane's active mode | later | only meaningful with several modes |
| `confirm-before` | `confirm` | Ask y/n before running a command (`-b`, `-p` prompt, `-c` client, `-t`) | v1 | the person-side twin of a permission gate |
| `show-prompt-history` | `showphist` | Show prompt history (`-T` type) | later | |
| `clear-prompt-history` | `clearphist` | Clear it (`-T`) | later | |

### 1.16 Server (`cmd-kill-server.c`, `cmd-source-file.c`, `cmd-show-messages.c`, `cmd-list-commands.c`)

| Name | Alias | What | Verdict | Why |
|---|---|---|---|---|
| `start-server` | `start` | Start the server if not running | v1 | becomes "start the node" (supervised, cf. p4) |
| `kill-server` | — | Stop the server (all sessions) | v1 | must be deliberate and idempotent |
| `source-file` | `source` | Read commands from a file (`-F` expand formats, `-n` parse only, `-q`, `-v`) | later | our config is typed; a command-file loader is a scripting feature, not a boot requirement |
| `show-messages` | `showmsgs` | Show the server log ring (`-J`, `-T`) | later | we have real logs |
| `list-commands` | `lscm` | See §1.13 | later | |

## 2. Control-mode notifications (`control-notify.c`, `control.c`, documented in `tmux.1` §CONTROL MODE)

Protocol shape: commands in on stdin as plain lines; out comes `%begin <time> <n> <flags>` … output … `%end`/`%error`;
notifications are **deferred** while a guard is open (`control_write_guard`, `control_notify_write` → `cs->deferred`).
`%output %<pane> <data>` carries **raw pty bytes**, octal-escaped (`control_append_data`); `%extended-output %<pane>
<age-ms> : <data>` when `pause-after` is set. Everything below is a notification.

| Notification | Fields | When sent | Our typed event |
|---|---|---|---|
| `%client-detached` | client name | a client detaches (`control_client_detached_cb`) | `client.detached{client}` |
| `%client-session-changed` | client, `$session`, name | a client switches session | `client.session_changed{client,session,name}` |
| `%config-error` | error text | a config file fails (`cfg.c:255,281`) | `config.error{file,line,message}` |
| `%continue` | `%pane` | a paused pane resumes (`control_continue_pane`) | `pane.resumed{pane}` |
| `%pause` | `%pane` | a pane paused after `pause-age` (`control_check_age`) | `pane.paused{pane}` |
| `%exit` | optional reason | the control client exits (`client.c:424`) | `client.exiting{client,reason}` |
| `%layout-change` | `@window`, layout, visible layout, window flags | layout changed (`control_window_layout_changed_cb`); flags are `window_raw_flags` | `window.layout_changed{window,layout}` — carries the **JSON v2** tree |
| `%message` | text | `display-message` (`cmd-display-message.c:166`) | `server.message{text,level}` |
| `%output` | `%pane`, octal-escaped data | pane produced output (`control_write_output`) | `pane.output{pane,seq,cells}` — **cells, not bytes** |
| `%extended-output` | `%pane`, age ms, `:` data | same, with `pause-after` | `pane.output{pane,seq,age_ms}` |
| `%pane-mode-changed` | `%pane` or a mode name | a pane's window mode changed | `pane.mode_changed{pane,mode}` |
| `%paste-buffer-changed` | name | a buffer changed | `buffer.changed{name}` |
| `%paste-buffer-deleted` | name | a buffer deleted | `buffer.deleted{name}` |
| `%session-changed` | `$session`, name | the client's session changed | `client.session_changed{…}` (merge with `%client-session-changed`) |
| `%session-renamed` | name | current session renamed | `session.renamed{session,name}` |
| `%sessions-changed` | — | some session created/destroyed | `session.list_changed{}` (or drop: we have `session.created/closed`) |
| `%session-window-changed` | `$session`, `@window` | a session's current window changed | `session.window_changed{session,window}` |
| `%subscription-changed` | name, `$session`, `@window`, index, `%pane`(`-`), `:` value | a `refresh-client -B` subscription's value changed (`control_sub_change`, 1 s `monitor_timer`) | `subscription.changed{name,target,value}` — becomes a **typed predicate**, not a format |
| `%unlinked-window-add` / `%unlinked-window-close` / `%unlinked-window-renamed` | as the `%window-*` form | the window is not linked into this client's session | drop — artefact of `winlink`; our model has no unlinked windows |
| `%window-add` | `@window` | window linked into the client's session | `window.linked{window,session}` |
| `%window-close` | `@window` | window closed | `window.closed{window}` |
| `%window-pane-changed` | `@window`, `%pane` | the window's active pane changed | `window.active_pane_changed{window,pane}` |
| `%window-renamed` | `@window`, name | window renamed | `window.renamed{window,name}` |

## 3. Hooks and events

Hooks are options of type `COMMAND`, `IS_ARRAY|IS_HOOK` (`options-table.c:301-333`): 51 event hooks + 38 `after-<command>`
hooks = **89** names, at session / window / pane scope. Every event payload also gets `event` (the name) and, through
`events_fire_client/session/window/pane/winlink` (`events.c:110-198`), the target's `session`, `window`,
`window_index`, `pane` and `client` as applicable.

### 3.1 Event hooks (51)

| Hook | Scope | Payload beyond the target | Fired by |
|---|---|---|---|
| `alert-activity` | session | — | `alerts.c` |
| `alert-bell` | session | — | `alerts.c` |
| `alert-silence` | session | — | `alerts.c` |
| `client-active` | session | — | `server-client.c` (a client became active) |
| `client-attached` | session | client | `cmd-attach-session.c` |
| `client-created` | session | client | `server-client.c` |
| `client-closed` | session | client | `server-client.c` |
| `client-detached` | session | client | `server-client.c` |
| `client-focus-in` | session | client | `tty-keys.c` (terminal focus report) |
| `client-focus-out` | session | client | `tty-keys.c` |
| `client-light-theme` | session | client | `server-client.c` |
| `client-dark-theme` | session | client | `server-client.c` |
| `client-resized` | session | client, session, window, window_index, pane, `width`, `height`, `old_width`, `old_height` | `server-client.c` |
| `client-session-changed` | session | client, session, `new_session`, `old_session`, window, window_index, pane | `server-client.c` |
| `command-error` | session | — | `cmd-queue.c` on a command error |
| `marked-pane-changed` | session | pane, `new_pane`, window, `old_pane`, `marked` | `cmd-select-pane.c` |
| `pane-activity` | window/pane | pane, window | `input.c` |
| `pane-bell` | window/pane | pane, window | `input.c` |
| `pane-command-finished` | window/pane | session, window_index, window, pane, `command_line`, `command_status`, `command_start_time`, `command_end_time`, `command_duration` | `input.c` (OSC 133 `D`) |
| `pane-command-started` | window/pane | same fields | `input.c` (OSC 133 `C`) |
| `pane-created` | window/pane | session, window, window_index, pane, `pane_command`, `pane_current_path`, `created_empty`, `created_respawn` | `spawn.c` |
| `pane-died` | window/pane | pane, window | `server-fn.c` |
| `pane-exited` | window/pane | pane, window | `server-fn.c` |
| `pane-focus-in` | window/pane | pane, window | `window.c` |
| `pane-focus-out` | window/pane | pane, window | `window.c` |
| `pane-mode-changed` | window/pane | pane, window | `window.c` |
| `pane-mode-entered` | window/pane | pane, window | `window.c` |
| `pane-mode-exited` | window/pane | pane, window | `window.c` |
| `pane-moved` | window/pane | pane, `new_pane`, `old_pane`, `old_window`, `new_window`, `old_window_index`, `window_index`, `new_window_index` | `window.c` |
| `pane-prompt-opened` | window/pane | pane, window | `prompt.c` |
| `pane-prompt-closed` | window/pane | pane, window | `prompt.c` |
| `pane-resized` | window/pane | pane, window, `width`, `height`, `old_width`, `old_height` | `window.c` |
| `pane-set-clipboard` | window/pane | pane, window | `input.c` (OSC 52), `window-copy.c` |
| `pane-shell-prompt` | window/pane | session, window_index, window, pane (OSC 133 `A`/`B`) | `input.c` |
| `pane-title-changed` | window/pane | pane, window, `new_title` | `input.c`, `cmd-display-menu.c`, `cmd-select-pane.c`, `cmd-split-window.c` |
| `session-closed` | session | session | `session.c` |
| `session-created` | session | session | `cmd-new-session.c` |
| `session-added-to-group` | session | session | `session.c` (session groups) |
| `session-renamed` | session | session, `old_name`, `new_name` | `cmd-rename-session.c` |
| `session-removed-from-group` | session | session | `session.c` |
| `session-window-changed` | session | session, window, `new_window`, `window_index`, `new_window_index`, `old_window`, `old_window_index` | `session.c` |
| `window-created` | window | window | `spawn.c`, `cmd-break-pane.c` |
| `window-closed` | window | window | `window.c` |
| `window-layout-changed` | window | window (the layout is fetched by format) | `layout*.c`, `resize.c`, `cmd-*.c`, `spawn.c` |
| `window-pane-changed` | window | window, pane, `new_pane`, `old_pane` | `window.c` |
| `window-renamed` | window | window, `old_name`, `new_name` | `window.c` |
| `window-resized` | window | window, `width`, `height`, `old_width`, `old_height` | `resize.c` |
| `window-zoomed` | window | window | `window.c` |
| `window-unzoomed` | window | window | `window.c` |
| `window-linked` | session | session, window, window_index | `session.c`, `spawn.c` |
| `window-unlinked` | session | session, window, window_index | `session.c`, `spawn.c`, `server-fn.c` |

### 3.2 `after-<command>` hooks (38, all session scope, payload = the command's target)

`after-bind-key`, `after-capture-pane`, `after-copy-mode`, `after-display-message`, `after-display-panes`,
`after-kill-pane`, `after-list-buffers`, `after-list-clients`, `after-list-keys`, `after-list-panes`,
`after-list-sessions`, `after-list-windows`, `after-load-buffer`, `after-lock-server`, `after-new-session`,
`after-new-window`, `after-paste-buffer`, `after-pipe-pane`, `after-refresh-client`, `after-rename-session`,
`after-rename-window`, `after-resize-pane`, `after-resize-window`, `after-save-buffer`, `after-select-layout`,
`after-select-pane`, `after-select-window`, `after-send-keys`, `after-set-buffer`, `after-set-environment`,
`after-set-hook`, `after-set-option`, `after-show-environment`, `after-show-messages`, `after-show-options`,
`after-split-window`, `after-swap-window`, `after-unbind-key`.

Verdict for all of them: **drop** as hooks; a typed call returns its own result and any client that cares subscribes to
the state event (`window.created`, `pane.resized`, …) instead. `after-send-keys` is the one that must not be lost: it is
the closest thing tmux has to an input acknowledgement (it fires when the bytes were queued, not consumed).

## 4. Terminal sequences the emulator handles (`input.c`)

Parser is Paul Williams' DEC state machine: 17 state tables (`input.c:341-357`). Verdict rule: `v1` if a modern
full-screen program likely sends it. Evidence column cites the bench traces: `references/tmux/bench/recordings/*.out.gz`
(17 recordings of btop, emacs, fzf, less, neovim, top, vim at 3 sizes), scanned by final byte / prefix.

### 4.1 CSI (`input_csi_dispatch`, `input_csi_execute`; 44 types in `enum input_csi_type`)

| Sequence | What it does | Evidence (bench) | Verdict |
|---|---|---|---|
| `CSI n A` CUU | cursor up | btop, fzf, neovim | v1 |
| `CSI n B` CUD | cursor down | btop, fzf, neovim | v1 |
| `CSI n C` CUF | cursor right | all 7 | v1 |
| `CSI n D` CUB | cursor left | btop, emacs, fzf, neovim | v1 |
| `CSI n E` CNL | next line | none | later |
| `CSI n F` CPL | previous line | none | later |
| `CSI n G` CHA | cursor to column | fzf | v1 |
| `CSI r;c H` CUP | cursor position | all 7 | v1 |
| `CSI n I` CHT | forward tab | none | later |
| `CSI n Z` CBT | backward tab | none | later |
| `CSI n J` ED | erase display (0/1/2/3) | all 7 | v1 |
| `CSI n K` EL | erase line (0/1/2) | all 7 | v1 |
| `CSI n L` IL | insert lines | emacs, neovim, vim | v1 |
| `CSI n M` DL | delete lines | emacs, neovim, vim | v1 |
| `CSI n P` DCH | delete chars | emacs | v1 |
| `CSI n X` ECH | erase chars | neovim | v1 |
| `CSI n @` ICH | insert chars | emacs | v1 |
| `CSI n \`` HPA | cursor to column (alt form) | none | later |
| `CSI n b` REP | repeat last char | none | later |
| `CSI c` DA | device attributes → `\033[?1;2c` (+`;52` when `set-clipboard=2`, `;4` with images) | — (query, not in traces) | v1 (must answer: shells and TUIs probe) |
| `CSI > c` DA2 | secondary DA → `\033[>84;0;0c` | — | v1 (xterm version probe; ncurses/TUIs use it) |
| `CSI n d` VPA | cursor to row | emacs | v1 |
| `CSI r;c f` HVP | cursor position (alt form) | btop | v1 |
| `CSI n g` TBC | tab clear | none | later |
| `CSI n h` SM / `CSI n l` RM | mode set/reset (4 = IRM) | `CSI 4h/4l`: emacs | v1 |
| `CSI ? … h/l` SM/RM private | see §4.5 | — | v1 |
| `CSI n m` SGR | graphics: attrs, 16/256/truecolour fg/bg, underline colour, `39/49` defaults | all 7 | v1 |
| `CSI n n` DSR | device status: `5n` → `\033[0n`, `6n` → cursor position report | — (input side; our own sync barriers use it) | v1 (prompts and every "where is the cursor" probe) |
| `CSI ? n n` DSR private | `996` → report the current theme | none | later |
| `CSI n ; m $ y` DECRQSS (via `CSI … $ q` + `QUERY`) | report mode state (IRM) | none | later |
| `CSI ? … $ p` QUERY_PRIVATE | report private modes (DECCKM, DECOM, DECAWM, IRM, DECTCEM, …) | none | later |
| `CSI > 4 ; m m` MODSET | xterm modifyOtherKeys → `MODE_KEYS_EXTENDED(_2)`, gated on option `extended-keys` | none | later (only if a TUI asks; option-gated like tmux) |
| `CSI > 4 ; m n` MODOFF | turn it off | none | later |
| `CSI t` WINOPS | `18t` size in chars, `19t` size in pixels, `20t` icon label, `21t` title, `22t/23t` push/pop title, `14t` pixels-per-cell | neovim | v1 (nvim uses it to place the popup menu) |
| `CSI n q` DECSCUSR | cursor style/blink (`0`–`6`) | none (no insert mode in the traces) | v1 (nvim/vim/zsh set it on mode change; cheap) |
| `CSI r ; c r` DECSTBM | set scroll region | less, neovim, vim, emacs | v1 |
| `CSI s` / `CSI u` SCP/RCP | save/restore cursor | none | v1 (cheap, and ncurses emits it in some builds) |
| `CSI n S` SU / `CSI n T` SD | scroll up/down | none | later |
| `CSI ? … S` (SM_GRAPHICS) | sixel geometry (`?1;0;0S`) when images are compiled in | none | later |
| `CSI ? n J` / `CSI ? n K` | ED/EL with the `?` intermediate: same handler as `J`/`K`, the `?` is ignored | none | v1 (falls out of ED/EL; no separate code) |
| `CSI > 0 q` XDA (XTVERSION) | reply `DCS > \| tmux <version> ST` (`input.c:1961`) | — | v1 (a TUI that probes the terminal version should get an answer, not a timeout) |

### 4.2 ESC (`input_esc_dispatch`, 15 types)

| Sequence | What it does | Evidence | Verdict |
|---|---|---|---|
| `ESC 7` DECSC / `ESC 8` DECRC | save/restore cursor + cell | none in the traces (used by `less`/`man` paging in practice — general knowledge) | v1 |
| `ESC M` RI | reverse index (scroll down at top) | emacs, less | v1 |
| `ESC D` IND | index (scroll up) | — | v1 |
| `ESC E` NEL | next line | — | v1 |
| `ESC H` HTS | set a tab stop | none | later |
| `ESC c` RIS | full reset | none | v1 (cheap; a stuck pane needs it) |
| `ESC =` DECKPAM / `ESC >` DECKPNM | keypad application/normal | 1 per trace, most programs | v1 (state must be tracked even if we ignore it) |
| `ESC ( 0` / `ESC ) 0` SCSG | select the DEC line-drawing charset | `ESC ( B` (reset to ASCII) in neovim, 574–4755× | v1 (neovim resets it constantly; cell-width and box drawing depend on it) |
| `ESC # 8` DECALN | fill the screen with `E` (alignment test) | none | later |
| `ESC \` ST | string terminator | — | v1 |

### 4.3 OSC (`input_exit_osc`, option parser in `input.c:2899-2983`)

| Sequence | What it does | Evidence | Verdict |
|---|---|---|---|
| `OSC 0 ; t` / `OSC 2 ; t` | set the pane title (`screen_set_title`), `allow-set-title` (default on) | none in the traces (vim/less do not set titles) — agent CLIs **do** (general knowledge: pi, claude, codex all set a title) | v1 |
| `OSC 4 ; …` | set/query palette entries → reply | none | later |
| `OSC 7 ; file://…` | set the pane's cwd (`input_osc_7` → `screen_set_path`) | none in the traces; modern prompts (bash/zsh/starship, `pi`, claude) emit it | v1 (it is how we learn `cwd` without scraping) |
| `OSC 8 ; …` | hyperlinks (`hyperlinks.c`) | none | later |
| `OSC 9 ; …` | `9;4` progress bar (`input_osc_9`), `9;9` cwd alias | none | later (progress bars are a nice-to-have; `9;9` cwd comes free with `OSC 7`) |
| `OSC 10/11/12` | set/query fg/bg/cursor colour → reply, palette | none | v1 (`OSC 11;?` is how a TUI asks "light or dark", and every modern TUI does it) |
| `OSC 110/111/112` | reset those colours | none | later |
| `OSC 52 ; c ; base64` | set the clipboard (`set-clipboard`), fires `pane-set-clipboard`, adds a paste buffer | none | v1 (the only clipboard that survives a remote pane) |
| `OSC 104` | reset palette entries | none | later |
| `OSC 133 ; A/B/C/D` | semantic prompt marks: prompt/cmd/output columns + exit status per grid line, fires `pane-shell-prompt`, `pane-command-started/finished` | none in the traces (vim/less do not); bash/zsh/fish/starship/claude/pi emit it | v1 (**the structured "command finished, exit N" signal**; the reason our harness can avoid scraping) |
| `OSC 7501 ; …` | tmux-specific "program status" (`input_program_status`) | none | drop (ours to design) |

### 4.4 DCS and APC

| Sequence | What it does | Verdict |
|---|---|---|
| `DCS q …` sixel | decode and draw a sixel image (`image-sixel.c`, `ENABLE_IMAGES`) | later (v1 renders images in the desktop app itself) |
| `DCS $ q Pt ST` DECRQSS | report a setting (e.g. `m` for SGR) | later |
| `DCS tmux; … ST` | passthrough of a raw string to the client, only with `allow-passthrough` | drop (tmux-specific) |
| `APC G …` kitty graphics | `kitty_parse_input` (`image-kitty.c`) | later |
| `APC <title>` | set the pane title | drop (tmux heuristic) |
| `ESC k … ESC \` | rename the window (`allow-rename`, `automatic-rename` off) | drop (screen legacy) |
| any other `ESC P …` | dropped; e.g. vim sends `\033Pzz\033\\` (1 per trace, unrecognised, harmless) | drop |

### 4.5 Private modes (`input_csi_dispatch_sm_private` / `rm_private`)

| Mode | What it does | Evidence | Verdict |
|---|---|---|---|
| `?1` DECCKM | application cursor keys | — (input side; every shell sets it) | v1 |
| `?3` DECCOLM | 132-column switch; tmux only clears the screen | none | drop (no real terminal changes width; tmux ignores the width too) |
| `?6` DECOM | origin mode (relative to the scroll region) | none | v1 (vim/ncurses set it around region scrolls) |
| `?7` DECAWM | autowrap | fzf toggles it 390× per run | v1 |
| `?12` | cursor blinking | none | later |
| `?25` DECTCEM | cursor visible | all 7 | v1 |
| `?47` / `?1047` | alternate screen (47 also saves/restores nothing; 1047 = alt buffer) | none (all use `?1049`) | later (cheap, old TUIs) |
| `?1049` | alternate screen + save cursor | btop, emacs, fzf, less, neovim, vim | v1 (**every** full-screen program) |
| `?1000` / `?1002` / `?1003` | mouse: click / button-drag / any-motion | 1000: fzf; 1002: btop, fzf, neovim; 1003: none | v1 (`?1002` is the floor; `?1003` shares the code) |
| `?1004` | focus in/out reports | emacs, neovim | v1 (and we need focus for the desktop app's "active pane") |
| `?1005` | UTF-8 mouse encoding | none | drop (obsolete; `?1006` replaced it) |
| `?1006` | SGR mouse encoding | btop, fzf, neovim | v1 |
| `?2004` | bracketed paste | emacs, fzf, neovim, vim | v1 |
| `?2026` | synchronized output (`screen_write_start_sync`/`end_sync`) | btop 204/202, neovim **684/688** per recording | v1 (the single most-used throughput feature in the traces) |
| `?2031` | theme-change notifications | none | later (tmux 3.8 only) |

## 5. Options that matter for correctness (`options-table.c`, 211 entries; these ~40)

| Option | Default | What it does | Verdict |
|---|---|---|---|
| `escape-time` | 10 ms (server scope) | how long to wait before a lone `ESC` is a key | v1 — a client-side setting for us; a wrong value breaks vim's `Esc` |
| `history-limit` | 2000 lines (session) | scrollback per pane | v1 — decide its cost (`grid_reflow` is O(history) on resize) |
| `focus-events` | 0 (session) | send focus events to applications (`?1004`) | v1 — a pane that never learns it lost focus misbehaves |
| `extended-keys` | `off` = 0 (server; `off`/`on`/`always`) | request/allow xterm modifyOtherKeys (`CSI > 4;m`) | v1 — without it, `Ctrl+Enter`, `Shift+Enter`, `Ctrl+.` are unrepresentable (agent TUIs use them) |
| `extended-keys-format` | `xterm` = 1 (server; `csi-u`/`xterm`) | spelling of extended key sequences | v1 |
| `allow-passthrough` | `off` (window; `off`/`on`/`all`) | permit `DCS tmux;` passthrough to the client | drop — tmux-specific; we own both ends |
| `set-clipboard` | `external` = 1 (server; `off`/`external`/`on`) | honour `OSC 52` writes: `external` forwards them to the client terminal only, `on` also creates a paste buffer | v1 — the only clipboard across ssh |
| `synchronize-panes` | 0 (window) | send typed keys to every pane in the window | v1 — tmc-style "type to all agents" depends on it |
| `remain-on-exit` | `off` (window; `off`/`on`/`failed`/`key`/`failed-key`) | keep a pane (and its screen) after its command exits | v1 — an agent pane must survive its shell exiting, with output intact |
| `window-size` | `latest` (window) | how a window's size is chosen: `largest`, `smallest`, `manual`, `latest` | v1 — with several clients (desktop app + TUI) this decides every pane's pty size |
| `aggressive-resize` | 0 (window) | with `smallest`: size a pane to its session instead of the whole window | v1 — the difference between a shared window being usable or not |
| `terminal-features` | `xterm*:clipboard:ccolour:cstyle:focus:title…` (server) | declares what the *client* terminal supports (32 names in `tty-features.c`: `title osc7 mouse clipboard hyperlinks AX RGB 256 Esgr ecmasgr overline usstyle bpaste focus appesc cstyle ccolour strikethrough sync extkeys margins Rect rectfill ignorefkeys Sxl sixel kittygraphics Iscrl imagescroll progressbar programstatus pointer utf8`) | v1 — replaced by our capability handshake, but the *list* is the vocabulary we need |
| `terminal-overrides` | `linux*:AX@` (server) | per-terminal terminfo overrides | drop — we do not do terminfo |
| `default-terminal` | `tmux-256color` (server) | `TERM` for panes | v1 — what the programs inside see |
| `alternate-screen` | 1 (window) | allow apps to use the alternate screen | v1 |
| `scroll-on-clear` | 1 (window) | push the screen into history on `ED 2` | v1 — otherwise a `clear` in an agent pane destroys scrollback |
| `assume-paste-time` | 1 ms (session) | treat rapid input as a paste (no key lookup) | v1 — bulk `send-keys`/paste handling |
| `mouse` | on (session) | recognise the mouse and mouse bindings | v1 |
| `mode-keys` | `emacs` (window) | copy-mode key set (`emacs`/`vi`) | v1 |
| `allow-rename` | 0 (window) | let programs rename the window (`ESC k`) | drop |
| `allow-set-title` | 1 (window) | let programs set the pane title (OSC 0/2, APC) | v1 — it is how an agent names its pane |
| `destroy-unattached` | `off` (session; `off`/`on`/`keep-last`/`keep-group`) | destroy a session when its last client detaches | v1 — decides whether an agent's work survives a disconnect (p4's idle-out vs keep) |
| `exit-empty` | 1 (server) | exit the server when there are no sessions | v1 |
| `exit-unattached` | 0 (server) | exit when no client is attached | v1 — a daemon that quits when the app closes is a bug for us |
| `detach-on-destroy` | `on` (session; `off`/`on`/`no-detached`/`previous`/`next`) | detach or switch client when its session is destroyed | v1 |
| `renumber-windows` | 0 (session) | renumber windows when one closes | later |
| `base-index` / `pane-base-index` | 0 / 0 | first window / pane index | later (cosmetic) |
| `status-interval` | 15 s | status line refresh | later — but it also paces `monitor.c` subscriptions, which we replace |
| `display-time` | 750 ms | message duration | later |
| `message-limit` | 1000 | server message ring | later |
| `prompt-history-limit` | 100 | | later |
| `visual-bell` / `visual-activity` / `visual-silence` | off | draw alerts instead of a bell | later |
| `monitor-bell` / `monitor-activity` / `monitor-silence` | 1 / 0 / 0 | which alerts fire | later (the *events* matter, the presentation does not) |
| `bell-action` / `activity-action` / `silence-action` | any/other/other | what an alert does (`none`, `any`, `current`, `other`) | later |
| `xterm-keys` | 1 | send xterm-style function keys | v1 (input encoding) |
| `repeat-time` | 500 ms | repeat window for bindings (`-r`) | later |
| `lock-after-time` | 0 | idle lock | drop (our identity, not the OS user's) |
| `pane-border-status` / `pane-border-lines` / `pane-scrollbars` | off / single / off | pane chrome | later (desktop app draws it) |
| `wrap-search` / `copy-mode-match-style` | 1 / cyan | copy-mode behaviour | later |
| `sixel`-family (`Sxl`, `sixel`, `kittygraphics` features) | off | image protocols | later |
