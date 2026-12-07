# seam-vt

The in-memory terminal emulator ([area 12](../../plans/areas/12-multiplexer.md)). This
package provides the grid, visible rows and bounded history, and the escape sequence parser.
It may use shared protocol and base types as they arrive. It must never depend on node or
platform crates, perform I/O or read a clock.

Its dependencies are `unicode-width` (the grid), `unicode-segmentation` (grapheme clusters for the
parser) and `lz4_flex` (cold history). Nothing else.

Grid property and regression tests live in `tests/grid.rs`. Footprint measurements
live in `src/grid/memory.rs` and run in the default suite. The parser's tests are
`tests/parser.rs` (each sequence written out, and properties over any bytes), `tests/corpus.rs`
(the seventeen named recordings), `tests/fuzz.rs` (seeded random cases; `cargo xtask fuzz` runs
it for ten minutes) and unit tests beside the code.

## The parser (`seam-vt::parser`)

Bytes in, `Action`s out. `Parser::advance` hands each action to a `Sink`; the text of an action
borrows the parser until the call returns. The parser never touches the grid: applying actions to
a screen is package 12/M3. Why it is our own state machine and not `vte` is recorded in
[docs/decisions/emulator-parser.md](../../docs/decisions/emulator-parser.md).

The semantics are tmux 3.8's: seventeen states, 7-bit codes, UTF-8, an OSC ended by `BEL` or
`ST`, an APC handled like an OSC, `ESC k` collected as a rename, SOS and PM swallowed. The
contract with the screen:

- `Print` carries one whole grapheme cluster (UAX #29), or U+FFFD for bytes that were not UTF-8.
  A cluster cut by the end of a read arrives as two actions, the second starting with the scalar
  that would have extended the first (a zero-width mark, or the pictographic after a ZWJ): the
  screen combines that with the cell before the cursor, as tmux does. A cluster up to 64 bytes
  arrives whole although the grid keeps 31, so the screen can put a placeholder where the grid
  refused it; beyond 64 bytes the cluster is cut and what follows begins a new one.
- `Execute` is a C0 control, from anywhere but inside the data of a DCS. `DEL` is ignored in text
  and inside a sequence; inside a string it is data.
- `Csi` and `Dcs` carry `Params`: each parameter with its subparameters (`38:2:1:2:3` is one
  parameter), a parameter left out is `0`, a value above 65535 is `65535`. `Dcs` carries the
  final byte of its introducer apart from the string. Inside a DCS every byte is data, `ESC`
  included unless it begins `ST`.
- `Osc`, `Apc` and `Rename` carry the raw bytes between the introducer and the terminator, and
  `End`: `St`, `Bel` (an OSC only) or `Cancel` (`CAN` or `SUB` cut it short). Control characters
  inside an OSC are dropped from it; in an APC or rename they are dropped too.
- `Dropped` reports a sequence that was longer than a cap, with the first cap it hit. tmux drops
  such a sequence silently; the screen can count them.

| Cap | Value | tmux 3.8 |
|---|---:|---|
| `MAX_PARAMS` | 24 | `param_list` |
| `MAX_PARAM_BYTES` | 63 | `param_buf`, 64 bytes with its NUL |
| `MAX_INTERMEDIATES` | 3 | `interm_buf`, 4 bytes with its NUL |
| `MAX_STRING_BYTES` | 1 MiB | `INPUT_BUF_DEFAULT_SIZE` |
| `MAX_CLUSTER_BYTES` | 64 | the grid keeps 31 (`UTF8_SIZE`) |

The string buffer is the parser's only allocation; it grows by doubling to at most 1 MiB and is
released on the return to ground. Everything else is fixed storage.

`Parser::save` and `Parser::restore` carry the state between two calls, a sequence cut by the end
of a read and a scalar value cut likewise included, so that a pane's emulator state can be saved
mid-stream; the actions are the same whatever the pieces the bytes come in. tmux's five-second
return to ground is the caller's: the parser has no clock, `Parser::reset` drops what is held.

## History footprint

M1 uses 64-row LZ4 pages for cold cell words, extension fields and cluster text.
Byte planes group matching fields so LZ4 can compress them even when adjacent
glyphs differ. Cold rows retain a compact typed record with their lengths and
wrap flag, plus timestamps or marks when present. The visible rows, the most
recent screenful of history and any rows waiting to fill a page stay unpacked.

A cold `Grid::line` lookup costs one page decode. Use `Grid::lines` for cell
ranges and `Grid::text` for text ranges. Both decode each selected page once.
A partial trim drops the evicted rows' metadata and advances the decode
offsets. The shared block can retain up to 63 evicted rows' bytes until the
rest of the page is trimmed.

The table covers 10,000 history rows, 80 columns and 24 visible rows in a dev
test build on x86-64 GNU/Linux, Rust 1.100.1. Paged totals include the grid
value, allocated deque and vector slots, boxed cluster text and compressed
blocks. The uncompressed floor counts the same rows with a full `Line` and
exactly enough uncompressed storage for the occupied cells and extensions.
The figures exclude allocator bookkeeping, fragmentation and temporary
compression and read buffers. A page's staging buffer at 80 columns is at
most 286,720 bytes, including extensions and 31-byte cluster text.

| Workload | Uncompressed floor | Paged | Difference from 4,000,000 bytes |
|---|---:|---:|---:|
| Styled shell fixture | 10,416,608 B | 559,712 B | 3,440,288 B under |
| Dense ASCII | 7,216,752 B | 1,145,825 B | 2,854,175 B under |
| Dense ASCII with varying indexed foreground | 7,216,752 B | 2,738,812 B | 1,261,188 B under |
| Dense ASCII with constant RGB background | 39,290,352 B | 1,403,534 B | 2,596,466 B under |
| Dense ASCII with varying RGB foreground | 39,290,352 B | 3,792,801 B | 207,199 B under |
| 40 occupied columns with constant RGB foreground | 20,046,192 B | 916,395 B | 3,083,605 B under |
| Dense ASCII with independently varying RGB in both channels | 39,290,352 B | 6,187,789 B | 2,187,789 B over |

The uncompressed shell and dense workloads exceed 4 MB, so M1 compresses cold
history including its extensions. The styled shell fixture also fits the 3 MB
ordinary-shell target in [02](../../plans/02-repo-and-toolchain.md#performance-budgets).
It cycles hand-made prompt, build diagnostic, directory listing and status
rows from `tests/fixtures/shell-history.txt`, with indexed and RGB styles and
a wide filename. The dense workloads use seeded ranges of text and colour to
test how the memory cost changes with colour variation. Independently varying
RGB in both channels needs about 4.8 MB for the colour bytes alone at 800,000
cells. The measured budget applies to the stated workloads.

Run the measurements from any checkout:

```sh
flock /tmp/seam-cargo.lock env CARGO_BUILD_JOBS=4 cargo test --locked -p seam-vt footprint -- --nocapture
```

## The recordings

`tests/corpus.rs` parses the seventeen named cases of the plan (btop, fzf, less and neovim at
120×40 and 240×240; emacs, top and vim at 120×40, 240×240 and 60×60). They are synthetic:
`tests/support/recordings.rs` makes each in Rust from the escape sequences the program is known
to emit, because the real tmux bench recordings are not in this repository yet; 12/M14 brings
them and `xtask corpus`, and they replay through the same test once they are in
`tests/corpus/term/`. No byte of the synthetic ones comes from a real program's output.
