# sample-plugin placeholder

This directory is a placeholder for the first public sample WASM plugin.

## Purpose

Demonstrate the package layout consumed by `wasm-runtime` and built only
against the public `libs/plugin-sdk` WIT interfaces. A real plugin package will
contain:

- `Cargo.toml` targeting `wasm32-wasip2` with the Apache-2.0 license;
- `src/lib.rs` implementing the exported component interfaces;
- `manifest/package.toml` with id, version, license and signed content metadata;
- `README.md` with usage, permissions and license;
- package metadata and assets for the plugin.

## Status

Placeholder only. No build target exists in the workspace yet.

## Usage

This directory is documentation-only until the sample plugin work package adds a `wasm32-wasip2` crate and manifest.

## License

Apache-2.0.
