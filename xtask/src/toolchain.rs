// SPDX-License-Identifier: Apache-2.0

//! Toolchain pin and build profile assertions.

use crate::util::{DynError, out, read_text};
use std::path::Path;
use std::process::Command;

/// Exact rustup channel that carries the pinned compiler build.
///
/// rustup names nightly channels by their release date while the compiler
/// version reports the commit date. Channel `nightly-2026-12-31` resolves to
/// `1.103.0-nightly (528ecff3e 2026-12-30)`.
pub const EXPECTED_CHANNEL: &str = "nightly-2026-12-31";

/// Exact compiler version string required by the development plans.
pub const EXPECTED_VERSION: &str = "1.103.0-nightly (528ecff3e 2026-12-30)";

/// Parses a simple `key = value` line from a TOML fixture.
fn parse_kv(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let code = trimmed.split_once('#').map_or(trimmed, |(left, _)| left);
    let (key, value) = code.split_once('=')?;
    Some((key.trim().to_owned(), value.trim().to_owned()))
}

/// Returns the key/value lines of a TOML table section.
fn section_values(content: &str, header: &str) -> Option<Vec<(String, String)>> {
    let mut found = false;
    let mut values = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if found {
                break;
            }
            if trimmed == header {
                found = true;
            }
            continue;
        }
        if found && let Some(pair) = parse_kv(line) {
            values.push(pair);
        }
    }
    found.then_some(values)
}

/// Returns a value from a parsed key/value list.
fn value_of<'a>(values: &'a [(String, String)], key: &str) -> Option<&'a str> {
    values
        .iter()
        .find(|entry| entry.0.as_str() == key)
        .map(|entry| entry.1.as_str())
}

/// Validates `rust-toolchain.toml` against the exact pinned toolchain.
///
/// # Errors
///
/// Returns an error when the channel is unpinned or mismatched, or when the
/// required components and minimal profile are not configured.
pub fn validate_toolchain_toml(content: &str) -> Result<(), String> {
    let values = section_values(content, "[toolchain]")
        .ok_or_else(|| "rust-toolchain.toml is missing the [toolchain] table".to_owned())?;
    let channel = value_of(&values, "channel")
        .ok_or_else(|| "rust-toolchain.toml is missing channel".to_owned())?
        .trim_matches('"');
    if channel != EXPECTED_CHANNEL {
        if channel == "nightly"
            || channel == "stable"
            || channel == "beta"
            || !channel.starts_with("nightly-")
        {
            return Err(format!(
                "rust-toolchain.toml must pin an exact nightly channel ({EXPECTED_CHANNEL} for {EXPECTED_VERSION}), found '{channel}'"
            ));
        }
        return Err(format!(
            "rust-toolchain.toml pins '{channel}' but {EXPECTED_VERSION} requires channel '{EXPECTED_CHANNEL}'"
        ));
    }
    let components = value_of(&values, "components")
        .ok_or_else(|| "rust-toolchain.toml is missing components".to_owned())?;
    let component_ok = |name: &str| {
        components.split(',').any(|item| {
            item.trim()
                .trim_matches(|ch| ch == '[' || ch == ']' || ch == '"')
                == name
        })
    };
    if !component_ok("rustfmt") || !component_ok("clippy") {
        return Err("rust-toolchain.toml must list both rustfmt and clippy components".to_owned());
    }
    let profile = value_of(&values, "profile")
        .ok_or_else(|| "rust-toolchain.toml is missing profile".to_owned())?
        .trim_matches('"');
    if profile != "minimal" {
        return Err(format!(
            "rust-toolchain.toml profile must be 'minimal', found '{profile}'"
        ));
    }
    Ok(())
}

/// Returns the value of a key in a table or an error.
fn require_value(
    values: &[(String, String)],
    table: &str,
    key: &str,
    expected: &str,
) -> Result<(), String> {
    match value_of(values, key) {
        Some(actual) if actual == expected => Ok(()),
        Some(actual) => Err(format!(
            "{table}: expected {key} = {expected}, found {actual}"
        )),
        None => Err(format!("{table}: missing {key} = {expected}")),
    }
}

