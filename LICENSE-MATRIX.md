# License matrix

Thornwall Core is an Open Core repository. Every path has one explicit license.
The SPDX identifier in `Cargo.toml` or `package.json` and in each source file
header must match this table; `cargo xtask license-check` enforces the mapping.

| Path or artifact | License | SPDX identifier | Notes |
| --- | --- | --- | --- |
| `libs/*` | Apache License 2.0 | `Apache-2.0` | Public SDKs and shared libraries, including `market-client` and `telemetry-helpers`. |
| `agents/*` | Apache License 2.0 | `Apache-2.0` | Public agents and agent-side components, including `edge-agent`, `edge-agent-legacy` and `ot-edge-relay`. |
| `connectors/*` | Apache License 2.0 | `Apache-2.0` | Public bidirectional connectors. |
| `plugins/*` | Apache License 2.0 | `Apache-2.0` | Public open WASM plugins built only against `plugin-sdk`. |
| `utilities/*` | Apache License 2.0 | `Apache-2.0` | Public content utilities and `package-builder`. |
| `modules/*` | Elastic License 2.0 | `Elastic-2.0` | Open native modules linked through `platform-spi`. |
| `server/*` | Elastic License 2.0 | `Elastic-2.0` | Open Core server crates and binaries including `thornwall-node-oss`. |
| `web-ui/*` | Elastic License 2.0 | `Elastic-2.0` | React + Mantine + Tailwind static SPA. |
| `xtask/*`, `scripts/*` | Apache License 2.0 | `Apache-2.0` | Developer automation and repository tooling. |
| `deploy/*`, `tests/*`, `benchmarks/*` | Apache License 2.0 | `Apache-2.0` | Declarative templates, harness configuration and benchmark profiles unless a file states otherwise. |
| `assets/brand/*` | All rights reserved | `LicenseRef-CyberPath-Brand` | CyberPath brand assets; not covered by the source code licenses. |
| `docs/*` | Apache License 2.0 | `Apache-2.0` | Documentation in this public repository. |

The full license texts are in `LICENSES/Apache-2.0.txt` and `LICENSES/ELv2.txt`.
Third-party dependency licenses are listed in `THIRD_PARTY_NOTICES.md` and
`cargo-deny` enforces the allowlist in `deny.toml`.

Content packages have their own license metadata in their package manifest and
are not covered by the code license above. See `CONTENT_LICENSES.md`.
