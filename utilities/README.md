# Utilities

Public Apache-2.0 content utilities for Thornwall Core.

## Purpose

This directory holds public utilities that build and validate signed content
packages and application packages. The public package builder
(`utilities/package-builder/`) belongs here later. It assembles and signs
software, WASM, module and Enterprise packages from compiled artifacts plus
`manifest/package.toml`, README, license/notices and assets, and is called by
release pipelines.

## Status

Bootstrap placeholder. No utility crate exists yet.

## Usage

Run public content utilities from this directory once implemented; the
package builder will be invoked by release pipelines.

## License

Apache-2.0.
