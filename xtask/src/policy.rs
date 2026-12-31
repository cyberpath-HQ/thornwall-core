// SPDX-License-Identifier: Apache-2.0

//! Policy scanner for forbidden cfg feature switches and unsafe code.

use crate::util::{DynError, out, read_text, walk_files};
use std::path::Path;

/// Result of scanning a source tree for policy violations.
pub struct PolicyReport {
    /// Number of Rust source files inspected.
    files_scanned: usize,
    /// Human-readable policy violations with file and line context.
    violations: Vec<String>,
}

/// Removes comments and string/char literal bodies while preserving newlines.
///
/// The scanner keeps macro bodies, so attributes generated inside `macro_rules!`
/// definitions remain visible. Test fixtures embedded as string literals in
/// other source files are ignored.
fn sanitize_source(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut iter = source.chars().peekable();
    while let Some(ch) = iter.next() {
        match ch {
            '/' => {
                if iter.peek() == Some(&'/') {
                    out.push(' ');
                    for next in iter.by_ref() {
                        if next == '\n' {
                            out.push('\n');
                            break;
                        }
                        out.push(' ');
                    }
                } else if iter.peek() == Some(&'*') {
                    out.push(' ');
                    let mut previous = ' ';
                    let mut depth = 1usize;
                    for next in iter.by_ref() {
                        if next == '\n' {
                            out.push('\n');
                        } else {
                            out.push(' ');
                        }
                        if next == '/' && previous == '*' {
                            depth = depth.saturating_sub(1);
                            if depth == 0 {
                                break;
                            }
                        } else if next == '*' && previous == '/' {
                            depth = depth.saturating_add(1);
                        }
                        previous = next;
                    }
                } else {
                    out.push('/');
                }
            }
            '"' => {
                out.push(' ');
                let mut escaped = false;
                for next in iter.by_ref() {
                    if next == '\n' {
                        out.push('\n');
                        escaped = false;
                        continue;
                    }
                    out.push(' ');
                    if escaped {
                        escaped = false;
                    } else if next == '\\' {
                        escaped = true;
                    } else if next == '"' {
                        break;
                    }
                }
            }
            '\'' => {
                let lookahead: Vec<char> = iter.clone().take(6).collect();
                let first = lookahead.first().copied();
                let second = lookahead.get(1).copied();
                let is_char_literal = first == Some('\\') || second == Some('\'');
                if is_char_literal {
                    out.push(' ');
                    let mut escaped = false;
                    for next in iter.by_ref() {
                        out.push(if next == '\n' { '\n' } else { ' ' });
                        if escaped {
                            escaped = false;
                        } else if next == '\\' {
                            escaped = true;
                        } else if next == '\'' {
                            break;
                        }
                    }
                } else {
                    out.push('\'');
                }
            }
            _ => out.push(ch),
        }
    }
    out
}

/// Tokenizes an identifier-like word check for ASCII identifier characters.
fn contains_word(line: &str, word: &str) -> bool {
    line.split(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
        .any(|token| token == word)
}

/// Returns whether a path belongs to an approved `sys-*` crate.
fn is_sys_crate(path: &Path) -> bool {
    path.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        name.starts_with("sys-") || name.ends_with("-sys") || name.contains("-sys-")
    })
}

/// Scans one Rust source file for policy violations.
#[must_use]
pub fn scan_source(relative: &Path, source: &str) -> Vec<String> {
    let display = relative.to_string_lossy();
    let sanitized = sanitize_source(source);
    let lines: Vec<&str> = sanitized.lines().collect();
    let original_lines: Vec<&str> = source.lines().collect();
    let sys_crate = is_sys_crate(relative);
    let mut violations = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let line_number = index.saturating_add(1);
        let has_cfg = contains_word(line, "cfg") || contains_word(line, "cfg_attr");
        if has_cfg {
            let mut forbidden_feature = false;
            for candidate in lines.iter().skip(index).take(5) {
                if contains_word(candidate, "feature") {
                    forbidden_feature = true;
                    break;
                }
            }
            if forbidden_feature {
                violations.push(format!(
                    "{display}:{line_number}: forbidden cfg feature attribute; only OS and architecture cfg patterns are allowed"
                ));
            }
        }
        if contains_word(line, "unsafe") {
            if !sys_crate {
                violations.push(format!(
                    "{display}:{line_number}: unsafe code is forbidden outside approved sys-* crates"
                ));
            } else {
                let start = index.saturating_sub(4);
                let has_safety = original_lines
                    .iter()
                    .skip(start)
                    .take(5)
                    .any(|candidate| candidate.contains("SAFETY:"));
                if !has_safety {
                    violations.push(format!(
                        "{display}:{line_number}: unsafe block in sys crate requires a SAFETY comment"
                    ));
                }
            }
        }
    }
    violations
}

