// SPDX-License-Identifier: Elastic-2.0

//! Open Core server binary crate and thornwall-node-oss binary.
//!
//! This crate is part of the initial Thornwall workspace skeleton. Functional
//! implementation is tracked by the development plans and is intentionally not
//! present yet.

/// Returns the canonical crate identifier.
#[must_use]
pub const fn crate_id() -> &'static str {
    "node"
}
