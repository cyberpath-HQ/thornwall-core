# xtask

Developer automation for the Thornwall Core workspace. The binary is standard
library only and has no external dependencies.

## Purpose

`xtask` implements the local gates that are also run in CI:

- `check-policy`: fails on `#[cfg(feature = ...)]` business gates and on
  `unsafe` outside approved `sys-*` crates, with `SAFETY` comment enforcement.
- `check-toolchain`: verifies the pinned nightly channel, components and
  profile in `rust-toolchain.toml`, the build profiles in `Cargo.toml` and the
  target rustflags in `.cargo/config.toml` against
  `docs/spec/rust-optimizations.md`, and checks the active `rustc --version`.
- `lint-sync`: verifies `[workspace.lints.clippy]` matches
  `docs/lints/clippy-baseline.toml` verbatim, every crate sets
  `[lints] workspace = true` and crash-safety lints stay deny-level.
- `lint-dash`: rejects Unicode dashes in workspace text files.
- `license-check`: verifies SPDX headers and manifests against
  `LICENSE-MATRIX.md`.
- `bump <component> <fix|feature|major> [note]`: bump-only SemVer manifest and
  changelog update.
- `bump-check [--base <ref>]`: validates manifest transitions and changelog
  entries; initial manifest state passes cleanly.
- `tag-alpha <component> [--create]`: prints or creates the `alpha-<version>` tag.
- `promote-beta [--create-tag]`: rewrites `alpha` tag prefixes to `beta` without
  changing versions.
- `branch-check [--branch <name>]`: validates `alpha-<major>.x`,
  `beta-<major>.x` and `<major>.x` branch names.
- `ci [--fast|--full]`: runs the local gate set; `--full` additionally starts
  the Docker Compose PostgreSQL, Garage and RustFS services, runs smoke checks
  and tears them down.
- `bench`: reports that the bootstrap skeleton has no benchmarked paths yet.

## Usage

From the repository root:

```bash
cargo xtask check-policy
cargo xtask check-toolchain
cargo xtask lint-sync
cargo xtask lint-dash
cargo xtask license-check
cargo xtask branch-check
cargo xtask bump-check
cargo xtask ci --fast
```

## Dependencies

Standard library only. The crate inherits workspace lints with
`[lints] workspace = true`.

## License

Apache-2.0.
