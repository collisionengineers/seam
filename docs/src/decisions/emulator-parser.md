# The emulator's parser: our own state machine, not `vte`

Date: 2026-12-07. Package 12/M2 (issue #26), the emulator spike of
[04 · Roadmap](https://github.com/collisionengineers/seam/blob/main/plans/04-roadmap.md) ("keep the `vte` parser or write ours"). Decided by the
author of 12/M2 from the facts below; the reviews of #82 confirm it or send it back.

## Context

[Area 12](https://github.com/collisionengineers/seam/blob/main/plans/areas/12-multiplexer.md) wants `seam-vt::parser` to follow tmux 3.8's
`input.c`: 7-bit codes, UTF-8, an OSC ended by `BEL` as well as `ST`, an APC handled like an OSC,
seventeen states. It must keep its own state so that it can be saved mid-stream, it must hand a
whole grapheme cluster over as one action, and no input may make it allocate without bound or
loop. The plan named `vte` 0.15 as the state machine "until the spike keeps or drops it".

## Options

**`vte` 0.15.0** (the current version on crates.io; `arrayvec` and `memchr` come with it,
`Apache-2.0 OR MIT`, Rust 1.62 minimum, kept behind Alacritty). Read in full for this note:

- APC, SOS and PM strings are swallowed with no callback (`State::SosPmApcString` calls nothing),
  so the `APC SEAM ; k=v` marks the plan's shell integration is built on could not be collected.
- With its `std` feature the OSC buffer is a `Vec<u8>` that grows for as long as the string
  lasts: unbounded. Without `std` it is a fixed `ArrayVec` that truncates silently at 1024 bytes,
  and the parser becomes generic over that size.
- Its state is private and nothing of it can be saved: a parser cut mid-sequence cannot be
  restored, in memory or from a snapshot.
- A C1 byte (`0x80`–`0x9F`) in the ground state is *executed* as a control (`advance_ground`),
  where tmux prints U+FFFD. A scalar value cut by `ESC` prints U+FFFD, as ours does.
- Two intermediates at most, 32 flat `u16` parameters with subparameters, an OSC with at most 16
  `;` fields; a DCS arrives as `hook`, `put` and `unhook` callbacks and the consumer collects it.
- `osc_dispatch` is `unsafe` inside.

**Our own**, following tmux's states and transitions as the plan asks. About 600 lines
(`machine.rs`, `params.rs`, `utf8.rs`, `cluster.rs`) and the tests of #82.

## Choice

Our own. `vte` fails three requirements the plan makes (APC collection, bounded allocation with
the default features, save and restore mid-stream) and differs from tmux on C1 bytes, which the
golden grids of 12/M3 would show. Nothing of it is kept.

## Consequences

- The semantics are tmux 3.8's, with these deliberate differences, each tested in
  `crates/seam-vt/tests/parser.rs`: a scalar value cut by a control or an escape gets one U+FFFD
  (tmux keeps it pending across the sequence); UTF-8 is strict (no overlong forms, no surrogates)
  with one replacement per maximal invalid subpart; an OSC, APC or rename string cut by `CAN` or
  `SUB` is reported as `End::Cancel` (tmux dispatches it as if ended); a DCS hands its final byte
  over apart from the string; a sequence over a cap is reported as `Dropped` with the cap, where
  tmux drops it silently; a parameter above 65535 is taken as 65535 (tmux accepts up to
  `INT_MAX` and drops the sequence beyond).
- The caps are tmux's: 24 parameters, 63 bytes of parameter text, 3 intermediates, 1 MiB of
  OSC, DCS, APC or rename string. The only allocation is the string buffer, which grows by
  doubling up to 1 MiB per live or saved buffer. The parser releases buffers larger than 1 KiB
  on returning to ground.
- One `Print` action per extended grapheme cluster (UAX #29), up to 64 bytes; the grid keeps 31,
  so the screen (12/M3) sees a cluster the grid refuses and can put a placeholder. A cluster cut
  by the end of a read arrives as two actions. This is the one new dependency:
  `unicode-segmentation` 1.13.3.
- The five-second timer after which tmux returns to the ground state is not in the parser, which
  has no clock: the caller calls `Parser::reset`.
- The keep-or-drop note for rows of runs against damage rectangles (the other half of the
  spike) is written by 12/M6.

## Measurements

On the build machine of 2026-12-07 (x86-64, Linux, Rust 1.100.1, shared with other builds),
release profile:

- `unicode-segmentation` 1.13.3 compiles in 0.25 s (dev 0.2 s) and adds 30,288 bytes to a
  stripped binary that calls `graphemes()` once (369,704 against 339,416 without it); it has no
  dependencies of its own. The crate is 112 KB on crates.io.
- The parser with a sink that only counts: 47 MB/s on 1 MB of UTF-8 markdown, 48 MB/s on the same
  text as ASCII, 77 MB/s on 4 MB of mixed TUI output (one `Print` per character, one action per
  sequence). Every character is one action, as in tmux; 12/M15 measures the emulator on the real
  recordings against tmux's and decides whether a faster path through plain text is needed.
- The synthetic corpus of `tests/corpus.rs` (17 recordings, 4.1 MB) parses in 3.7 s in a debug
  test build, byte by byte over a window of each with a save and restore per byte.
