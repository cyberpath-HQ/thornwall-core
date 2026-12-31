// SPDX-License-Identifier: Apache-2.0

//! Canonical clippy lint table synchronization checks.

use crate::util::{DynError, out, read_text, walk_files};
use std::path::Path;

/// Clippy lints that must remain deny-level crash-safety gates.
const CRASH_SAFETY_LINTS: &[&str] = &[
    "arithmetic_side_effects",
    "expect_used",
    "indexing_slicing",
    "out_of_bounds_indexing",
    "panic",
    "panic_in_result_fn",
    "panicking_overflow_checks",
    "unwrap_used",
];

/// Extracts the `[workspace.lints.clippy]` section from a Cargo manifest.
///
/// Returns the section text without trailing whitespace. Any content after a
/// following TOML table header is excluded.
///
/// # Errors
///
/// Returns an error when the clippy table is missing.
pub fn extract_clippy_table(content: &str) -> Result<String, String> {
    let marker = "[workspace.lints.clippy]";
    let mut found = false;
    let mut lines: Vec<String> = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == marker {
            found = true;
            lines.push(line.to_owned());
            continue;
        }
        if found && trimmed.starts_with('[') && trimmed.ends_with(']') {
            break;
        }
        if found {
            lines.push(line.to_owned());
        }
    }
    if !found {
        return Err("Cargo.toml is missing the [workspace.lints.clippy] table".to_owned());
    }
    Ok(lines.join("\n").trim_end().to_owned())
}

/// Verifies that a clippy table and canonical baseline match verbatim.
///
/// # Errors
///
/// Returns an error when the normalized texts differ.
pub fn verify_table_matches(cargo: &str, baseline: &str) -> Result<(), String> {
    let table = extract_clippy_table(cargo)?;
    let canonical = baseline.trim_end();
    if table != canonical {
        return Err(
            "Cargo.toml [workspace.lints.clippy] table differs from docs/lints/clippy-baseline.toml"
                .to_owned(),
        );
    }
    Ok(())
}

/// Verifies that a crate manifest inherits the workspace lints.
///
/// # Errors
///
/// Returns an error when `[lints] workspace = true` is missing.
pub fn verify_crate_manifest(content: &str) -> Result<(), String> {
    let mut in_lints = false;
    let mut inherited = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_lints = trimmed == "[lints]";
            continue;
        }
        if in_lints
            && !trimmed.starts_with('#')
            && trimmed.starts_with("workspace")
            && let Some((_, value)) = trimmed.split_once('=')
            && value.trim() == "true"
        {
            inherited = true;
        }
    }
    if inherited {
        Ok(())
    } else {
        Err("crate Cargo.toml is missing [lints] workspace = true".to_owned())
    }
}

/// Verifies that crash-safety lints are deny-level in a clippy table.
///
/// # Errors
///
/// Returns an error when a required lint is missing or not set to deny/forbid.
pub fn verify_crash_safety(table: &str) -> Result<(), String> {
    let mut missing: Vec<String> = Vec::new();
    for required in CRASH_SAFETY_LINTS {
        let mut level: Option<String> = None;
        for line in table.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') {
                continue;
            }
            if let Some((key, value)) = trimmed.split_once('=')
                && key.trim() == *required
            {
                level = Some(value.trim().trim_matches('"').to_owned());
            }
        }
        match level {
            Some(actual) if actual == "deny" || actual == "forbid" => {}
            Some(actual) => {
                missing.push(format!("{required} must be deny-level, found '{actual}'"));
            }
            None => missing.push(format!("{required} is missing from the clippy table")),
        }
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "crash-safety lint gate failed: {}",
            missing.join("; ")
        ))
    }
}

/// Checks the workspace Cargo.toml, baseline and every member Cargo.toml.
///
/// # Errors
///
/// Returns an error when files cannot be read or any check fails.
pub fn check_workspace(root: &Path) -> Result<usize, DynError> {
    let root_cargo = read_text(&root.join("Cargo.toml"))?;
    let baseline = read_text(&root.join("docs/lints/clippy-baseline.toml"))?;
    verify_table_matches(&root_cargo, &baseline)?;
    let table = extract_clippy_table(&root_cargo)?;
    verify_crash_safety(&table)?;
    let root_manifest = root.join("Cargo.toml");
    let files = walk_files(root, &[".git", "target", "node_modules", "dist", ".astro"])?;
    let mut crates = 0usize;
    for path in files {
        if path == root_manifest {
            continue;
        }
        if path.file_name().map(|name| name.to_string_lossy()) != Some("Cargo.toml".into()) {
            continue;
        }
        let display = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        let content = read_text(&path)?;
        verify_crate_manifest(&content).map_err(|message| format!("{display}: {message}"))?;
        crates = crates.saturating_add(1);
    }
    Ok(crates)
}

