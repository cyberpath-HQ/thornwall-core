# Content licenses

Thornwall Core separates executable code from content and compliance data.
Content packages carry their own version, checksum, provenance and license
metadata, and are built only by the dedicated content utilities from configured
providers. Signed content packages are produced by dedicated content utilities.

## Public content in Thornwall Core

- Open Core distributes generic, independently authored clean-room baselines
  for Linux, Windows and macOS. They are called baselines, may be informed by
  publicly documented CIS hardening principles, and are never CIS-branded or
  certified.
- Public baselines contain no CIS text, marks, branding, Wazuh attribution or
  GPL code. Declarative checks are data and execute no shell code.
- Third-party public content sources require explicit registration here with
  source URL, license and attribution before any file is copied into a platform
  crate. Examples of acceptable sources include Apache-2.0 LOLDrivers data,
  MIT ReversingLabs YARA rules, MITRE ATT&CK and OCSF data, each kept in its
  own package under its own license.
- No GPL, AGPL or other copyleft content may be copied into Apache-2.0 or
  Elastic-2.0 crates or packages.
- No AI or LLM model files are distributed in any package.

## License-restricted Enterprise content

- CIS and Wazuh-derived baseline content is license-restricted and is never
  present in `thornwall-core` or in Open Core packages.
- Enterprise obtains that content only through private authenticated online
  providers or prebuilt signed offline bundles stored in the private
  `thornwall-enterprise` repository.
- Access requires a valid Enterprise license. Deduplication and license and
  provenance records stay in private compliance records not shown in the UI.
- Private provider details and bundles are not referenced by this public
  repository. Public adapters and community sharing remain available to all.
- CIS membership remains an external prerequisite where required.