/// Validates the workspace Cargo.toml profiles and cargo features against the guide.
///
/// # Errors
///
/// Returns an error when required build profile settings drift from
/// `docs/spec/rust-optimizations.md`.
pub fn validate_profiles(cargo_toml: &str) -> Result<(), String> {
    let features_line = cargo_toml
        .lines()
        .find(|line| line.trim_start().starts_with("cargo-features"))
        .ok_or_else(|| "Cargo.toml is missing cargo-features".to_owned())?;
    if !features_line.contains("trim-paths") || !features_line.contains("profile-rustflags") {
        return Err(
            "Cargo.toml cargo-features must include trim-paths and profile-rustflags".to_owned(),
        );
    }
    let dev = section_values(cargo_toml, "[profile.dev]")
        .ok_or_else(|| "Cargo.toml is missing [profile.dev]".to_owned())?;
    require_value(&dev, "[profile.dev]", "incremental", "true")?;
    let release = section_values(cargo_toml, "[profile.release]")
        .ok_or_else(|| "Cargo.toml is missing [profile.release]".to_owned())?;
    let expected = [
        ("opt-level", "3"),
        ("lto", "\"fat\""),
        ("codegen-units", "1"),
        ("incremental", "false"),
        ("debug", "\"none\""),
        ("strip", "\"symbols\""),
        ("panic", "\"unwind\""),
        ("overflow-checks", "false"),
        ("debug-assertions", "false"),
        ("rpath", "false"),
        ("trim-paths", "\"all\""),
    ];
    for (key, value) in expected {
        require_value(&release, "[profile.release]", key, value)?;
    }
    Ok(())
}

/// Validates the target-specific rustflags in `.cargo/config.toml`.
///
/// # Errors
///
/// Returns an error when a mandatory target block or flag from the guide is
/// missing.
pub fn validate_cargo_config(content: &str) -> Result<(), String> {
    let required_blocks = [
        "[target.'cfg(all(target_os = \"linux\", target_arch = \"x86_64\", target_env = \"gnu\"))']",
        "[target.'cfg(all(target_os = \"linux\", target_arch = \"x86_64\", target_env = \"musl\"))']",
        "[target.'cfg(all(target_os = \"linux\", target_arch = \"aarch64\"))']",
        "[target.'cfg(all(target_os = \"macos\", target_arch = \"aarch64\"))']",
        "[target.'cfg(all(target_os = \"windows\", target_arch = \"x86_64\", target_env = \"msvc\"))']",
        "[target.'cfg(all(target_arch = \"x86\", target_pointer_width = \"32\"))']",
    ];
    for block in required_blocks {
        if !content.lines().any(|line| line.trim() == block) {
            return Err(format!(
                ".cargo/config.toml is missing target block {block}"
            ));
        }
    }
    let required_flags = [
        "target-cpu=x86-64-v3",
        "cf-protection=full",
        "target-feature=+crt-static",
        "branch-protection=bti,pac-ret",
        "target-cpu=apple-m1",
        "control-flow-guard=yes",
        "target-feature=+sse2",
    ];
    for flag in required_flags {
        if !content.contains(flag) {
            return Err(format!(".cargo/config.toml is missing target flag {flag}"));
        }
    }
    if !content.contains("xtask = \"run --package xtask --\"") {
        return Err(".cargo/config.toml is missing the xtask alias".to_owned());
    }
    if !content.contains("embed-bitcode=yes") || !content.contains("threads=8") {
        return Err(".cargo/config.toml is missing common optimization flags".to_owned());
    }
    Ok(())
}

