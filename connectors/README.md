# Connectors

Public Apache-2.0 bidirectional connectors for Thornwall Core.

## Purpose

This directory will host connectors that pull data from external systems and
push actions or acknowledgements back through public APIs. Connector crates
are implemented by their owning work packages and must follow the workspace
lint, license, policy and benchmark gates.

## Status

Bootstrap placeholder. No connector crate exists yet.

## Dependencies

Connector crates use only dependencies centralized in the root
`[workspace.dependencies]` table and pass `cargo-deny`.

## Usage

Connect to a new connector by adding its crate under `connectors/<name>/` with a README, Apache-2.0 SPDX headers, workspace lint inheritance and tests. No placeholder crate exists yet.

## License

Apache-2.0. Every source file must carry
`SPDX-License-Identifier: Apache-2.0` and a matching `Cargo.toml` license field.
