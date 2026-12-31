# node

## Purpose

Open Core server binary crate and thornwall-node-oss binary.

This crate is a bootstrap skeleton of the public `thornwall-core` workspace.
It exposes only the `crate_id` marker function until the owning work packages
implement the component.
This crate also builds the `thornwall-node-oss` binary target at `src/bin/thornwall-node-oss.rs`.

## Usage

```bash
cargo build -p node
cargo test -p node
```

## Dependencies

No external crates are used in the bootstrap skeleton. All future third-party
dependencies must be declared once in the root `[workspace.dependencies]` table
and pinned in `Cargo.lock`.

## License

`Elastic-2.0`. See the repository `LICENSE-MATRIX.md` and `LICENSES/` directory.
The source file SPDX header is `SPDX-License-Identifier: Elastic-2.0`.
