# seam-vt

The in-memory terminal emulator ([area 12](../../plans/areas/12-multiplexer.md)). This
package provides the grid, visible rows and bounded history. It may use shared protocol
and base types as they arrive. It must never depend on node or platform crates, perform
I/O or read a clock.

Grid property and regression tests live in `tests/grid.rs`. Footprint measurements
live in `src/grid/memory.rs`.
