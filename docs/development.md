# Local development

This guide documents the local toolchain, commands, containers and
troubleshooting for the public `thornwall-core` workspace. All gates run
locally on the developer machine; no shared or remote server is required.

## Prerequisites

- The pinned Rust nightly toolchain from `rust-toolchain.toml`
  (`nightly-2026-12-31`, which resolves to
  `rustc 1.103.0-nightly (528ecff3e 2026-12-30)`) with `rustfmt` and `clippy`.
  Rustup reads the toolchain file automatically in the repository directory.
- Docker with Docker Compose v2 for the full local harness (`--full`). The
  fast harness (`--fast`) requires only Rust and does not start containers.
- Bun 1.5.0 for `web-ui/`.
- `unzip` and `zip` are optional helpers for the Java scanner self-test; the
  scanner fails closed when an archive cannot be inspected.

## Fast local gates

```bash
cargo build --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo xtask check-policy
cargo xtask check-toolchain
cargo xtask lint-sync
cargo xtask lint-dash
cargo xtask license-check
cargo xtask branch-check
cargo xtask bump-check
cargo xtask ci --fast
scripts/java-scan --self-test
scripts/java-scan
```

`cargo xtask ci --fast` orchestrates formatting, clippy, workspace tests and
all xtask policy, toolchain, lint sync, dash, license, branch and bump checks
without starting any container.

### Toolchain pin note

The project pins compiler `1.103.0-nightly (528ecff3e 2026-12-30)` in
`rust-toolchain.toml`. Rustup names nightly channels by release date, and
channel `nightly-2026-12-31` is the channel that carries this exact compiler
build.

## Full local harness and containers

The full harness starts PostgreSQL, Garage and RustFS, waits for healthchecks,
runs smoke checks and always tears the stack down with its volumes:

```bash
cargo xtask ci --full
```

The same stack can be started manually. Copy `.env.example` to `.env` and
generate fresh local-only values (for example with `openssl rand -hex 24` and
`openssl rand -hex 32`) before running:

```bash
docker compose -f docker-compose.dev.yml --profile full up -d --wait --wait-timeout 180
docker compose -f docker-compose.dev.yml --profile full ps
docker compose -f docker-compose.dev.yml --profile full down -v --remove-orphans
```

The named volumes are local development volumes only and are removed by
`down -v`. Every port binds to `127.0.0.1`. Ephemeral credentials are generated
per `cargo xtask ci --full` run and are never written into the repository.
The compose stack is tagged with profile `full`; the fast filesystem test
profile uses no containers and is described in
`benchmarks/profiles/storage-fast-filesystem.toml`.

Storage test matrix:

- Fast unit tests: filesystem backend, no containers.
- S3 integration and contract tests: Garage and RustFS, pinned by tag and
  digest, started through Docker Compose.
- Backend-specific contract behavior: dedicated fixtures per Garage and
  RustFS.

## CI runner selection

All workflows use `${{ vars.CI_RUNNER || 'ubuntu-latest' }}`. Set the
repository variable `CI_RUNNER` to the label of a self-hosted runner to prefer
self-hosted execution; when it is unset, GitHub-hosted `ubuntu-latest` is the
fallback. Protected release validation runs through the protected workflow.

## Troubleshooting

- `rust-toolchain.toml` download or channel errors: run `rustup show` in the
  repository root. The pinned channel is `nightly-2026-12-31`.
- `docker compose` reports a missing variable: copy `.env.example` to `.env`
  and fill all values, or use `cargo xtask ci --full` which supplies generated
  values.
- A container does not become healthy: inspect logs with
  `docker compose -f docker-compose.dev.yml --profile full logs <service>` and
  remove stale state with `docker compose -f docker-compose.dev.yml --profile full down -v`.
- Port already in use: stop the conflicting local service; all compose ports
  are bound to `127.0.0.1:15432`, `127.0.0.1:13900-13903` and
  `127.0.0.1:19000`. The non-default host ports avoid collisions with local
  database or object storage daemons.
- `lint-sync` fails: align `[workspace.lints.clippy]` with
  `docs/lints/clippy-baseline.toml` verbatim and keep `[lints] workspace = true`
  in every crate.
- `bump-check` fails on a version change: use `cargo xtask bump <component>
  <fix|feature|major> "note"` so the manifest and changelog stay in sync.

## Frontend

```bash
cd web-ui
bun install --frozen-lockfile
bun run typecheck
bun run build
bun run test
```

The frontend is a static Vite SPA with React, Mantine, Tailwind, TanStack
Router and TanStack Query pinned exactly in `package.json` and
`bun.lock`.
