//! Shared support for tests ported from `engine/angband/src/tests/`.

// Each custom-harness suite uses only the helpers it needs, exactly why the C
// fixture header marks TEST_DATA `unused`. common_framework.rs executes the
// support tests under the standard Rust harness, so no negative test is skipped.
#![allow(dead_code, unused_imports)]

pub mod fixtures;
pub mod runner;
pub mod utils;
