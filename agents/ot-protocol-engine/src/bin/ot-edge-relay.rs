// SPDX-License-Identifier: Apache-2.0

//! Bootstrap placeholder for the `ot-edge-relay` binary.

use std::io::Write as _;

/// Placeholder entry point that reports that only the bootstrap skeleton exists.
fn main() -> std::io::Result<()> {
    let mut stdout = std::io::stdout().lock();
    writeln!(
        stdout,
        "ot-edge-relay: Thornwall bootstrap skeleton, no functionality is implemented yet"
    )
}
