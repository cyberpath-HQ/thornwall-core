# plugin-sdk

Apache-2.0 SDK and WIT contract definitions for Thornwall WASM plugins.

## Purpose

`plugin-sdk` is the only API surface public plugins may build against. Plugins
are WASI Component Model packages targeting `wasm32-wasip2` and are executed
by `server/wasm-runtime` with zero ambient authority.

## WIT interface plan

The WIT contracts are introduced by the WASM SDK work packages. The planned
package namespace is `thornwall:plugin`, with separate world and interface
files for:

- `host-types`: shared identifiers, severity levels, timestamps and OCSF event
  references used in host calls;
- `event-ingest`: streaming read of normalized event batches with explicit
  acknowledgement;
- `detection`: rule evaluation hooks that return findings and confidence;
- `action`: bounded action requests that are always routed through the host
  policy and approval layer, never executed directly by the plugin;
- `config-and-state`: typed configuration schema reads and bounded per-plugin
  state storage with quotas;
- `telemetry`: structured logging and counters forwarded to the host redaction
  pipeline.

No WIT file is published yet; this plan is a placeholder for the owning work
packages. Generated bindings must stay in sync with the WIT files, and any
contract change requires a version bump of affected plugins.

## Usage

```bash
cargo build -p plugin-sdk
cargo test -p plugin-sdk
```

## Dependencies

No external crates are used in the bootstrap skeleton.

## License

Apache-2.0.