/// Runs the toolchain pin, profile and actual compiler version checks.
///
/// # Errors
///
/// Returns an error when files cannot be read, assertions fail or the active
/// compiler does not match the pinned version.
pub fn run(root: &Path) -> Result<(), DynError> {
    let toolchain = read_text(&root.join("rust-toolchain.toml"))?;
    validate_toolchain_toml(&toolchain)?;
    let cargo_toml = read_text(&root.join("Cargo.toml"))?;
    validate_profiles(&cargo_toml)?;
    let config = read_text(&root.join(".cargo/config.toml"))?;
    validate_cargo_config(&config)?;
    let output = Command::new("rustc").arg("--version").output()?;
    if !output.status.success() {
        return Err("rustc --version failed".into());
    }
    let actual = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let expected = format!("rustc {EXPECTED_VERSION}");
    if actual != expected {
        return Err(format!(
            "active compiler is '{actual}' but the pinned toolchain requires '{expected}'"
        )
        .into());
    }
    out(&format!(
        "check-toolchain: ok ({actual}, channel {EXPECTED_CHANNEL}, profiles match guide)"
    ))?;
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::{
        EXPECTED_CHANNEL, validate_cargo_config, validate_profiles, validate_toolchain_toml,
    };

    /// Builds a valid toolchain fixture for the pinned channel.
    fn good_toolchain() -> String {
        format!(
            "[toolchain]\nchannel = \"{EXPECTED_CHANNEL}\"\ncomponents = [\"rustfmt\", \"clippy\"]\nprofile = \"minimal\"\n"
        )
    }

    /// Builds a minimal valid profile fixture matching the guide.
    fn good_profiles() -> String {
        String::from(
            "cargo-features = [\"profile-rustflags\", \"trim-paths\"]\n\n[profile.dev]\nincremental = true\n\n[profile.release]\nopt-level = 3\nlto = \"fat\"\ncodegen-units = 1\nincremental = false\ndebug = \"none\"\nstrip = \"symbols\"\npanic = \"unwind\"\noverflow-checks = false\ndebug-assertions = false\nrpath = false\ntrim-paths = \"all\"\n",
        )
    }

    /// The pinned toolchain fixture passes while unpinned and mismatched fixtures fail.
    #[test]
    fn toolchain_fixture_validation() {
        assert!(
            validate_toolchain_toml(&good_toolchain()).is_ok(),
            "pinned fixture must pass"
        );
        let unpinned = good_toolchain().replace(EXPECTED_CHANNEL, "nightly");
        assert!(
            validate_toolchain_toml(&unpinned).is_err(),
            "unpinned nightly must fail"
        );
        let mismatched = good_toolchain().replace(EXPECTED_CHANNEL, "nightly-2026-12-30");
        assert!(
            validate_toolchain_toml(&mismatched).is_err(),
            "mismatched nightly date must fail"
        );
        let missing = good_toolchain().replace("\"clippy\"", "\"rust-src\"");
        assert!(
            validate_toolchain_toml(&missing).is_err(),
            "missing clippy must fail"
        );
    }

    /// Profile drift fixtures fail while the guide-matching fixture passes.
    #[test]
    fn profile_fixture_validation() {
        assert!(
            validate_profiles(&good_profiles()).is_ok(),
            "guide profile fixture must pass"
        );
        let drift = good_profiles().replace("lto = \"fat\"", "lto = \"thin\"");
        assert!(validate_profiles(&drift).is_err(), "LTO drift must fail");
        let missing = good_profiles().replace("trim-paths = \"all\"\n", "");
        assert!(
            validate_profiles(&missing).is_err(),
            "missing trim-paths must fail"
        );
    }

    /// Cargo config validation accepts a full fixture and rejects missing target blocks.
    #[test]
    fn config_fixture_validation() {
        let good = String::from(
            "[alias]\nxtask = \"run --package xtask --\"\n\n[build]\nrustflags = [\"-C\", \"embed-bitcode=yes\", \"-Z\", \"threads=8\"]\n\n[target.'cfg(all(target_os = \"linux\", target_arch = \"x86_64\", target_env = \"gnu\"))']\nrustflags = [\"-C\", \"target-cpu=x86-64-v3\", \"-Z\", \"cf-protection=full\"]\n[target.'cfg(all(target_os = \"linux\", target_arch = \"x86_64\", target_env = \"musl\"))']\nrustflags = [\"-C\", \"target-feature=+crt-static\"]\n[target.'cfg(all(target_os = \"linux\", target_arch = \"aarch64\"))']\nrustflags = [\"-Z\", \"branch-protection=bti,pac-ret\"]\n[target.'cfg(all(target_os = \"macos\", target_arch = \"aarch64\"))']\nrustflags = [\"-C\", \"target-cpu=apple-m1\"]\n[target.'cfg(all(target_os = \"windows\", target_arch = \"x86_64\", target_env = \"msvc\"))']\nrustflags = [\"-C\", \"control-flow-guard=yes\"]\n[target.'cfg(all(target_arch = \"x86\", target_pointer_width = \"32\"))']\nrustflags = [\"-C\", \"target-feature=+sse2\"]\n",
        );
        assert!(
            validate_cargo_config(&good).is_ok(),
            "complete config fixture must pass"
        );
        let drifted = good.replace("target-cpu=x86-64-v3", "target-cpu=native");
        assert!(
            validate_cargo_config(&drifted).is_err(),
            "drifted target flag must fail"
        );
    }
}
