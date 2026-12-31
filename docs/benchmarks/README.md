# Public benchmark reports

This directory contains human-readable public Open Core benchmark reports.
Every release includes the Open Core results and reports, and every component
version bump includes a generated benchmark table in `CHANGELOG.md`.

The bootstrap skeleton has no benchmarked paths yet. Release verification uses
the versioned profiles in `benchmarks/profiles/` and the manifest in
`benchmarks/manifest.toml`. Reports record the versioned cgroup profile and
calibrated host class.