/// Runs the lint synchronization checks over the workspace.
///
/// # Errors
///
/// Returns an error when files cannot be read or any check fails.
pub fn run(root: &Path) -> Result<(), DynError> {
    let crates = check_workspace(root)?;
    out(&format!(
        "lint-sync: ok (canonical clippy table, crash-safety lints, {crates} member manifests)"
    ))?;
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::extract_clippy_table;
    use super::{
        check_workspace, verify_crash_safety, verify_crate_manifest, verify_table_matches,
    };
    use crate::util::test_support::TempDir;

    /// Builds a minimal complete clippy table for fixtures.
    fn fixture_table() -> String {
        let mut table = String::from("[workspace.lints.clippy]\n");
        for lint in [
            "arithmetic_side_effects",
            "expect_used",
            "indexing_slicing",
            "out_of_bounds_indexing",
            "panic",
            "panic_in_result_fn",
            "panicking_overflow_checks",
            "unwrap_used",
        ] {
            table.push_str(lint);
            table.push_str(" = \"deny\"\n");
        }
        table
    }

    /// The clippy table extraction stops at the next TOML table header.
    #[test]
    fn extracts_table_section() {
        let manifest = format!(
            "{}\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n",
            fixture_table()
        );
        let extracted = extract_clippy_table(&manifest);
        assert_eq!(
            extracted,
            Ok(fixture_table().trim_end().to_owned()),
            "extracted table must match fixture"
        );
    }

    /// A mismatched clippy table fails while an identical table passes.
    #[test]
    fn verifies_table_verbatim() {
        let table = fixture_table();
        assert!(
            verify_table_matches(&table, &table).is_ok(),
            "identical table must pass"
        );
        let drift = table.replace("panic = \"deny\"", "panic = \"warn\"");
        let result = verify_table_matches(&drift, &table);
        assert!(result.is_err(), "drifted table must fail");
    }

    /// Crash-safety lints must be deny-level.
    #[test]
    fn checks_crash_safety_lints() {
        let table = fixture_table();
        assert!(
            verify_crash_safety(&table).is_ok(),
            "complete deny table must pass"
        );
        let weakened = table.replace("unwrap_used = \"deny\"", "unwrap_used = \"allow\"");
        let result = verify_crash_safety(&weakened);
        assert!(result.is_err(), "allow-level unwrap_used must fail");
    }

    /// Crate manifests must inherit workspace lints.
    #[test]
    fn checks_crate_lints_inheritance() {
        let good = "[package]\nname = \"x\"\n\n[lints]\nworkspace = true\n";
        assert!(
            verify_crate_manifest(good).is_ok(),
            "valid manifest must pass"
        );
        let bad = "[package]\nname = \"x\"\n";
        assert!(
            verify_crate_manifest(bad).is_err(),
            "missing lints must fail"
        );
    }

    /// End-to-end fixture workspace check passes and detects a missing crate lint setting.
    #[test]
    fn workspace_fixture_flow() -> Result<(), super::DynError> {
        let temp = TempDir::new("lint-sync")?;
        let table = fixture_table();
        temp.write("Cargo.toml", &table)?;
        temp.write("docs/lints/clippy-baseline.toml", &table)?;
        temp.write(
            "libs/sample/Cargo.toml",
            "[package]\nname = \"sample\"\n\n[lints]\nworkspace = true\n",
        )?;
        let count = check_workspace(temp.path())?;
        assert_eq!(count, 1, "one member manifest must be checked");
        temp.write("libs/sample/Cargo.toml", "[package]\nname = \"sample\"\n")?;
        let result = check_workspace(temp.path());
        assert!(result.is_err(), "member without workspace lints must fail");
        temp.cleanup()?;
        Ok(())
    }
}
