# Shared integration harness

This directory will hold the shared integration and acceptance test harness
for Thornwall Core, including multi-tenant isolation checks, storage backend
contract fixtures and container-backed smoke tests.

## Status

Bootstrap placeholder. Component unit tests live next to their crates; xtask
tests live in `xtask/src`.

## Test environment

- Storage tests use the filesystem fast profile, Garage or RustFS.
- Integration tests run locally with the container harness and resource
  limits from `benchmarks/profiles/`.

## Usage

Run unit tests with `cargo test --workspace`; shared integration fixtures will be added here and wired into `cargo xtask ci`.

## License

Apache-2.0.
