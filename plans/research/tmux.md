# tmux — research note

Version studied: `references/tmux`, development tree whose `CHANGES` opens with
"CHANGES FROM 3.7c TO 3.8" → **3.8 (pre-release)**. `PROTOCOL_VERSION` is **8**
(`references/tmux/tmux-protocol.h:23`). This matters: 3.8 has features that older
tmux does not (floating + modal panes, JSON layouts, an event system, redraw
scenes with damage tracking, OSC 133 marks, image support, `wait-for` events).
Everything below is cited by path; function names are given where the path alone
is not enough.

## 1. What it is

Three processes/roles, one Unix socket, `imsg` messages (OpenBSD `imsg` over
`AF_UNIX SOCK_STREAM`, `references/tmux/compat/imsg.c`, `MAX_IMSGSIZE 16384`).

```
tmux (client)  --igsmsg-->  tmux server  --> pty per pane --> child process
   |                          |  |  |
   |                    grid/screen model (VT emulator)
   |                          |
   +<-- terminal output <-- tty.c (ANSI writer)
```

* **Server**: one per socket, forked and `daemon(1,0)`-ed on first use
  (`proc_fork_and_daemon`, `references/tmux/proc.c`). Owns *all* state: sessions,
  windows, panes, ptys, children, grids, options, key tables, command queues.
  Single-threaded, one libevent loop (`proc_loop` → `event_loop(EVLOOP_ONCE)`,
  `references/tmux/proc.c`, `server_loop` in `references/tmux/server.c`).
* **Client**: thin. Opens the socket, sends identity, passes **its own stdin and
  stdout fds to the server via imsg fd-passing** (`MSG_IDENTIFY_STDIN` /
  `MSG_IDENTIFY_STDOUT`, `client_send_identify` in `references/tmux/client.c`;
  server side `server_client_dispatch_identify` in
  `references/tmux/server-client.c`). After that the *server* writes terminal
  escape sequences straight into the client's tty fd; the client only relays
  keys and signals. A client is either a one-shot **command client** (waits for
  its command's reply, `client_dispatch_wait`) or an **attached client**
  (`CLIENT_ATTACHED`, keys forwarded, `client_dispatch_attached`).
* **Panes**: each pane is a pty + a forked child + a virtual screen. Pane output
  is read by the server, fed through the VT parser (`input.c`), which drives the
  screen/grid model. Nothing is echoed to the client as raw passthrough; the
  server re-renders.
* **Socket**: `TMUX_SOCK` = `$TMUX_TMPDIR:/tmp` (`references/tmux/tmux.h:94`),
  resolved to `<dir>/tmux-<uid>/<label>`, mode `0700` dir, socket created with
  `server_create_socket` (`references/tmux/server.c`). One lock file per socket
  so two first-time clients don't race to start two servers
  (`client_get_lock`, `references/tmux/client.c`).
* **No config reload daemon, no IPC beyond the socket.** Config is
  `/etc/tmux.conf:~/.tmux.conf` parsed by `cfg.c` (310 lines) as a command list.

## 2. The map

Totals: **120,017 lines** — 157 `.c` (112,764), 5 `.h` (5,355), `cmd-parse.y`
(1,898). Plus `compat/` 47 files (5,507 lines of OpenBSD/portability shims),
`regress/` 379 shell tests, `bench/` 29 scripts + 17 pty recordings (2.0 MB),
`fuzz/` 13 libFuzzer targets, `tmux.1` 9,712 lines.

30 biggest files (`wc -l *, references/tmux`):

| Lines | File | What |
|---|---|---|
| 7998 | `window-copy.c` | copy/view mode: selection, search, 260 functions |
| 7416 | `format.c` | `#{...}` format engine, 223 format entries, 40+ modifiers |
| 4477 | `tmux.h` | all structs; the de-facto schema |
| 4208 | `input.c` | VT parser (17 state tables) + OSC/DCS handlers |
| 3731 | `server-client.c` | client lifecycle, key routing, mouse, resize, redraw loop |
| 3533 | `screen-write.c` | all drawing primitives onto a screen/grid |
| 3285 | `tty.c` | terminfo-driven ANSI writer, cursor, backpressure |
| 3165 | `window.c` | window/pane lifecycle, pty read/write, buffer accounting |
| 2922 | `window-customize.c` | options UI mode |
| 2412 | `screen-redraw.c` | scene/span/damage redraw system |
| 2397 | `layout.c` | layout tree, resize, floating clamp, z-order |
| 2273 | `options-table.c` | 211 option declarations incl. 90 hooks |
| 2141 | `grid.c` | cell storage, history, reflow, cell→text |
| 2078 | `tty-keys.c` | client-side key/mouse escape decoding |
| 1898 | `cmd-parse.y` | yacc grammar for the command language |
| 1857 | `mode-tree.c` | choose-tree/find-window UI |
| 1799 | `prompt.c` | command prompt / popup prompt |
| 1693 | `image-kitty.c` | kitty graphics protocol |
| 1686 | `window-tree.c` | tree model behind mode-tree |
| 1686 | `format-draw.c` | draw a format string (status lines) |
| 1564 | `image-sixel.c` | sixel images |
| 1548 | `options.c` | option storage, scope lookup, arrays |
| 1446 | `image-grid.c` | image placement per grid line |
| 1363 | `cmd-find.c` | target-resolution (`-t`) state machine |
| 1323 | `colour.c` | colour names, palettes, theme colours |
| 1263 | `layout-custom.c` | layout string v1 + JSON v2 read/write |
| 1238 | `window-panes.c` | display-panes / pane scrollbar interaction |
| 1122 | `control.c` | **control mode** (the machine interface) |
| 1112 | `tty-term.c` | terminfo load/caps |
| 1109 | `arguments.c` | argv/option-flag parsing (`args_parse`) |
| 977 | `cmd-queue.c` | command queue, groups, guards, callbacks |

By role:

| Component | Path | Lines | What it does |
|---|---|---|---|
| server bootstrap | `server.c` | 577 | socket create, fork/daemon, accept, tidy timer, exit policy |
| peer/event plumbing | `proc.c` | 408 | imsg peers, signal→event bridge, fd-passing setup |
| client | `client.c` | 813 | connect, identify, key read, exit reasons, `-CC` DCS wrapper |
| client↔server state | `server-client.c` | 3731 | one `struct client` per connection: tty, keys, size, redraw, control |
| control mode | `control.c`, `control-notify.c` | 1122+381 | line protocol, `%output` queueing, guard blocks, notifications |
| data model | `session.c` `window.c` `layout*.c` | 852+3165+2397+1263+788 | session→winlink→window→pane tree; layout cells |
| VT emulator | `input.c`, `screen.c`, `screen-write.c`, `grid*.c` | 4208+931+3533+2141+315 | parse bytes → mutate cells |
| renderer | `screen-redraw.c`, `tty.c`, `tty-draw.c`, `colour.c` | 2412+3285+486+1323 | model → spans → escape sequences per client |
| spawn/jobs | `spawn.c`, `job.c`, `resize.c` | 789+450+490 | forkpty, argv/env/cwd, `run-shell`/pipelines, size negotiation |
| command language | `cmd-parse.y`, `cmd.c`, `cmd-queue.c`, `cmd-find.c`, `arguments.c` | 1898+919+977+1363+1109 | parse, queue, expand formats, resolve targets, run |
| formats | `format.c` | 7416 | 223 variables, modifiers, `#()` jobs, time limit |
| options/hooks/keys | `options.c`, `options-table.c`, `hooks.c`, `key-bindings.c` | 1548+2273+519+815 | 211 options, 90 hooks, key tables |
| events | `events.c`, `events-payload.c`, `monitor.c` | 199+672+696 | named events with typed payloads; format subscriptions |
| agents of the above | `alerts.c` 315, `paste.c` 358, `file.c` 937, `json.c` 1001, `utf8.c` 1082, `server-acl.c` 232, `menu.c` 718, `prompt.c` 1799, `mode-tree.c` 1857 | | bells, buffers, fd streaming, JSON, unicode, multi-user ACL |

### 2.1 Server and client protocol

Message types (`references/tmux/tmux-protocol.h`):

| Group | Types |
|---|---|
| version | `MSG_VERSION`(12) — carries `PROTOCOL_VERSION` in `hdr.peerid & 0xff`, checked per message in `peer_check_version` (`proc.c`) |
| identify (100+) | `FLAGS`, `TERM`, `TTYNAME`, `STDIN`(**fd**), `ENVIRON`, `DONE`, `CLIENTPID`, `CWD`, `FEATURES`, `STDOUT`(**fd**), `LONGFLAGS`, `TERMINFO` |
| lifecycle (200+) | `COMMAND`, `DETACH`, `DETACHKILL`, `EXIT`, `EXITED`, `EXITING`, `LOCK`, `READY`, `RESIZE`, `SHELL`, `SHUTDOWN`, `SUSPEND`, `UNLOCK`, `WAKEUP`, `EXEC`, `FLAGS` |
| file streaming (300+) | `READ_OPEN`/`READ`/`READ_DONE`/`READ_CANCEL`, `WRITE_OPEN`/`WRITE`/`WRITE_READY`/`WRITE_CLOSE`/`WRITE_DONE` (used for `load-buffer`/`save-buffer`/`pipe-pane` source files, `file.c`) |

Handshake order (client, `client_send_identify`): flags, longflags, term, feature
bitmask, ttyname, cwd, terminfo caps, stdin fd, stdout fd, pid, environ…,
`IDENTIFY_DONE`. Server refuses to run commands until `CLIENT_IDENTIFIED`; the
server loop only drains a client's queue once identified (`server_loop`,
`server.c`).

