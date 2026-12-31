// SPDX-License-Identifier: Apache-2.0

//! SPDX header and license matrix validation.

use crate::util::{DynError, out, read_text, walk_files};
use std::path::Path;

/// Returns the license expected for a workspace-relative path.
///
/// The mapping follows `LICENSE-MATRIX.md`: Apache-2.0 for `libs/`, `agents/`,
/// `connectors/`, `plugins/` and `utilities/`; Elastic-2.0 (ELv2) for
/// `modules/`, `server/` and `web-ui/`. Developer tooling in `xtask/` and
/// `scripts/` is Apache-2.0.
#[must_use]
pub fn expected_license(relative: &Path) -> Option<&'static str> {
    let first = relative.components().next()?;
    let name = first.as_os_str().to_string_lossy();
    match name.as_ref() {
        "libs" | "agents" | "connectors" | "plugins" | "utilities" | "xtask" | "scripts" => {
            Some("Apache-2.0")
        }
        "modules" | "server" | "web-ui" => Some("Elastic-2.0"),
        _ => None,
    }
}

/// Returns whether a file is a checked source manifest or source file.
#[must_use]
fn is_checked_file(relative: &Path) -> bool {
    let file_name = relative
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if file_name == "Cargo.toml" || file_name == "package.json" {
        return true;
    }
    if relative.starts_with("scripts") {
        return true;
    }
    matches!(
        relative.extension().and_then(|ext| ext.to_str()),
        Some("rs" | "ts" | "tsx" | "js" | "css" | "html")
    )
}

/// Extracts the license field from a Cargo manifest string.
#[must_use]
fn cargo_license(content: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("license") {
            let rest = rest.trim_start();
            if let Some(value) = rest.strip_prefix('=') {
                return Some(value.trim().trim_matches('"').to_owned());
            }
        }
    }
    None
}

/// Extracts the license field from a package.json string.
#[must_use]
fn package_json_license(content: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("\"license\"") {
            let rest = rest.trim_start();
            if let Some(value) = rest.strip_prefix(':') {
                let value = value.trim().trim_end_matches(',');
                return Some(value.trim_matches('"').to_owned());
            }
        }
    }
    None
}

/// Checks the SPDX header of one source file.
#[must_use]
fn has_spdx_header(content: &str, expected: &str) -> bool {
    let needle = format!("SPDX-License-Identifier: {expected}");
    content.lines().take(5).any(|line| line.contains(&needle))
}

/// Validates all checked files below a workspace root.
///
/// # Errors
///
/// Returns an error when files cannot be read.
pub fn check_workspace(root: &Path) -> Result<Result<usize, Vec<String>>, DynError> {
    let files = walk_files(root, &[".git", "target", "node_modules", "dist", ".astro"])?;
    let mut checked = 0usize;
    let mut violations = Vec::new();
    for path in files {
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let Some(expected) = expected_license(relative) else {
            continue;
        };
        if !is_checked_file(relative) {
            continue;
        }
        let content = read_text(&path)?;
        let display = relative.to_string_lossy();
        checked = checked.saturating_add(1);
        let file_name = relative
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if file_name == "Cargo.toml" {
            match cargo_license(&content) {
                Some(actual) if actual == expected => {}
                Some(actual) => violations.push(format!(
                    "{display}: Cargo.toml license '{actual}' does not match '{expected}'"
                )),
                None => violations.push(format!(
                    "{display}: Cargo.toml is missing license = \"{expected}\""
                )),
            }
            continue;
        }
        if file_name == "package.json" {
            match package_json_license(&content) {
                Some(actual) if actual == expected => {}
                Some(actual) => violations.push(format!(
                    "{display}: package.json license '{actual}' does not match '{expected}'"
                )),
                None => violations.push(format!(
                    "{display}: package.json is missing \"license\": \"{expected}\""
                )),
            }
            continue;
        }
        if !has_spdx_header(&content, expected) {
            violations.push(format!(
                "{display}: missing SPDX-License-Identifier: {expected} header"
            ));
        }
    }
    if violations.is_empty() {
        Ok(Ok(checked))
    } else {
        Ok(Err(violations))
    }
}

/// Runs the license matrix check over the workspace.
///
/// # Errors
///
/// Returns an error when files cannot be read or violations are present.
pub fn run(root: &Path) -> Result<(), DynError> {
    match check_workspace(root)? {
        Ok(checked) => {
            out(&format!("license-check: ok ({checked} files checked)"))?;
            Ok(())
        }
        Err(violations) => {
            for violation in &violations {
                out(violation)?;
            }
            Err(format!("license-check: {} violation(s) found", violations.len()).into())
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::{check_workspace, expected_license};
    use crate::util::test_support::TempDir;
    use std::path::Path;

    /// The license matrix resolves representative repository paths.
    #[test]
    fn license_matrix_paths() {
        assert_eq!(
            expected_license(Path::new("libs/core-types/Cargo.toml")),
            Some("Apache-2.0"),
            "libs must be Apache-2.0"
        );
        assert_eq!(
            expected_license(Path::new("server/node/src/lib.rs")),
            Some("Elastic-2.0"),
            "server must be Elastic-2.0"
        );
        assert_eq!(
            expected_license(Path::new("web-ui/src/main.tsx")),
            Some("Elastic-2.0"),
            "web-ui must be Elastic-2.0"
        );
    }

    /// A missing or mismatched SPDX header fails the license check fixture.
    #[test]
    fn detects_header_violations() -> Result<(), super::DynError> {
        let temp = TempDir::new("license")?;
        temp.write(
            "libs/sample/Cargo.toml",
            "[package]\nname = \"sample\"\nlicense = \"Apache-2.0\"\n",
        )?;
        temp.write(
            "libs/sample/src/lib.rs",
            "// SPDX-License-Identifier: Apache-2.0\n\npub fn ok() {}\n",
        )?;
        let clean = check_workspace(temp.path())?;
        assert!(clean.is_ok(), "clean fixture must pass license check");
        temp.write(
            "libs/sample/src/bad.rs",
            "// SPDX-License-Identifier: Elastic-2.0\n",
        )?;
        let dirty = check_workspace(temp.path())?;
        assert!(dirty.is_err(), "mismatched header fixture must fail");
        temp.cleanup()?;
        Ok(())
    }
}
