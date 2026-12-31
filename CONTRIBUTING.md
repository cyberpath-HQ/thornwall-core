# Contributing to Thornwall Core

Thank you for your interest in Thornwall Core. Contributions are welcome under
the licenses in `LICENSE-MATRIX.md` and require acceptance of `CLA.md`.

## Ground rules

- Read `README.md`, `LICENSE-MATRIX.md`, `SECURITY.md` and `CLA.md` first.
- Every external contributor must satisfy the CLA check before merge.
- Use ASCII hyphen-minus characters; `cargo xtask lint-dash` checks the
  repository.
- Every commit should follow Conventional Commits, be atomic, focused and
  cherry-pickable, and update the affected component version and changelog
  entry when a component changes. Use `cargo xtask bump` for component bumps.
- Update the relevant README, docstrings and complex-logic comments whenever
  code changes.
- Add tests for every behavior change and keep the workspace test suite green.

## Development workflow

1. Install the pinned toolchain with `rustup toolchain install` (rustup reads
   `rust-toolchain.toml`), Docker for the full local harness and Bun 1.5.0 for
   `web-ui/`.
2. Work on the appropriate release-line branch: `alpha-<major>.x` for
   development, `beta-<major>.x` for promotion and `<major>.x` for production.
3. Make focused changes, add tests and documentation, and bump affected
   components with `cargo xtask bump <component> <fix|feature|major> "note"`.
4. Run the local gates:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo test --workspace
cargo xtask ci --fast
```

5. For container-backed storage and database checks run `cargo xtask ci --full`
   or `docker compose -f docker-compose.dev.yml --profile full up -d --wait`.
6. Open a pull request using the repository template and describe the affected
   components, version bumps and tests.

## Security

Report vulnerabilities privately as described in `SECURITY.md`. Do not open
public issues for security or cryptographic disclosures.
