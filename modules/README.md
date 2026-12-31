# Native modules

Open native modules licensed under Elastic License 2.0 (SPDX `Elastic-2.0`).

## Purpose

Native modules in this directory are linked into the server or relay through
`platform-spi`. They decide security or reachability or sit on every event
path. Each module compiles as a Rust crate with `[lints] workspace = true` and
the Elastic-2.0 license header.

## Manifest generator placeholder

`release/versions.toml` contains a `[generators]` placeholder for native module
entries (`native_module_kind` / `modules/*`). Module manifests are populated by
their owning work packages and by the packaging tooling; the placeholder keeps
the schema ready without inventing component versions before a module exists.

## Status

Bootstrap placeholder. No native module crate exists yet.

## Usage

Add a native module under `modules/<name>/` with Elastic-2.0 headers, workspace lint inheritance and `platform-spi` integration. Module release entries are generated after the crate exists.

## License

Elastic License 2.0 (`Elastic-2.0`). See `LICENSES/ELv2.txt`.
