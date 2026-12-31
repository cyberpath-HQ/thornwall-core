# agent-core

## Purpose

Core endpoint agent runtime and edge-agent binary.

This crate is a bootstrap skeleton of the public `thornwall-core` workspace.
It exposes only the `crate_id` marker function until the owning work packages
implement the component.
This crate also builds the `edge-agent` binary target at `src/bin/edge-agent.rs`.

## Usage

```bash
cargo build -p agent-core
cargo test -p agent-core
```

## Dependencies

No external crates are used in the bootstrap skeleton. All future third-party
dependencies must be declared once in the root `[workspace.dependencies]` table
and pinned in `Cargo.lock`.

## License

`Apache-2.0`. See the repository `LICENSE-MATRIX.md` and `LICENSES/` directory.
The source file SPDX header is `SPDX-License-Identifier: Apache-2.0`.