The protocol is **not stable, not versioned per-field, and not documented**;
there is no framing beyond imsg; `PROTOCOL_VERSION` is a single byte carried on
every message. Almost all semantics live in what `MSG_COMMAND` contains (a
packed argv) — i.e. the real interface is the *command language*, not the imsg
layer.

Sizes: no per-message type for "session/window/pane state". All state queries go
through commands (`list-sessions -F ...`, `display-message -p ...`) whose output
is text or format expansions.

Attach/detach: `attach-session` marks `CLIENT_ATTACHED`; `detach-client` sets
`c->exit_type = CLIENT_EXIT_DETACH` (`server_client_detach`) and the server sends
`MSG_DETACH` back; the client prints `[detached]` and exits. `DETACHKILL` also
`SIGHUP`s the parent (`client_main`, `client.c`). Detach is **not** "close the
connection": the server may keep the pane and streaming state. `session->attached`
counts clients; the window size is negotiated from *all* clients attached to it
(`resize.c`: `clients_calculate_size`, `default_window_size`,
`recalculate_sizes`), which is why one small client can shrink everyone's window.
`window-size` (window scope) decides: default `latest` = size of the most
recently used client; also `largest`, `smallest`, `manual`
(`options-table.c:2019`, `WINDOW_SIZE_*` in `tmux.h`); headless sessions fall
back to `default-size` `80x24` (`options-table.c:909`).

Several clients on one session: each client has its own `struct tty`, its own
`struct redraw_scene` (`client->redraw_scene`, `tmux.h`), its own status line and
its own key-table state. The pane/grid model is shared. Each client is redrawn
independently in `server_client_check_redraw` (`server-client.c`).

### 2.2 Data model

```
session ($n)  --RB tree of--> winlink (@n, index) --1:1--> window (@n)
   curw, lastw stack                                        |
                                                layout_root: tree of layout_cell
                                                  - LEFTRIGHT / TOPBOTTOM node
                                                  - WINDOWPANE leaf -> window_pane (%n)
                                                            |
                                            screen + grid (+ history), pty fd, child pid
```

| Struct | Where | Notes |
|---|---|---|
| `struct session` | `tmux.h:1718` | id, name, cwd, `curw`, `lastw` stack, `windows` RB tree, options, environ, `attached` count, `statusat` |
| `struct winlink` | `tmux.h:1612` | **the join table**: `idx` (the number the user sees), `session`, `window`, alert flags. One window can be linked into many sessions with different indexes (`server_link_window`, `server-fn.c`) |
| `struct window` | `tmux.h:1531` | `active`, `modal`, `was_zoomed`, `panes` TAILQ, `z_index` TAILQ (floating z-order), `layout_root`, `saved_layout_root`, `sx/sy`, `manual_sx/sy`, name, `latest`, alerts timers |
| `struct window_pane` | `tmux.h:1390` | id, `layout_cell`, `screen`/`base` screen, `ictx` (parser), `fd` + `bufferevent`, `pid`, argv/cwd/shell, `offset`/`base_offset` (output accounting), `modes` stack, program/title state, palette, `osc`-derived `cmd_line`/`cmd_status`, resize queue |
| `struct layout_cell` | `tmux.h:1681` | `type`, `LAYOUT_CELL_FLOATING` flag, parent, `g` geometry `{sx,sy,xoff,yoff}`, `fg` (saved floating geometry), `wp`, children |
| `struct screen` | `tmux.h:1148` | `grid`, cursor, `rupper/rlower` scroll region, mode bits, `saved_grid`/`saved_cell` (alt screen), tabs, selection, `write_lines` batching list, hyperlink table, progress bar |
| `struct grid` | `tmux.h:1004` | `linedata`, `hsize`, `hlimit`, `hscrolled`, generations |
| `struct grid_line` | `tmux.h:987` | `celldata` (packed `grid_cell_entry`), `extddata` (overflow), `cellused/cellsize`, per-line `time`, `osc133_data`, flags, images |
| `struct grid_cell` | `tmux.h:941` | logical cell: `utf8_data`, `attr` (16-bit attr set incl. 5 underline styles), `fg/bg/us` (int: palette/256/truecolour), `link` (hyperlink id) |

