//! The base crate of Seam: what every other crate may depend on. Empty until the
//! protocol track starts (`plans/01-architecture.md`, "The crates").

#[cfg(test)]
mod tests {
    #[test]
    fn   the_test_runner_finds_this_crate() {
        assert_eq!(env!("CARGO_PKG_NAME"), "seam-base");
    }
}
