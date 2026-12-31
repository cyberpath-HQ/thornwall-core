# Third-party notices

The bootstrap skeleton contains no third-party Rust or frontend dependencies.
The workspace resolves with zero external crates and the frontend dependency
versions are pinned in `web-ui/package.json` and its lockfile.

When dependencies are added, this file must list every third-party component
whose license requires attribution, together with its version, license and
source URL. The dependency policy in `deny.toml` permits only the permissive
licenses listed there and forbids `openssl-sys`, Java bridges, GPL/AGPL code in
platform crates and deprecated crates.

Content sources, rules and baseline data are listed separately in
`CONTENT_LICENSES.md`.
