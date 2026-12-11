//! Wild crate mocking tests — testing mock_crate! against real crates from crates.io.
//!
//! This crate verifies that the mock system can analyze and regenerate the public API
//! of real-world crates without compilation errors.

use mock_macro::mock_crate;

// Attempt to mock the reqwest crate.
// This exercises the analysis pass against a large, feature-rich crate with:
// - Complex generics and trait bounds
// - Async methods
// - Builder patterns
// - Re-exports and type aliases
// - Feature-gated items
mock_crate!(reqwest);

fn main() {}

/// Basic smoke test: can we reference reqwest types after mocking?
#[test]
fn reqwest_types_exist() {
    // Just verify that the mocked reqwest module exposes expected types.
    // If mock_crate! failed to regenerate the API, these would be compile errors.
    let _method = reqwest::Method::GET;
}
