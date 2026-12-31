// SPDX-License-Identifier: Apache-2.0

//! Release-line branch name validation.

use crate::util::{DynError, out};
use std::process::Command;

/// Validates a release-line branch name.
///
/// Accepted forms are `alpha-<major>.x`, `beta-<major>.x` and `<major>.x`
/// where `<major>` is a decimal major version without minor or patch parts.
/// `main` and `master` are always rejected.
///
/// # Errors
///
/// Returns a descriptive error when the name does not match an accepted form.
pub fn validate_branch_name(name: &str) -> Result<(), String> {
    if name == "main" || name == "master" {
        return Err(format!(
            "branch '{name}' is forbidden: use alpha-<major>.x, beta-<major>.x or <major>.x"
        ));
    }
    let candidate = name
        .strip_prefix("alpha-")
        .or_else(|| name.strip_prefix("beta-"))
        .unwrap_or(name);
    let Some(major) = candidate.strip_suffix(".x") else {
        return Err(format!(
            "branch '{name}' must match alpha-<major>.x, beta-<major>.x or <major>.x"
        ));
    };
    if major.contains('.') {
        return Err(format!(
            "branch '{name}' must not contain minor or patch components"
        ));
    }
    if major.is_empty() || !major.chars().all(|ch| ch.is_ascii_digit()) {
        return Err(format!(
            "branch '{name}' must contain a numeric major version"
        ));
    }
    if major.len() > 1 && major.starts_with('0') {
        return Err(format!(
            "branch '{name}' must not use a leading zero in the major version"
        ));
    }
    Ok(())
}

/// Resolves the branch name from the environment or the local git checkout.
///
/// `GITHUB_HEAD_REF` and `GITHUB_REF_NAME` are preferred when present so the
/// check also works on CI detached checkouts.
///
/// # Errors
///
/// Returns an error when the git command cannot be executed or fails.
pub fn detect_branch() -> Result<String, DynError> {
    for key in ["GITHUB_HEAD_REF", "GITHUB_REF_NAME"] {
        if let Ok(value) = std::env::var(key) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_owned());
            }
        }
    }
    let output = Command::new("git")
        .args(["branch", "--show-current"])
        .output()?;
    if !output.status.success() {
        return Err("git branch --show-current failed".into());
    }
    let branch = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if branch.is_empty() {
        return Err("detached HEAD: provide --branch for branch-check".into());
    }
    Ok(branch)
}

/// Runs the branch validation and prints the result.
///
/// # Errors
///
/// Returns an error when the branch name is invalid or cannot be detected.
pub fn run(branch: Option<&str>) -> Result<(), DynError> {
    let name = match branch {
        Some(value) => value.to_owned(),
        None => detect_branch()?,
    };
    validate_branch_name(&name)?;
    out(&format!("branch-check: ok ({name})"))?;
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::validate_branch_name;

    /// Valid alpha, beta and production release-line branches are accepted.
    #[test]
    fn accepts_valid_branches() {
        for name in [
            "alpha-0.x",
            "alpha-2.x",
            "beta-0.x",
            "beta-3.x",
            "1.x",
            "2.x",
        ] {
            assert!(
                validate_branch_name(name).is_ok(),
                "branch {name} must be accepted"
            );
        }
    }

    /// Branches with minor or patch parts and forbidden default names are rejected.
    #[test]
    fn rejects_invalid_branches() {
        for name in [
            "main",
            "master",
            "alpha-0.1.x",
            "alpha-0.1.0",
            "beta-0.2.1",
            "alpha-x.x",
            "feature/test",
            "0.1.x",
            "",
        ] {
            assert!(
                validate_branch_name(name).is_err(),
                "branch {name} must be rejected"
            );
        }
    }
}