/// Scans every Rust source file and feature declaration in a workspace tree.
///
/// # Errors
///
/// Returns an error when files cannot be read.
pub fn check_workspace(root: &Path) -> Result<PolicyReport, DynError> {
    let files = walk_files(root, &[".git", "target", "node_modules", "dist", ".astro"])?;
    let mut files_scanned = 0usize;
    let mut violations = Vec::new();
    for path in files {
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let file_name = relative
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if file_name == "Cargo.toml" {
            let manifest = read_text(&path)?;
            if has_feature_table(&manifest) {
                violations.push(format!(
                    "{}: [features] declarations are forbidden by the feature policy",
                    relative.display()
                ));
            }
            continue;
        }
        if relative.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let source = read_text(&path)?;
        files_scanned = files_scanned.saturating_add(1);
        violations.extend(scan_source(relative, &source));
    }
    Ok(PolicyReport {
        files_scanned,
        violations,
    })
}

/// Returns whether a Cargo manifest contains a non-comment feature declaration.
fn has_feature_table(manifest: &str) -> bool {
    let mut in_features = false;
    let mut found = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_features = trimmed == "[features]";
            continue;
        }
        if in_features && !trimmed.is_empty() && !trimmed.starts_with('#') {
            found = true;
        }
    }
    found
}

/// Runs the policy scan and prints the result.
///
/// # Errors
///
/// Returns an error when files cannot be read or violations are present.
pub fn run(root: &Path) -> Result<(), DynError> {
    let report = check_workspace(root)?;
    if report.violations.is_empty() {
        out(&format!(
            "check-policy: ok ({} Rust files scanned)",
            report.files_scanned
        ))?;
        return Ok(());
    }
    for violation in &report.violations {
        out(violation)?;
    }
    Err(format!(
        "check-policy: {} violation(s) found",
        report.violations.len()
    )
    .into())
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    clippy::unnecessary_safety_comment,
    reason = "test functions use assertions to report failures and fixture text is data"
)]
mod tests {
    use super::{check_workspace, scan_source};
    use crate::util::test_support::TempDir;
    use std::path::Path;

    /// OS and architecture cfg attributes are accepted by the scanner.
    #[test]
    fn allows_os_cfg_patterns() {
        let source = "#[cfg(target_os = \"linux\")]\nfn platform() {}\n";
        let violations = scan_source(Path::new("agents/agent-sys-modern/src/lib.rs"), source);
        assert!(
            violations.is_empty(),
            "target_os cfg must be accepted: {violations:?}"
        );
    }

    /// Feature cfg attributes, including macro-generated ones, are rejected.
    #[test]
    fn rejects_feature_cfg_attributes() {
        let direct = "#[cfg(feature = \"ee\")]\nfn gated() {}\n";
        let violations = scan_source(Path::new("libs/core-types/src/lib.rs"), direct);
        assert!(!violations.is_empty(), "ee feature cfg must be rejected");
        let macro_generated =
            "macro_rules! m { () => { #[cfg(feature = \"mod_x\")] fn x() {} } }\n";
        let violations = scan_source(Path::new("libs/core-types/src/lib.rs"), macro_generated);
        assert!(
            !violations.is_empty(),
            "macro-generated mod_x feature cfg must be rejected"
        );
    }

    /// Unsafe code outside sys crates fails, while sys crates require SAFETY comments.
    #[test]
    fn checks_unsafe_policy() {
        let unsafe_source = "fn raw() { unsafe { } }\n";
        let violations = scan_source(Path::new("libs/core-types/src/lib.rs"), unsafe_source);
        assert!(!violations.is_empty(), "unsafe outside sys crate must fail");
        let sys_source = "// SAFETY: fixture\nfn raw() { unsafe { } }\n";
        let violations = scan_source(Path::new("agents/agent-sys-modern/src/lib.rs"), sys_source);
        assert!(violations.is_empty(), "documented sys unsafe must pass");
        let undocumented = "fn raw() { unsafe { } }\n";
        let violations = scan_source(
            Path::new("agents/agent-sys-modern/src/lib.rs"),
            undocumented,
        );
        assert!(
            !violations.is_empty(),
            "undocumented sys unsafe must be rejected"
        );
    }

    /// Workspace fixture scanning catches a policy violation file.
    #[test]
    fn workspace_fixture_flow() -> Result<(), super::DynError> {
        let temp = TempDir::new("policy")?;
        temp.write(
            "libs/sample/src/lib.rs",
            "// SAFETY mentions are comments\npub fn ok() {}\n",
        )?;
        let report = check_workspace(temp.path())?;
        assert!(
            report.violations.is_empty(),
            "clean fixture must pass policy scan"
        );
        temp.write(
            "libs/sample/src/bad.rs",
            "#[cfg(feature = \"ee\")]\nfn bad() {}\n",
        )?;
        let report = check_workspace(temp.path())?;
        assert!(
            !report.violations.is_empty(),
            "feature fixture must be reported"
        );
        assert_eq!(
            report.files_scanned, 2,
            "fixture should scan two Rust source files"
        );
        temp.cleanup()?;
        Ok(())
    }
}
