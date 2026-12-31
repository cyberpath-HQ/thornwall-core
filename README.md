<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-dark.svg"><img src="assets/brand/logo-light.svg" alt="Thornwall" width="320"></picture></p>

<p align="center">
  <img alt="License: Apache-2.0 OR Elastic-2.0" src="https://img.shields.io/badge/license-Apache--2.0%20OR%20Elastic--2.0-blue?style=for-the-badge">
  <a href="https://github.com/cyberpath-hq/thornwall-core/actions/workflows/ci.yml?branch=alpha-0.x"><img alt="CI status" src="https://github.com/cyberpath-hq/thornwall-core/actions/workflows/ci.yml/badge.svg?branch=alpha-0.x"></a>
  <img alt="Release: alpha-0.1.0" src="https://img.shields.io/badge/release-alpha--0.1.0-orange?style=for-the-badge">
  <img alt="Rust: 1.103.0-nightly" src="https://img.shields.io/badge/rust-1.103.0--nightly-dea584?style=for-the-badge&logo=rust">
  <img alt="Bun: 1.5.0" src="https://img.shields.io/badge/bun-1.5.0-14151A?style=for-the-badge&logo=bun">
  <img alt="TypeScript: 7" src="https://img.shields.io/badge/TypeScript-7.1.2-3178C6?style=for-the-badge&logo=typescript&logoColor=white">
</p>

> [!NOTE]
> **Artificial intelligence.** Thornwall is built with artificial intelligence and encourages its conscious and responsible use. AI-assisted development is accepted and encouraged as long as it is done with understanding: contributors must be able to explain, test and maintain everything they submit, and must follow the project contributing guidelines (CONTRIBUTING.md) and secure development guidelines (SECURITY.md). AI tools support engineering judgment, they do not replace it: every contribution remains the responsibility of its author for correctness, security and license compliance, and must include design, review, testing and documentation. Contributors who have not yet learned software and AI engineering fundamentals are asked to learn them before contributing; submissions that skip these practices do not meet the bar for this project.

# Thornwall Core

Thornwall Core is the public Open Core repository of Thornwall, an XDR
platform that unifies SIEM collection and correlation, endpoint detection and
response, OT security, cloud-native defense, observability, AI runtime security
and read/action APIs across seven operational domains. The repository ships
the shared Rust libraries, endpoint agents, the Open Core server, connectors,
native modules, WASM plugins, utilities and the React web interface.

## Status

Bootstrap skeleton on the Alpha internal line. Every crate compiles with no
external crate dependencies and exposes placeholder entry points only.
Functional implementation arrives with the upcoming Alpha milestones;
deployment manifests, module contents, connectors and plugins are placeholders
in this initial commit. The version manifest `release/versions.toml` starts
every release component at `0.1.0` on branch `alpha-0.x` and is tagged
`alpha-0.1.0`.

## Repository topology

- `libs/` (Apache-2.0): `core-types`, `pqc-crypto`, `wire-proto`,
  `telemetry-helpers`, `market-client`, `plugin-sdk`, `platform-spi`.
- `agents/` (Apache-2.0): `agent-core`, `rule-engine`, `agent-sys-modern`,
  `agent-sys-legacy`, `ot-protocol-engine`, `ot-micro-beacon`.
- `server/` (Elastic-2.0): `db-rls`, `storage-engine`, `ingest-gateway`,
  `egress-router`, `detection-engine`, `action-engine`, `cluster-coordinator`,
  `wasm-runtime`, `case-alert-engine`, `pki-manager`, `usage-meter`,
  `control-plane`, `node`.
- `connectors/`, `modules/`, `plugins/`, `utilities/`, `deploy/` and `tests/`:
  documented placeholders for upcoming milestones. `plugins/` contains a
  sample plugin placeholder; `utilities/` reserves the future public
  `package-builder` utility.
- `web-ui/` (Elastic-2.0): React, Mantine, Tailwind, Vite, TypeScript,
  TanStack Router and TanStack Query static single-page application skeleton,
  with Bun as package manager and script runner.
- `xtask/`: standard-library-only developer automation and local gate runner.
- `benchmarks/`: manifest, cgroup v2 profiles and isolation levels, baselines.
- `docs/`: `development.md`, `benchmarks/`, the mandatory build optimization
  guide in `docs/spec/rust-optimizations.md`, and the canonical clippy baseline
  in `docs/lints/clippy-baseline.toml`.
- `release/versions.toml`, `CHANGELOG.md`: bump-only SemVer manifest and
  changelog.

### Binary targets

| Binary | Crate |
| --- | --- |
| `thornwall-node-oss` | `server/node` |
| `edge-agent` | `agents/agent-core` |
| `edge-agent-legacy` | `agents/agent-sys-legacy` |
| `ot-edge-relay` | `agents/ot-protocol-engine` |
| `thornwall-verify` | `libs/pqc-crypto` |

`infra-operator` and `quic-lb` are provisioned in `release/versions.toml` and
will receive crates in upcoming milestones.

## Getting started

Prerequisites are the pinned Rust nightly toolchain from `rust-toolchain.toml`
(`nightly-2026-12-31`, resolving to `rustc 1.103.0-nightly (528ecff3e
2026-12-30)`), Docker Compose v2 for the full local harness and Bun 1.5.0 for
`web-ui/`.

```bash
cargo build --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo xtask ci --fast
```

`cargo xtask ci --full` additionally starts the pinned PostgreSQL, Garage and
RustFS containers, runs smoke checks and tears them down. Container ports bind
to localhost only and development credentials are generated per run.

The build profiles and target flags follow `docs/spec/rust-optimizations.md`;
the toolchain and profile assertions are described in `docs/development.md`.

```bash
cd web-ui
bun install --frozen-lockfile
bun run typecheck
bun run build
bun run test
```

## License matrix summary

The Open Core repository uses two source licenses by path:

- Apache-2.0: `libs/`, `agents/`, `connectors/`, `plugins/`, `utilities/`,
  `xtask/`, `scripts/`, `docs/` and shared benchmarks/deploy templates.
- Elastic License 2.0 (ELv2, SPDX `Elastic-2.0`): `modules/`, `server/` and
  `web-ui/`.

Full license texts live in `LICENSES/Apache-2.0.txt` and `LICENSES/ELv2.txt`.
The complete mapping is in `LICENSE-MATRIX.md`; third-party dependency
notices are in `THIRD_PARTY_NOTICES.md`; content package licensing and the
clean-room public baseline versus license-restricted Enterprise compliance
content split are documented in `CONTENT_LICENSES.md`.

## Contributing and security

- Read `CONTRIBUTING.md` before opening a pull request.
- External contributions require acceptance of `CLA.md`, enforced by the CLA
  workflow (`CLA/signatures.json` or the `cla-signed` label).
- Report vulnerabilities privately as described in `SECURITY.md`.
- Branch names follow the release model `alpha-<major>.x`, `beta-<major>.x`
  and `<major>.x`. Versions follow bump-only SemVer managed with
  `cargo xtask bump` and checked by `cargo xtask bump-check`.

## Documentation

- Local development and troubleshooting: `docs/development.md`
- Rust build optimization guide: `docs/spec/rust-optimizations.md`
- Public benchmark reports: `docs/benchmarks/README.md`
- License matrix: `LICENSE-MATRIX.md`
- Changelog: `CHANGELOG.md`
