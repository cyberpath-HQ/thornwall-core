// SPDX-License-Identifier: Apache-2.0

//! Unicode dash lint over workspace text files.

use crate::util::{DynError, out, walk_files};
use std::fs;
use std::path::Path;

/// Returns whether a character is a forbidden Unicode dash.
///
/// ASCII hyphen-minus (`U+002D`) is the only dash allowed by the project.
#[must_use]
pub const fn is_forbidden_dash(ch: char) -> bool {
    matches!(
        ch,
        '\u{058A}' | '\u{05BE}' | '\u{1400}' | '\u{1806}' | '\u{2010}'
            ..='\u{2015}'
                | '\u{2212}'
                | '\u{2E17}'
                | '\u{2E1A}'
                | '\u{2E3A}'
                | '\u{2E3B}'
                | '\u{2E40}'
                | '\u{2E5D}'
                | '\u{301C}'
                | '\u{3030}'
                | '\u{30A0}'
                | '\u{FE31}'
                | '\u{FE32}'
                | '\u{FE58}'
                | '\u{FE63}'
                | '\u{FF0D}'
    )
}

/// Finds the first forbidden dash in a text string.
///
/// Returns a tuple of one-based line and column numbers together with the
/// offending character.
#[cfg(test)]
#[must_use]
pub fn find_dash(content: &str) -> Option<(usize, usize, char)> {
    for (line_index, line) in content.lines().enumerate() {
        for (column_index, ch) in line.chars().enumerate() {
            if is_forbidden_dash(ch) {
                let line = line_index.saturating_add(1);
                let column = column_index.saturating_add(1);
                return Some((line, column, ch));
            }
        }
    }
    None
}

/// Scans one file and reports every forbidden dash occurrence.
///
/// Binary files containing NUL bytes are skipped.
///
/// # Errors
///
/// Returns an error when the file cannot be read.
pub fn scan_file(path: &Path, display: &str) -> Result<Vec<String>, DynError> {
    let bytes = fs::read(path)?;
    if bytes.contains(&0) {
        return Ok(Vec::new());
    }
    let content = String::from_utf8_lossy(&bytes);
    let mut violations = Vec::new();
    for (line_index, line) in content.lines().enumerate() {
        for (column_index, ch) in line.chars().enumerate() {
            if is_forbidden_dash(ch) {
                let line = line_index.saturating_add(1);
                let column = column_index.saturating_add(1);
                let code = ch as u32;
                violations.push(format!(
                    "{display}:{line}:{column}: forbidden Unicode dash U+{code:04X}"
                ));
            }
        }
    }
    Ok(violations)
}

/// Scans a directory tree and fails when any forbidden dash is found.
///
/// # Errors
///
/// Returns an error when files cannot be read or violations are present.
pub fn run(root: &Path) -> Result<(), DynError> {
    let files = walk_files(root, &[".git", "target", "node_modules", "dist", ".astro"])?;
    let mut violations = Vec::new();
    let mut scanned = 0usize;
    for path in files {
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let display = relative.to_string_lossy();
        let found = scan_file(&path, &display)?;
        scanned = scanned.saturating_add(1);
        violations.extend(found);
    }
    if violations.is_empty() {
        out(&format!("lint-dash: ok ({scanned} files scanned)"))?;
        return Ok(());
    }
    for violation in &violations {
        out(violation)?;
    }
    Err(format!("lint-dash: {} violation(s) found", violations.len()).into())
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::{find_dash, is_forbidden_dash, run};
    use crate::util::test_support::TempDir;

    /// Unicode dash code points are forbidden while ASCII hyphen-minus is allowed.
    #[test]
    fn dash_classification() {
        assert!(is_forbidden_dash('\u{2013}'), "en dash must be forbidden");
        assert!(is_forbidden_dash('\u{2014}'), "em dash must be forbidden");
        assert!(
            is_forbidden_dash('\u{2212}'),
            "minus sign must be forbidden"
        );
        assert!(
            !is_forbidden_dash('-'),
            "ASCII hyphen-minus must be allowed"
        );
    }

    /// Scanning a fixture string reports the offending line and column.
    #[test]
    fn find_dash_reports_position() {
        let fixture = format!("first line\nbad {} dash\n", '\u{2014}');
        let found = find_dash(&fixture);
        assert_eq!(found, Some((2, 5, '\u{2014}')), "dash location must match");
    }

    /// A fixture tree containing an em dash fails the lint while a clean tree passes.
    #[test]
    fn run_detects_fixture_violation() -> Result<(), super::DynError> {
        let temp = TempDir::new("dash")?;
        temp.write("clean.txt", "only ascii - hyphens\n")?;
        run(temp.path())?;
        let dirty = format!("bad {}\n", '\u{2014}');
        temp.write("bad.txt", &dirty)?;
        let result = run(temp.path());
        assert!(result.is_err(), "em dash fixture must fail the lint");
        temp.cleanup()?;
        Ok(())
    }
}
