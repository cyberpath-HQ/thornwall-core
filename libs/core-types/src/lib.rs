// SPDX-License-Identifier: Apache-2.0

//! Core shared types and identifiers for Thornwall.
//!
//! This crate is part of the initial Thornwall workspace skeleton. Functional
//! implementation is tracked by the development plans and is intentionally not
//! present yet.

/// Returns the canonical crate identifier.
#[must_use]
pub const fn crate_id() -> &'static str {
    "core-types"
}