Cells: `grid_cell_entry` is 5 bytes `__packed` (union: either a `u_int offset`
into the line's extd array, or inline 8-bit attr/fg/bg/data), and
`grid_need_extended_cell` (`grid.c`) spills to `grid_extd_entry` (24 bytes:
`u_int` glyph + attr + flags + fg + bg + us + link) only
when a cell needs 256/truecolour, hyperlinks or a multi-byte char. So an 80×24
plain pane is ~9.6 KB of cells, and a full-colour TUI pane maybe 2–3×.

Floating panes: yes, this tree has them, in depth.
`LAYOUT_CELL_FLOATING` marks a leaf; floating cells keep their position in the
tree (`layout.c` header comment: "This position is retained through cell state
changes such as floating or hiding"), plus `window->z_index` for stacking,
`layout_cell_zindex`, `layout_resize_floating_pane`, `layout_clamp_floating_panes`.
`window->modal` is a single "modal" floating pane (used by buffer editing) that
blocks interaction with other panes (`PANE_CLOSEONCLICK`, `PANE_CAPTUREALLKEYS`,
`PANE_CLOSEONCANCEL`). `new-pane` creates floating panes (`cmd-split-window.c`,
`cmd_new_pane_entry`).

Layout strings (`layout-custom.c`): **v1** is the classic
`80x24,0,0{40x24,0,0,1,...}` format; **v2 is JSON** with `{"V":2,"L":{"t":"h|v|p","w":..,"h":..,"x":..,"y":..,"c":[..]}}`
and per-leaf `I` (pane id), `i` (index), `l` (last-visited index), `a` (active),
`z` (z-index). v1 is documented in the file as "will be removed". Presets in
`layout-set.c`: even-horizontal/vertical, main-horizontal/vertical (+ mirrored),
tiled.

### 2.3 The terminal emulator

| Stage | File | Facts |
|---|---|---|
| parser | `input.c` | Paul Williams' DEC ANSI parser, table-driven: 17 state tables declared at `input.c:341-357` (`ground`, `esc_enter`, `esc_intermediate`, `csi_enter/parameter/intermediate/ignore`, `dcs_enter/parameter/intermediate/handler/escape/ignore`, `osc_string`, `apc_string`, `rename_string`, `consume_st`). Changes from the reference model documented at `input.c:24-42`: 7-bit only, UTF-8, OSC may end with BEL, APC handled like OSC, `ESC k … ESC \` window rename, and ESC inside DCS passes bytes through to the client. |
| param handling | `input.c` | `param_buf[64]`, `param_list[24]`, fast path `input_csi_parse` for pure-numeric CSIs (only when `log_get_level()==0`) |
| requests | `input.c` | `input_add_request` + 500 ms `INPUT_REQUEST_TIMEOUT`; palette (OSC 4/10/11) and clipboard (OSC 52) queries are queued and replayed to the pane, `INPUT_REQUEST_QUEUE` for ordered replies |
| semantics | `input.c` → `screen_write.c` | every CSI/OSC/DCS/SGR case calls one `screen_write_*` primitive |
| model ops | `screen-write.c` | cursor moves, `insertcharacter`/`deletecharacter`/`insertline`/`deleteline`/`clear*`, `alignmenttest`, scroll region, `reverseindex`, batching |
| storage | `grid.c` | `grid_scroll_history`, `grid_trim_history`, `grid_collect_history`, `grid_reflow` (resize rewrap; `grid_reflow_join`/`grid_reflow_split`), `grid_string_cells` (cell line → text with SGR) |
| cell → text | `grid.c` | `grid_string_cells*` is what `capture-pane -e` uses: it *reconstructs* escape sequences from the model |

Supported terminal features I verified in the code/docs: alternate screen
(`MODE` + `saved_grid`, `SCREEN_IS_ALTERNATE`), scroll regions, origin mode,
autowrap, insert mode, ACS/DEC special graphics (`tty-acs.c`,
`GRID_ATTR_CHARSET`), tabs, 256/truecolour (`colour.c`), underline styles 1–5 and
underline colour (`fg/bg/us`), overline, strikethrough, hyperlinks (OSC 8,
`hyperlinks.c`), title + title stack, theme notifications
(`MODE_THEME_UPDATES`), bracketed paste (`MODE_BRACKETPASTE`), focus events
(`MODE_FOCUSON`), four mouse encodings (`MODE_MOUSE_STANDARD/BUTTON/UTF8/SGR`,
`MODE_MOUSE_ALL`), **synchronized output** (`MODE_SYNC`, 2026), kitty keyboard
(`MODE_KEYS_EXTENDED`, `MODE_KEYS_EXTENDED_2`), DECRQSS/XDA (`INPUT_CSI_QUERY*`),
cursor style (`DECSCUSR`), cursor blink/very-visible, **kitty + sixel images**
(`image-kitty.c`, `image-sixel.c`, gated on `ENABLE_IMAGES`), **OSC 133 semantic
prompt marks** per grid line (`grid_line.osc133_data`: prompt/cmd/output columns
+ exit status), **OSC 9;4 progress bars** (`input_osc_9`, `progress_bar`).

Costs (structure read from code, not measured — no builds allowed here):

* Parse is one table lookup + function call per byte, amortised in batches of the
  evbuffer read; `input_parse_buffer` feeds whatever arrived.
* A plain cell is 5 bytes; extended cells allocate a per-line array that is
  realloc'd by `grid_reserve_extended_cells` and compacted by `grid_compact_line`.
  Full-colour full-screen redraws are the expensive case.
* History scroll is O(1) (`grid_scroll_history` moves `linedata` pointers);
  trimming is amortised; but **resize with reflow is O(history)**
  (`grid_reflow`). `history-limit` default 2000 (`options-table.c:952`).
* `screen_write_stop` batches pane writes with a **5 ms timer**
  (`screen_write_start_batch`, `tv_usec = 5000`): the emulator deliberately caps
  itself at ~200 model updates/s unless a full flush is forced. That is a latency
  floor for anything that wants to react to pane output.

### 2.4 Redraw to clients

`screen-redraw.c` is not the old "draw every cell of every pane" design; 3.8
builds a **scene** per client and puts it into **spans**, with **damage
rectangles**:

* `redraw_build_cells` → a `struct redraw_build_cell` per visible cell, marking
  type (pane / outside / empty / status / border / scrollbar / menu) and the data
  needed to draw it; `redraw_make_scene` joins adjacent same-type cells into
  `struct redraw_span` runs, grouped per line and per type (`redraw_span_type`).
* The scene is cached in `client->redraw_scene`, invalidated on offset/size
  change or generation bump (`redraw_invalidate_scene`,
  `redraw_get_scene`).
* Damage: `redraw_damage_window`, `redraw_damage_scroll`,
  `redraw_collapse_damage`, max 16 rectangles (`REDRAW_DAMAGE_MAX`) then
  collapse to one; `redraw_client_damage` redraws only those rectangles.
* Writing: `redraw_draw_span` → `tty_draw_line` → `tty_putn`/`tty_putcode*`
  into `tty->out` evbuffer → `tty_write_callback` writes to the client fd.
  Two phases: text then images (`REDRAW_PHASE_COUNT`), so images never corrupt
  text. UTF-8 isolates are emitted around border drawing to stop wide/combining
  characters bleeding across cells.
* Backpressure: `tty_block_maybe` — if `tty->out` exceeds
  `TTY_BLOCK_START = 1 + sx*sy*8` bytes for longer than a 10 ms grace, the buffer
  is **drained and counted as discarded** (`c->discarded`), and after 100 ms the
  client is flagged blocked so the server stops reading the pane buffer. Slow
  clients are served by dropping, not by growing memory.
* Pane output accounting: each pane keeps `offset.used` (what has been parsed)
  and `base_offset`; `server_client_check_pane_buffer` advances `base_offset` to
  the minimum of all consumers (control clients, `pipe-pane`) and drains, so the
  pty read can be paused when nobody can consume. `PANE_MAXIMUM 10000` /
  `WINDOW_MAXIMUM 10000` in `tmux.h:111,115`.

### 2.5 PTY and jobs

| Step | Path | Notes |
|---|---|---|
| spawn | `spawn.c` `spawn_pane` | builds argv/cwd/env (`TMUX_PANE=%n`, `TERM`, `SHELL`), sizes `winsize` incl. pixels, `sigfillset`+block around fork, `fdforkpty(ptm_fd, &wp->fd, wp->tty, NULL, &ws)`; child: `environ_push`, `proc_clear_signals`, `closefrom(3)`, execvp/shell |
| read | `window.c` `window_pane_read_callback` | `input_parse_buffer(wp, buf, len)`, then `control_write_output` for each control client, then `pipe-pane` fd |
| write (keys) | `window.c` `window_pane_key` → `input_key_pane` (`input-keys.c`) | `key_code` → bytes; bracketed paste wrapping; `synchronize-panes` copies to siblings (`window_pane_copy_key`) |
| resize | `resize.c`, `server-client.c` `server_client_check_pane_resize`, `window.c` `window_pane_send_resize` | `TIOCSWINSZ` on the pty; resizes are **queued and coalesced** with a 250 ms (10 ms retry) timer, and must be applied twice if old==new so apps redraw |
| exit | `server_destroy_pane` (`server-fn.c`), `server.c` SIGCHLD path | hook `pane-died`/`pane-exited`, `remain-on-exit` keeps the pane with the model intact |
| jobs | `job.c` | non-pty child processes with pipes (`run-shell`, `#()` in formats, `pipe-pane`, `if-shell`), each `struct job` has bufferevents on stdin/out/err, `job_run`/`job_free`/`job_kill_all` |
| pty helpers | `compat/fdforkpty.c`, `osdep-linux.c` | Linux `forkpty`/`openpty`, `tcgetattr/tcsetattr`, utmp, `proc_pid_path` |

### 2.6 Control mode — the machine interface (most important part)

Entry: `tmux -C attach` (or `tmux -C new -s x …`); `-CC` is the same wrapped in
DCS `\033P1000p … \033\\` for iTerm2 (`control_start` writes the prologue,
`client_main` the epilogue). `CLIENT_CONTROL` + `CLIENT_CONTROLCONTROL`.

**What the program sends**: plain command lines, newline-terminated, on stdin.
That is the entire input protocol (`control_read_callback`, `control.c`):
each line is `cmd_parse_and_append`-ed exactly like a config-file line, so a
control client has the whole command language, formats, `if`, variables and
`\`-continuations. An **empty line detaches** (`c->flags |= CLIENT_EXIT`).

**What the program receives**, one line at a time on stdout:

1. **Guard blocks**. Every command produces
   `%begin <time> <number> <flags>` … output … `%end <time> <number> <flags>`
   or `%error …`. `<number>` groups commands; nested/queued commands share it.
   `cmdq_guard`/`control_write_guard` maintain `guard_depth`, and
   **notifications are deferred while a guard is open** so a notification can
   never appear inside a block (`control_notify_write` → `cs->deferred`).
2. **`%output %<pane> <data>`** — raw pty bytes, with every byte `< ' '` or `\`
   octal-escaped as `\nnn` (`control_append_data`). `%extended-output %<pane>
   <age-ms> : <data>` when `pause-after` is set (age = how long it was buffered).
3. **Notifications** (full documented list in `tmux.1` §CONTROL MODE, and
   implemented in `control-notify.c` + scattered `control_notify_write` calls):

| Notification | Payload | Source |
|---|---|---|
| `%client-detached` | client name | `control_client_detached_cb` |
| `%client-session-changed` | client, `$id`, name | `control_client_session_changed_cb` |
| `%config-error` | error text | `cfg.c:255,281` |
| `%continue` / `%pause` | pane id | `control_continue_pane`/`control_pause_pane` |
| `%exit` | optional reason | `client.c:424` |
| `%layout-change` | `@window`, layout, visible layout, flags | `control_window_layout_changed_cb` |
| `%message` | text | `cmd-display-message.c:166` |
| `%pane-mode-changed` | pane id or name | `control_pane_mode_changed_cb` |
| `%paste-buffer-changed` / `-deleted` | name | `…_paste_buffer_*_cb` |
| `%session-changed`, `%session-renamed`, `%sessions-changed`, `%session-window-changed` | ids/names | `…_session_*_cb` |
| `%subscription-changed` | name `$s @w idx %p … : value` | `control_sub_change` (formats, see below) |
| `%unlinked-window-*` | as `%window-*` but for windows not in this client's session | `…_window_*_cb` |
| `%window-add`, `-close`, `-renamed`, `-pane-changed` | `@window` (+name / `%pane`) | `control_window_*_cb` |

4. **Subscriptions** — the closest thing to structured state. `refresh-client -B
   name:what:format` (`cmd-refresh-client.c` → `control_add_sub` →
   `monitor.c`) makes the server evaluate a format expression for a
   session/window/pane on a **1 s timer** (`monitor_timer`, `tv_sec = 1`) and
   emit `%subscription-changed` only when the value changes. `monitor.c` (696
   lines) is a per-client set of watched objects with change detection
   (`monitor_check_pane`, `monitor_check_window`, `monitor_sweep_*`).
5. **Sizing**: `refresh-client -C XxY` sets the control client's window size
   (`control_set_window_size`); a control client has no real tty, so without
   `-C` panes are sized from another attached client or the default
   `default-size`.
6. **Flow control** (the part other tools get wrong): `%output` blocks go into
   two queues — per-pane and one global "all" list — and a `%output` block holds
   *all* later non-`%output` lines behind it, so ordering is preserved even if
   the client reads slowly (`control.c:33-52` comment, `control_write_line`,
   `control_write_pending`). Watermarks: `CONTROL_BUFFER_LOW 512`,
   `CONTROL_BUFFER_HIGH 8192`, minimum 32 bytes per pane per round
   (`CONTROL_WRITE_MINIMUM`), and a client that falls more than
   `CONTROL_MAXIMUM_AGE 300000` ms behind is killed ("too far behind"), or
   paused if `pause-after` is set (`control_check_age`). Replies buffered above
   64 MB also kill the client (`CONTROL_MAXIMUM_REPLY_BUFFER`).
   `refresh-client -A %pane:on|off|pause|continue` turns pane streams on/off
   per pane (`control_set_pane_on/off`, `control_reset_pane`).
   `-f no-output`, `pause-after[=N]`, `wait-exit`, `new-layouts` are the control
   flags (`server_client_control_flags`).

How a program drives it in practice (from the code + `tmux.1`):
`send-keys` to type, `capture-pane -p` to read the screen, `wait-for` to
synchronise, `if-shell`/`set-hook` for conditions, `%output` if it wants to run
its own emulator. There is **no request id**, no way to ask "what is the cursor
position / which panes exist" except by running commands and parsing formats;
`list-panes -F ...` and `display-message -p '#{...}'` are the state-query API.

### 2.7 Commands, targets, formats, hooks, options, keys

| Piece | Path | Facts |
|---|---|---|
| grammar | `cmd-parse.y` | yacc; statements = assignments, `%if/%elif/%else/%endif` conditions on expanded formats, `{ }` command blocks, `\`-continuation; `TOKEN`/`FORMAT` are lexer-level, formats expand at parse time in some positions; `CMD_PARSE_PARSEONLY`, `CMD_PARSE_CONTROL`, `CMD_PARSE_DEFAULTS` flags |
| registry | `cmd-*.c` | 92 `cmd_entry` instances over 61 files (some files hold 2–6 entries sharing an exec function, e.g. `capture-pane`+`clear-history` share `cmd_capture_pane_exec`, `display-popup`+`display-menu` share `cmd-display-menu.c`). Each entry declares `args` (getopt-like string), min/max args, `.target = {'t', CMD_FIND_PANE, 0}`, flags (`CMD_AFTERHOOK`, `CMD_READONLY`, `CMD_DEFERGUARD`, `CMD_CLIENT_CFLAG`…) |
| queue | `cmd-queue.c` | one queue per client + a global queue; `cmdq_item` with `group` (commands from one key/prompt share a group), `number`, `guard` state, `state` (default target + formats + key event); `cmdq_next` runs items until none remain, in `server_loop`; callbacks are queue items too, so async work (a job finishing) resumes *inside* the queue, and `CMD_RETURN_WAIT` suspends a command until `cmdq_continue` |
| targets | `cmd-find.c` | `struct cmd_find_state` {s, wl, w, wp}; `-t` accepts `session:window.pane` plus `~`/`+`/`-` relatives, `{start}`/`{end}`/`{last}`/`{marked}`, `$id`, `@id`, `%id`, formats; `cmd_find_from_client`, `cmd_find_valid_state` |
| formats | `format.c` | `#{name}`, `#{modifier:args,…:name}`, 223 built-in variables, 40+ modifiers (comparisons `==`,`<`, arithmetic `+` with float flag, `&&`/`||`/`!`, `?expr:then:else`, `t:` time, `T:`, `m:`/`s/`: regex, `b:`/`d:`/`q:` path and quoting, `p:` pad, `C:`/`c:` colour, `l:`/`w:` length/width, `S:`/`W:`/`P:` session/window/pane loops, `E:` expand/loop, `n:`/`N:`/`r:` repeat, `==`, `|`, `#[attr]` drawing, `#()` shell jobs via `format_job_get`) with `FORMAT_LOOP_LIMIT 100`, `FORMAT_TIME_LIMIT 100` ms, `FORMAT_MAX_REPEAT 10000` |
| hooks | `hooks.c` + `options-table.c` | hooks are *options* of type `COMMAND`, `IS_ARRAY|IS_HOOK`, at session/window/pane scope. **90 hook names**: 38 generated `after-<command>` plus ~52 events (`pane-created`, `pane-died`, `pane-exited`, `pane-command-started/finished`, `pane-shell-prompt`, `pane-title-changed`, `pane-focus-in/out`, `pane-mode-entered/exited`, `session-created/closed/renamed`, `window-*`, `client-*`, `alert-*`, `command-error`, `marked-pane-changed`, …). `hooks_run` inserts commands into the queue; `hooks_add_event` wires hook names to the event bus |
| options | `options.c`, `options-table.c` | 211 entries; scopes SERVER/SESSION/WINDOW/PANE (58/100/45/52 annotations); types string/number/choice/style/command/array; arrays with `-a`, `-u`, `-U`, `-o` (no-overwrite); aliases via `options_other_names` |
| key bindings | `key-bindings.c` | key *tables* (`prefix`, `root`, `copy-mode`, `copy-mode-vi`, …) each an RB tree of `key_binding`, plus a frozen `default_key_bindings` copy so `-N`/reset works; `key_bindings_init` boots from an embedded list of `bind …` command strings; tables keep `activity_time` |
| key decoding | `tty-keys.c` (2078) | client-side: escape sequences → `key_code` with modifier flags, `escape-time` (10 ms default) to disambiguate a lone ESC, mouse decoding (x10/urxvt/sgr), dead-key/combining handling |
| copy mode | `window-copy.c` (7998) | a *window mode*: its own screen, its own scrolling over history, selection (char/word/line/block), search (regex `regexec`), rectangle ops, `copy-pipe`, vi/emacs key tables (`mode-tree.c`/`window-copy.c` set tables) |
| buffers | `paste.c` (358) | named paste buffers, `set-buffer`/`load-buffer`/`save-buffer`/`paste-buffer`, `Capture`-style append |
| popups/menus | `cmd-display-menu.c`, `prompt.c`, `menu.c` | `display-popup` is now a *"compatibility command"* (its own description) that spawns a **floating pane** via `spawn_pane` with `SPAWN_FLOATING|SPAWN_MODAL`, sized/positioned by `-w/-h/-x/-y`, killed with `-C`, `-E` close-on-exit, and it refuses to run for a control-mode client (`cmd_display_popup_exec`); menus are drawn by the redraw scene as `REDRAW_SPAN_MENU` and driven by mouse/keys |
| capture-pane | `cmd-capture-pane.c` | from `tmux.1:2925`: `-a` alternate screen, `-e` SGR escapes, `-C` octal-escape non-printables, `-T` ignore trailing blanks, `-N` keep trailing spaces, `-J` keep spaces *and* join wrapped lines, `-P` only the beginning of an as-yet incomplete escape sequence (`input_pending`), `-L` line numbers, `-I` line timestamps, `-F` per-line flags (`-`/`D`/`O`/`P`/`X`/`H`), `-H` hyperlinks only, `-R` **dump internal grid data for diagnostics**, `-M` use the current window-mode's screen, `-E`/`-S` range with `-` = history start/visible end |
| send-keys | `cmd-send-keys.c` | accepts key names (`C-a`, `M-x`, `Up`, `F5`), literal strings with `-l`, single hex byte with `-H`, `-N repeat-count`, `-M` (replay a mouse event, `cmd_mouse_pane`), `-X` (copy-mode command), `-R` reset palette + `input_reset`, `-K`, `-F`, `-c target-client`; keys are decoded to `key_event` and re-encoded to bytes on write, so nothing is ever sent as raw bytes unless `-l`/paste |
| pipe-pane | `cmd-pipe-pane.c` | duplicates the pane's *raw pty output* into a child's stdin (`-o` only if no other pipe, `-t` toggle); implemented in `window_pane_read_callback` from the same buffer as `%output` |
| wait-for | `cmd-wait-for.c` | named channels with waiters **and lockers**: `wait-for [-L|-U] name` (lock/unlock), `-S` signal, `-E name` wait on an **event** with `-F` filter and `-v`, `-l` list, `-w waiter`. `-E` is new in 3.8 and is the only event-driven sync primitive in tmux |
| events | `events.c`, `events-payload.c` | named events (`pane-created`, `window-resized`, `client-resized`, `session-renamed`, …) with typed payloads (`event_payload_set_window/pane/session/int/uint/time/string`), sinks with generation-based removal, `events_fire_*` helpers |

### 2.8 Sizes (top 30, `wc -l` over `references/tmux/*.c *.h cmd-parse.y`)

See the table in §2. Total **120,017** lines; `tmux.1` adds 9,712 lines of docs.

For comparison: `control.c`+`control-notify.c`+`proc.c`+`client.c`+`server.c`+
`server-client.c` = **7,032** lines — ~6% of the code is the whole
client/server/control layer; the bulk is the emulator (~10,800 = `input.c` +
`screen-write.c` + `grid.c` + `screen.c`), the renderer (~7,500 = `screen-redraw.c`
+ `tty.c` + `tty-draw.c` + `colour.c`), formats (7,416) and copy mode (7,998).

## 3. What we must keep

Three tiers. Tier 1 is the smallest set for **agent CLIs with full-screen UIs**
to run correctly in panes; Tier 2 is the smallest set for **a program (or our
desktop app) to drive the multiplexer reliably**; Tier 3 is tmux's ergonomics
that users of tmc expect.

### Tier 1 — run a full-screen TUI correctly in a pane

1. `openpty` + `fork` + `execvp`, real `winsize` (rows/cols *and* pixels),
   `TIOCSWINSZ` on every size change, `SIGWINCH` to the child, and the
   **resize-twice rule** when old size == new size (`server_client_check_pane_resize`).
2. A VT parser with the DEC state set: ground / ESC / ESC-intermediate / CSI
   (parameter + intermediate + ignore) / DCS (6 states) / OSC / APC, plus UTF-8
   decoding with wide, zero-width and combining characters.
3. Alternate screen (1049/1047/1048) with cursor + cell save/restore: every
   vim/less/fzf-class program needs it.
4. Scroll region (DECSTBM) + origin mode + `IL`/`DL`/`ICH`/`DCH`/`ECH`/`EL`/`ED`/
   `SU`/`SD`; autowrap and the "wrap pending" cursor state; reverse index.
5. SGR in full: bright/dim/italic/blink/reverse/hidden/strike, underline
   styles 1–5, underline colour, 16/256/truecolour fg+bg, default-colour resets,
   plus OSC 8 hyperlinks and OSC 4/10/11 palette queries.
6. The private modes that TUIs actually toggle: mouse (1000/1002/1003/1006, and
   the UTF-8/urxvt variants if we must), bracketed paste (2004), focus in/out
   (1004), synchronized output (2026), cursor style/blink (DECSCUSR, 12/25).
7. Key *encoding*: `key_code` → pty bytes for every key a TUI can expect
   (modified arrows, F1–F12, home/end/ins/del, keypad, `M-`/`C-`), plus
   bracketed-paste wrapping, and the client-side key decoder with an
   `escape-time`-style disambiguation timer.
8. A pane model that survives a client disappearing (grid + history + cursor)
   and a redraw that can reproduce the screen from the model alone.
9. History with a limit, and rewrap on resize (or at minimum *not corrupt*
   the screen on resize).
10. Two-way flow control: pause reading the pty when no consumer can keep up,
    and don't grow memory without limit.

Not needed for Tier 1: images, sixel/kitty, OSC 133, progress bars, copy mode,
status line, mouse *interaction* in the multiplexer's own UI, floating panes.

### Tier 2 — let a program or our desktop app drive it

1. **Commands as the API, with a real result**: a request → one reply block with
   a machine-readable status, and (unlike tmux) a **request id**.
2. **Structured state**, not formats: query session/window/pane/layout objects as
   data (ids, geometry, sizes, flags, child pid, title, cwd, exit status), and a
   layout representation that is a real tree (tmux 3.8's JSON v2 is the shape we
   want; v1 is dead weight).
3. **Raw pane byte stream with explicit flow control**: per-pane subscribe,
   `pause`/`continue` with bounded buffers, and an explicit backpressure signal
   instead of "kill the client at 300 s / 64 MB".
4. **An event stream** with typed payloads (tmux's `events.c` +
   `wait-for -E` is the right idea, wrong delivery mechanism), so a controller
   does not poll.
5. **Key/paste injection that is deterministic**: an acknowledgement that the
   bytes were written to the pty, and a way to know when the program consumed
   them (OSC 133 or our own protocol).
6. **Split stream sizes**: resize, capture, send-keys, create/destroy must be
   cheap and idempotent, and must not be entangled with the multiplexer's own
   UI state (status line, key tables, modes).
7. **Terminal model access**: at minimum "give me the grid as cells" (not as a
   re-escaped string), including attributes, hyperlinks and OSC 133 columns.
   tmux gets halfway there with `capture-pane -R` (`cmd_capture_pane_grid`:
   `G WxH (hsize/hlimit)` header, then per line `L <y> (<n>) flags=<name>[hex]
   <cellused>/<cellsize> osc133=p,c,o,oe,status`, then per cell) — a diagnostic
   dump that shows exactly the fields a structured API should return.

### Tier 3 — what tmc users get today and must not lose

Sessions/windows/panes with detach/attach; multiple clients; layout tree with
splits, zoom, rotation, swap, break/join; floating + modal panes; copy mode with
selection and search; paste buffers; key tables and full key binding
customisation; 211-option-level configurability with scopes and arrays; formats
with arithmetic/comparison/regex/shell jobs; hooks for every lifecycle event; the
command language with `if`/variables/blocks; `run-shell`/jobs; status line with
format drawing; menus, prompts, choose-tree; mouse; alerts
(bell/activity/silence); `synchronize-panes`; server ACLs for other users.

## 4. What we can drop

| Drop | Why |
|---|---|
| `imsg`/`compat/imsg.c` and the fd-passing client model | OpenBSD-flavoured and unversioned; we need a documented, testable protocol (the shape of Codex's app-server), not "argv over imsg". Also fd passing means the server writes raw ANSI to the client's tty — the exact thing our desktop app must not need. |
| terminfo (`tty-term.c`, 1112 lines, `tty-features.c`, `tty-acs.c`, ncurses dep) | We own both ends for our own client/app; only the *pane's* environment needs a `TERM`. Keep a small built-in capability table + `TERM=xterm-256color` for panes; drop the ncurses/terminfo database reader. |
| `-CC` iTerm2 DCS wrapper, `send-keys -c <client>` hacks, `MSG_OLD*`/`IDENTIFY_OLDCWD` leftovers | Historical compatibility only. |
| Layout string **v1** parsing (and `layout-custom.c`'s dual-format code) | Author says it will be removed; we should never ship it. |
| `utf8proc` (optional), jemalloc hooks, `pledge`, 13 `osdep-*.c` files, 47 `compat/` shims | C platform glue that Rust removes. Linux-only v1 makes these irrelevant. |
| `format.c`'s 40+ modifiers as a *language* | Keep a small expression subset for user config (`if`, comparison, arithmetic, `t:`); move controller logic to typed API calls. 7,416 lines of string manipulation is our biggest single liability, and every feature added there (loop limit, time limit, recursion limit) is a symptom. |
| The `screen_write_citem` batching (5 ms) as a *policy* | It exists to amortise C function-call overhead; keep batching but drive it by "coalesce until the next event-loop turn", not a fixed 5 ms timer. |
| Copy mode's 260 functions / 8,000 lines | Keep selection+search+yank with vi/emacs tables, but as a small mode over a text abstraction; drop the block/rectangle and paragraph corner cases until asked for. |
| 379 `regress/` shell tests as-is | Not portable to our binary. Keep `bench/` — that one is gold (§5). |
| Images (kitty/sixel, 4,700 lines) in v1 | A desktop app that can render images itself makes server-side image protocol emulation much less necessary. Defer, but keep the *grid hook* (`image_line`) in mind so it can be added. |
| `window-customize.c` (2,922 lines), `mode-tree.c` UI, `window-clock.c`, `display-panes` | These are the multiplexer's own cute UIs; our UI layer (desktop app + TUI client) can do better, and none of them are needed for agent correctness. |

## 5. Ideas worth taking

1. **Commands are the API, and the grammar is good.** `cmd-parse.y` gives
   `if`, `{ }` blocks, variables, and formats *everywhere*, so config files,
   hooks, key bindings, control clients and `run-shell` are one language. A Rust
   port should keep the language and use it as the scripting layer above the
   typed API. (`cmd-parse.y`, `cmdq_fire_command`.)
2. **Guard blocks + deferred notifications.** tmux guarantees that a command's
   output is delimited and that no asynchronous event sneaks into the middle
   (`control_write_guard`, `control_notify_write`, `cs->guard_depth`,
   `cs->deferred`). That invariant is what makes `%output`/`%end` framing
   debuggable. Our protocol should have the same rule, expressed structurally
   (an ordered stream of typed messages with explicit reply boundaries).
3. **Two-queue output ordering.** Per-pane queue + one global queue, where a
   pending `%output` block blocks later notifications, gives per-pane
   backpressure *and* global ordering with no locks (`control.c:33-52`).
4. **Scenes, spans, damage.** Build the visible model per client once, split it
   into typed spans, keep it cached, and redraw only damaged rectangles
   (`screen-redraw.c`, `REDRAW_DAMAGE_MAX`). This is exactly the architecture a
   streamed desktop display wants: the server already computes "what changed in
   this rectangle", which is the frame our display protocol should carry.
5. **Output accounting without copies.** `pane->base_offset` + per-consumer
   `offset.used` lets the server keep one buffer and hand out slivers to N
   consumers (emulator, %output clients, pipe-pane), draining only up to the
   slowest consumer (`server_client_check_pane_buffer`, `window_pane_get_new_data`).
   This is the cheap way to give our agents raw pane access.
6. **Layout as a tree with stable identity** — cells hold panes, panes keep their
   cell across floating/hiding, z-index is separate from the tree, and the JSON
   v2 format encodes `active`/`last`/`z`. Worth copying almost verbatim.
7. **OSC 133 + `pane-command-started`/`pane-command-finished` hooks with
   `command_line`, `command_status`, `command_duration`** (`input.c:3665-3815`).
   For an agent harness this is the single most valuable emulator feature: it is
   a *structured* signal of "the shell command finished, exit code N", available
   with zero screen scraping. We should extend it (a private OSC of ours) and
   make it first-class in tmc.
8. **`wait-for` with locks and event waits** (`cmd-wait-for.c`): channels usable
   as a mutex (`-L`/`-U`), as a condition variable (`-S`/`-w`), and as an event
   selector (`-E` with a format filter). Even after we build a real RPC, this
   shape ("named synchronisation primitives in the same namespace as everything
   else") is very useful for workflows.
9. **Subscriptions as change-detecting formats** (`monitor.c`): the server
   evaluates an expression per watched object and only emits on change. Cheap,
   flexible, and removes polling. Ours should be typed, but the mechanism
   ("server-side compute, edge-triggered push") is right.
10. **Resize coalescing rules** (`server_client_check_pane_resize`): apply the
    latest if the end size differs, apply the first + last if the end equals the
    start, use a 250 ms window plus a 10 ms retry. Full-screen apps *will* be
    broken by naive resizes; this is hard-won behaviour.
11. **`bench/`** — 29 scripts with pre-recorded pty traces of neovim, vim, emacs,
    btop, fzf, less, top at 3 sizes, driven through real panes, measured with
    `perf` (`bench/common.inc`, `bench/pane.inc` use `wait-for` + a DSR reply as
    a barrier so the parse is provably complete). Port this harness to Rust
    early; it turns "fast" from an adjective into a number.
12. **`escape-time` per client and the client-side key decoder**: key decoding
    belongs on the side nearest the keyboard, with the disambiguation timer as a
    *client* setting, not a server policy.

## 6. Weak spots (for a program, not a person, driving tmux)

| Problem | Evidence | Consequence |
|---|---|---|
| **`%output` is raw pty bytes**, octal-escaped, no framing of decodable structure | `control_append_data`, `tmux.1` `%output` | A program must ship a full terminal emulator to know anything. Two emulators (tmux's and yours) will disagree on the corner cases; you get no attributes, no cursor, no hyperlinks, no OSC 133. |
| **No structured state.** Everything is a format string | `format.c` 223 entries; `list-panes -F`, `display-message -p` | Parsing `#{...}` output is fragile (values are unescaped, may contain newlines/`:`/spaces; some formats include `|`-separated joins). There is no schema, no types, no nesting. |
| **`capture-pane` is a re-render, not the model** | `cmd_capture_pane_*`, `grid_string_cells` | Lossy by construction: trailing blanks trimmed, wide chars and padding normalised, SGR only with `-e`, no cursor, no cell geometry. `-P`/`-M`/`-R`/`-F` were added in 3.8 precisely because the old flags cannot express what a program needs — and `-R` (dump internal grid for diagnostics, `cmd_capture_pane_grid`) is explicitly *not* a stable interface. |
| **`send-keys` has no timing contract** | `cmd-send-keys.c` → `input_key_pane` → `bufferevent_write` | It returns when bytes are queued, not written, not consumed. A TUI that is still starting will drop or reorder the keys. Every automation ends up with `sleep 0.2; send-keys …; sleep`. |
| **The only synchronisation primitives are `wait-for` channels and `if-shell`** | `cmd-wait-for.c` | No futures, no request ids, no "wait until pane %3 is at a prompt with status 0" (unless the shell emits OSC 133 *and* you hook it). Polling loops of `capture-pane` are the community answer. |
| **No request ids; `%begin/%end` pairs carry only time + a counter per connection** | `control_write_guard`, `cmdq_item.number` | Out-of-order or interleaved replies must be matched by order, which is fine only while the queue is strictly FIFO — and it is *almost* FIFO (`CMD_RETURN_WAIT`, deferred guards, grouped commands). |
| **Notifications are a flat, under-specified text format** | `control-notify.c`, `tmux.1` list | Field order differs per notification; several carry a name that may contain spaces; there is no way to subscribe to a subset, and a client cannot tell whether it missed something while paused. |
| **Slow-consumer policy is "kill"** | `CONTROL_MAXIMUM_AGE 300000`, `CONTROL_MAXIMUM_REPLY_BUFFER 64 MB`, `tty_block_maybe` drains and counts `discarded`, killing at 300 s | A program hiccup loses the stream and the client; there is no "I'm slow, throttle the pane" signal except `pause-after`, which changes the notification type to `%extended-output`. |
| **Fixed 5 ms batching in the emulator** | `screen_write_start_batch` (`tv_usec = 5000`) | Latency floor for anything watching pane output, and it interacts badly with `%output` timing (output arrives as one big block later). |
| **Resize is window-scoped and client-negotiated** | `resize.c` `clients_calculate_size`, `WINDOW_SIZE_*` | A controller driving a headless control client must remember `refresh-client -C XxY`, and a second attached client silently changes every pane size. |
| **One global namespace of options/formats/hooks/keys per socket, all mutable by any client** | `options.c` scopes, `server-acl.c` is only uid/gid ACL | Two controllers on one server fight over options; there is no per-client/per-connection view. |
| **Sessions are the API boundary but windows/panes are global objects** | `winlink` vs `RB_HEAD windows` | "Which session owns this window" is many-valued; `%unlinked-window-*` exists to paper over it. A controller's mental model must include linking. |
| **No backpressure into the *program*** | `control_write_pending` splits only by `CONTROL_BUFFER_HIGH`, min 32 bytes/pane | You cannot say "send me at most 4 KB per pane per 100 ms"; you get a firehose with a kill switch. |
| **Formats can fork** | `format_job_get`, `#(...)`, `run-shell` | A "state query" can spawn processes and take up to `FORMAT_TIME_LIMIT` 100 ms; `list-panes -F` is not a cheap read. |
| **`tmux` talks terminfo to the client, and the client is a dumb pipe** | `tty.c` throughout, fd passing | Our desktop app would have to *be a terminal* and parse ANSI from the socket, exactly like control mode's `%output`, and the server would still discard output for slow clients. The one thing the architecture does not give us is a way to receive the screen's *model*. |
| **Full-screen correctness is only as good as the parser's coverage** | `input.c` "unknown '%c'" is a silent no-op | Unknown CSI/OSC are dropped with a debug log. New TUI features (new private modes, new OSC) silently degrade. That is also an opportunity: we control both ends. |

## 7. Open questions

1. Does our protocol carry **cell data** (a grid snapshot + deltas) or **ANSI**
   for the desktop app? tmux 3.8's scene/span/damage machinery (`screen-redraw.c`)
   computes rectangle damage but expresses it as spans, not as a wire format. If
   we own both ends, sending typed damage rectangles with cell runs (attr, fg,
   bg, us, text, link) is available almost for free and removes the second
   emulator. Cost: describing images and popups outside the grid.
2. **Where does the emulator live** once panes can run on other machines over our
   own ssh/network? Per-pane on the far side (less bandwidth, but the far side
   must know our client's capabilities) or centrally (one model, one place)?
   tmux's answer — model always on the server, ANSI to clients — is what makes
   `TMUX_TMPDIR`-style remote panes impossible without ssh tricks.
3. **Pane input acknowledgement.** How do we know the bytes reached the process,
   and how do we know the program *reacted*? Proposal to evaluate: a private OSC
   (extend 133) for "prompt ready / command started / command done + status",
   plus a pty write ack from the kernel side (write() returned), giving two
   distinct guarantees. Does anything need a third (application-level read)?
4. **Backpressure semantics we should offer** beyond tmux: per-subscription byte
   and time budgets, "pause the pane" instead of "extended-output and hope",
   and an explicit `dropped` counter in the stream rather than a kill.
5. Should **hooks/events be the same mechanism**? tmux has both: hooks are
   command-options, events are typed C payloads delivered to sinks; `wait-for -E`
   bridges them. One mechanism with typed payloads that both a command and a
   client can subscribe to would remove the duplication — but then hook *options*
   (which are user config) need a typed view too.
6. **How much of `format.c` do we port?** It is 6% of tmux's code and its
   limits (`FORMAT_LOOP_LIMIT`, `FORMAT_TIME_LIMIT`, `FORMAT_MAX_REPEAT`) exist
   because it became a programming language by accretion. If our config language
   has variables and `if` (`cmd-parse.y` style) plus a small expression
   evaluator, do users actually lose anything they use? Needs a survey of real
   tmc configs and of what tmc itself evaluates today.
7. **Copy mode over which abstraction?** If the desktop app owns selection and
   clipboard, the server's copy mode only has to serve the TUI client. Does the
   history belong to the pane (shared, like tmux) or to the client's view?
   tmux's choice (pane) is why `capture-pane` and copy mode see the same thing —
   probably keep it.
8. Floating panes: tmux 3.8's model (tree cell + `z_index` + one modal pane) is
   more than our agents need. Do we want *arbitrary* floating windows (a
   desktop-ish layout) in v1, or just modal popups/overlays for our own UI?

## Seen in passing

* `server-acl.c` (232 lines) already gives a multi-user server with uid/gid ACLs
  and `server-access`, which is relevant to the identity part of our own network
  — worth a look when we design auth.
* `json.c` (1001 lines) + `fuzz/json-fuzzer.c` exist for the JSON layout format:
  a small, already-tested JSON parser we can mirror in Rust.
* `file.c` (937 lines) + the `MSG_READ_*`/`MSG_WRITE_*` protocol is a
  bidirectional fd streaming layer already spoken between client and server — the
  closest thing to what our ssh layer needs.
