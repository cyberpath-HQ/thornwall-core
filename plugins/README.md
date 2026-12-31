# Open WASM plugins

Public Apache-2.0 WASM plugins built only against `libs/plugin-sdk` WIT
interfaces and executed by `server/wasm-runtime` with zero ambient authority.

## Contents

- `sample-plugin/`: placeholder documenting the expected plugin package shape.
- `libs/plugin-sdk/`: SDK and WIT contract home; see its README for the planned
  interface list.

Plugins are compiled to `wasm32-wasip2` component model packages. They carry
independent bump-only versions in the marketplace registry and do not bump the
server unless they change `wasm-runtime` or `plugin-sdk` WIT contracts.

## Status

Bootstrap placeholder. No compiled plugin exists yet.

## Usage

Build plugins with the `wasm32-wasip2` target against `libs/plugin-sdk` WIT contracts and place each package under `plugins/<name>/` with its README and manifest.

## License

Apache-2.0. Every WIT file, source file and manifest must declare Apache-2.0.
