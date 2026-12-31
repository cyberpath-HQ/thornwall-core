# ot-micro-beacon

## Purpose

Lightweight OT micro beacon component.

This crate is a bootstrap skeleton of the public `thornwall-core` workspace.
It exposes only the `crate_id` marker function until the owning work packages
implement the component.
## Usage

```bash
cargo build -p ot-micro-beacon
cargo test -p ot-micro-beacon
```

## Dependencies

No external crates are used in the bootstrap skeleton. All future third-party
dependencies must be declared once in the root `[workspace.dependencies]` table
and pinned in `Cargo.lock`.

## License

`Apache-2.0`. See the repository `LICENSE-MATRIX.md` and `LICENSES/` directory.
The source file SPDX header is `SPDX-License-Identifier: Apache-2.0`.
