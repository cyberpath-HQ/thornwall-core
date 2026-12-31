# Thornwall web-ui

Elastic License 2.0 (ELv2) React + Mantine + Tailwind static single-page
application skeleton for Thornwall Core.

## Purpose

The frontend is a Vite-built static single-page application written in strict
TypeScript. It communicates with the backend through HTTPS and WSS APIs. This
directory is a bootstrap skeleton: it contains the pinned toolchain manifest,
TypeScript configuration, routing and query providers, a placeholder dashboard
page and test scaffolding.

## Stack

- React 19 and React DOM 19
- Mantine core, hooks, form, notifications and mantine-datatable
- Tailwind CSS with the Vite plugin
- TypeScript in strict mode
- Vite static single-page application build
- TanStack Router and TanStack Query
- Vitest and Playwright for tests
- Bun 1.5.0 as package manager and script runner

All versions in `package.json` are exact pins.

## Usage

```bash
cd web-ui
bun install --frozen-lockfile
bun run typecheck
bun run build
bun test
bun run test:e2e
```

## Lockfile status

`bun.lock` is committed and pins the full frontend dependency tree resolved
from the exact versions in `package.json`. Regenerate it with `bun install`
when a dependency pin changes.

## Dependencies

Runtime and development dependencies are declared only in `package.json` with
exact versions and resolved by the lockfile.

## License

Elastic License 2.0 (SPDX `Elastic-2.0`). See `../LICENSES/ELv2.txt` and the
`LICENSE` file in this directory. Every source file carries the SPDX header
`SPDX-License-Identifier: Elastic-2.0`.
