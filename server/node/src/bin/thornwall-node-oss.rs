// SPDX-License-Identifier: Elastic-2.0

//! Bootstrap placeholder for the `thornwall-node-oss` binary.

use std::io::Write as _;

/// Placeholder entry point that reports that only the bootstrap skeleton exists.
fn main() -> std::io::Result<()> {
    let mut stdout = std::io::stdout().lock();
    writeln!(
        stdout,
        "thornwall-node-oss: Thornwall bootstrap skeleton, no functionality is implemented yet"
    )
}
