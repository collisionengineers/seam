# seam-vt

The in-memory terminal emulator ([area 12](../../plans/areas/12-multiplexer.md)). This
package provides the grid, visible rows and bounded history. It may use shared protocol
and base types as they arrive. It must never depend on node or platform crates, perform
I/O or read a clock.

Grid property and regression tests live in `tests/grid.rs`. Footprint measurements
live in `src/grid/memory.rs`.

## History footprint

M1 uses 64-row LZ4 pages for cold cell words. The visible rows, the most recent
screenful of history and any rows waiting to fill a page keep their eight-byte
packed cells. A read decodes one page at a time. Per-line metadata and sparse
extended cells stay typed and can be dropped immediately on trim.

These figures cover a grid with **10,000 history rows**, 80 columns and 24
visible rows. They were computed from type sizes and allocated capacities in a
dev test build on x86-64 GNU/Linux, Rust 1.100.1. They include the grid value,
allocated deque and vector slots, boxed cluster text and compressed blocks.
They exclude allocator bookkeeping, fragmentation and temporary compression
and read buffers. One page expands to at most 40,960 bytes of cell words at
80 columns.

| Workload | Uncompressed | Paged | Difference from 4,000,000 bytes |
|---|---:|---:|---:|
| Shell output, first 10,000 physical rows from `git grep -n --no-color '^' 8409f3f -- plans` | 6,704,584 B | 2,243,109 B | 1,756,891 B under |
| Dense stress case, 10,000 full rows of seeded printable ASCII | 7,397,864 B | 3,252,509 B | 747,491 B under |

The uncompressed measurements missed the 4 MB issue budget by 2,704,584 and
3,397,864 bytes. That triggered cold history compression. The measured shell
output also fits the separate 3 MB ordinary-shell target in
[02](../../plans/02-repo-and-toolchain.md#performance-budgets).
The dense stress case exceeds that target by 252,509 bytes. These workloads
use default styles. A history dominated by extended cells or incompressible
packed words can use more memory.

Run both measurements from a checkout that includes the base commit:

```sh
CARGO_BUILD_JOBS=2 cargo test --locked -p seam-vt footprint -- --include-ignored --nocapture
```

The shell workload is opt-in because it reads tracked content from a fixed
commit. The dense workload runs by default and needs only the crate.
