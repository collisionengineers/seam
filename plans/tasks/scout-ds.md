# Task for scout-ds: map tmux

Map **tmux** (`references/tmux`, C) and write `plans/research/tmux.md` in the brief's research-note format.

Cover at least:
- Server and client: how the server starts, the socket, the client/server message protocol (`tmux-protocol.h`, `proc.c`, `client.c`, `server-client.c`), detach and attach, several clients on one session.
- The data model: session, winlink, window, pane, layout cells (`layout.c`, `layout-custom.c`, `layout-set.c`), floating panes if this version has them.
- The terminal emulator: input parser (`input.c`), grid and history (`grid.c`, `grid-view.c`), screen (`screen.c`, `screen-write.c`), redraw to clients (`tty.c`, `screen-redraw.c`), how much each costs.
- PTY and jobs: how a pane's process is spawned (`spawn.c`, `job.c`), resize, exit.
- **Control mode** (`control.c`, `control-notify.c`): the exact notifications and how a program drives tmux with it. This matters most: our desktop app and our agents will talk to our server in a similar way.
- Commands: how they are parsed and queued (`cmd-parse.y`, `cmd-queue.c`), targets (`cmd-find.c`), formats (`format.c`), hooks, options, key bindings, copy mode, `capture-pane`, `send-keys`, `pipe-pane`, `wait-for`, popups and menus.
- Sizes: lines per file for the 30 biggest files, and the total.

In "What we must keep", list the smallest set of features a Rust multiplexer needs so that agent CLIs with full-screen UIs run correctly in panes. In "Weak spots", say what is awkward for a program (not a person) that drives tmux: screen scraping, send-keys timing, no structured state, and anything else you find in the code.

Write the file, then end your turn with the short report the brief asks for.
