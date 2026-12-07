# seam-vt

The in-memory terminal emulator ([area 12](../../plans/areas/12-multiplexer.md)). This
package provides the grid, visible rows and bounded history. It may use shared protocol
and base types as they arrive. It must never depend on node or platform crates, perform
I/O or read a clock.

Grid property and regression tests live in `tests/grid.rs`. Footprint measurements
live in `src/grid/memory.rs` and run in the default suite.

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
