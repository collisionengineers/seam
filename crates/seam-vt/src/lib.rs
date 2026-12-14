//! In-memory terminal emulation: the grid and the escape sequence parser.
//!
//! [`grid`] stores cells and history; [`parser`] turns the bytes of a program
//! into actions for a screen to apply. The crate does no I/O and reads no
//! clock.

pub mod grid;
pub mod parser;
