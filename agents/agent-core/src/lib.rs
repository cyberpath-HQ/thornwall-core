// SPDX-License-Identifier: Apache-2.0

//! Core endpoint agent runtime and edge-agent binary.
//!
//! This crate is part of the initial Thornwall workspace skeleton. Functional
//! implementation is tracked by the development plans and is intentionally not
//! present yet.

/// Returns the canonical crate identifier.
#[must_use]
pub const fn crate_id() -> &'static str {
    "agent-core"
}
