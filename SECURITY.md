# Security policy

## Supported versions

Thornwall Core follows bump-only SemVer. Security fixes are provided for the
active development line and supported pre-release lines. Version and tag
details are recorded in `release/versions.toml` and `CHANGELOG.md`.

## Reporting a vulnerability

Do not open a public issue, discussion or pull request for a suspected
vulnerability. Report it privately to the CyberPath security team through the
GitHub Security Advisory form for this repository or by email to
security@cyberpath-hq.com. Include:

- affected component, version and commit;
- a description of the issue and the impact;
- reproduction steps or a proof of concept;
- any suggested mitigation;
- whether the report includes cryptographic material or a cryptographic
  weakness.

We acknowledge reports within a reasonable time, keep reporters informed of
triage and remediation, and coordinate disclosure. Please allow time for a fix
and release before publishing details.

## Cryptographic disclosure

Thornwall uses hybrid post-quantum cryptography. A report involving key
exchange, signatures, certificate handling, the FIPS mode, TLS or QUIC
transport, key storage or random number generation must clearly state the
algorithm, protocol version and affected component. Do not include real private
keys, production credentials or tenant data in a report; use synthetic test
vectors. Cryptographic issues are treated as high severity and reviewed by a
dedicated security review agent before a fix is accepted.

## Safe harbor

We will not pursue legal action against researchers who act in good faith,
avoid privacy violations and service disruption, and give us reasonable time
to remediate before public disclosure.
