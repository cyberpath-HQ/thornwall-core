// SPDX-License-Identifier: Apache-2.0

//! Bump-only SemVer manifest, changelog and pre-release tag tooling.

use crate::util::{DynError, out, read_text, write_text};
use std::path::Path;
use std::process::Command;

/// Classification of a version change following bump-only SemVer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BumpClass {
    /// Fix or patch change: third counter increments by one.
    Fix,
    /// Feature change: second counter increments by one, third stays unchanged.
    Feature,
    /// Breaking or major change: first counter increments by one, others stay unchanged.
    Major,
}

impl BumpClass {
    /// Parses a CLI classification token.
    ///
    /// # Errors
    ///
    /// Returns an error when the token is not `fix`, `feature` or `major`.
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "fix" => Ok(Self::Fix),
            "feature" => Ok(Self::Feature),
            "major" => Ok(Self::Major),
            other => Err(format!(
                "unknown bump classification '{other}': expected fix, feature or major"
            )),
        }
    }

    /// Returns the canonical lowercase label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fix => "fix",
            Self::Feature => "feature",
            Self::Major => "major",
        }
    }
}

/// One release component entry from `release/versions.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// Stable component identifier.
    id: String,
    /// Crate or package path relative to the repository root.
    path: String,
    /// Release component kind.
    kind: String,
    /// Current bump-only SemVer version string.
    version: String,
    /// Changelog path relative to the repository root.
    changelog: String,
    /// Pre-release tag prefix (`alpha` or `beta`).
    tag_prefix: String,
}

/// Builder holding partially parsed component fields.
#[derive(Default)]
struct ComponentBuilder {
    /// Component identifier field.
    id: Option<String>,
    /// Component path field.
    path: Option<String>,
    /// Component kind field.
    kind: Option<String>,
    /// Component version field.
    version: Option<String>,
    /// Component changelog field.
    changelog: Option<String>,
    /// Component tag prefix field.
    tag_prefix: Option<String>,
}

impl ComponentBuilder {
    /// Applies a parsed key/value pair to the builder.
    fn set(&mut self, key: &str, value: String) -> Result<(), String> {
        match key {
            "id" => self.id = Some(value),
            "path" => self.path = Some(value),
            "kind" => self.kind = Some(value),
            "version" => self.version = Some(value),
            "changelog" => self.changelog = Some(value),
            "tag_prefix" => self.tag_prefix = Some(value),
            other => return Err(format!("unknown component key '{other}'")),
        }
        Ok(())
    }

    /// Finalizes the builder into a validated component.
    fn finish(self) -> Result<Component, String> {
        let id = self
            .id
            .ok_or_else(|| "component entry is missing id".to_owned())?;
        let path = self
            .path
            .ok_or_else(|| format!("component '{id}' is missing path"))?;
        let kind = self
            .kind
            .ok_or_else(|| format!("component '{id}' is missing kind"))?;
        let version = self
            .version
            .ok_or_else(|| format!("component '{id}' is missing version"))?;
        let changelog = self
            .changelog
            .ok_or_else(|| format!("component '{id}' is missing changelog"))?;
        let tag_prefix = self
            .tag_prefix
            .ok_or_else(|| format!("component '{id}' is missing tag_prefix"))?;
        Ok(Component {
            id,
            path,
            kind,
            version,
            changelog,
            tag_prefix,
        })
    }
}

/// Parses a quoted string field from a manifest line.
fn parse_string_field(line: &str, key: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.starts_with('#') {
        return None;
    }
    let rest = trimmed.strip_prefix(key)?.trim_start();
    let rest = rest.strip_prefix('=')?.trim();
    let value = rest.strip_prefix('"')?.strip_suffix('"')?;
    Some(value.to_owned())
}

/// Parses a SemVer major.minor.patch string.
///
/// # Errors
///
/// Returns an error when the version is not three decimal components.
pub fn parse_version(version: &str) -> Result<(u64, u64, u64), String> {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3 {
        return Err(format!(
            "version '{version}' must have MAJOR.MINOR.PATCH format"
        ));
    }
    let major = parts
        .first()
        .copied()
        .unwrap_or_default()
        .parse::<u64>()
        .map_err(|error| format!("version '{version}' has an invalid major component: {error}"))?;
    let minor = parts
        .get(1)
        .copied()
        .unwrap_or_default()
        .parse::<u64>()
        .map_err(|error| format!("version '{version}' has an invalid minor component: {error}"))?;
    let patch = parts
        .get(2)
        .copied()
        .unwrap_or_default()
        .parse::<u64>()
        .map_err(|error| format!("version '{version}' has an invalid patch component: {error}"))?;
    Ok((major, minor, patch))
}

/// Parses and validates `release/versions.toml` content.
///
/// # Errors
///
/// Returns an error on malformed entries, unknown kinds or duplicate ids.
pub fn parse_manifest(content: &str) -> Result<Vec<Component>, String> {
    let mut components: Vec<Component> = Vec::new();
    let mut current: Option<ComponentBuilder> = None;
    let mut in_generators = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed == "[[component]]" {
            if let Some(builder) = current.take() {
                components.push(builder.finish()?);
            }
            in_generators = false;
            current = Some(ComponentBuilder::default());
            continue;
        }
        if trimmed == "[generators]" {
            if let Some(builder) = current.take() {
                components.push(builder.finish()?);
            }
            in_generators = true;
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if let Some(builder) = current.take() {
                components.push(builder.finish()?);
            }
            in_generators = false;
            continue;
        }
        if in_generators {
            continue;
        }
        if let Some(builder) = current.as_mut() {
            let Some((key, value)) = trimmed.split_once('=') else {
                return Err(format!("malformed manifest line '{trimmed}'"));
            };
            let key = key.trim();
            let value = value.trim().trim_matches('"').to_owned();
            builder.set(key, value)?;
        }
    }
    if let Some(builder) = current {
        components.push(builder.finish()?);
    }
    if components.is_empty() {
        return Err("release/versions.toml has no component entries".to_owned());
    }
    let mut seen: Vec<String> = Vec::new();
    for component in &components {
        parse_version(&component.version)?;
        let allowed_kind = matches!(
            component.kind.as_str(),
            "server" | "agent" | "native-module" | "wasm-module" | "cli" | "library"
        );
        if !allowed_kind {
            return Err(format!(
                "component '{}' has unknown kind '{}'",
                component.id, component.kind
            ));
        }
        if component.tag_prefix != "alpha" && component.tag_prefix != "beta" {
            return Err(format!(
                "component '{}' has invalid tag_prefix '{}'",
                component.id, component.tag_prefix
            ));
        }
        if seen.contains(&component.id) {
            return Err(format!("duplicate component id '{}'", component.id));
        }
        seen.push(component.id.clone());
    }
    Ok(components)
}

/// Computes the next bump-only SemVer version.
///
/// Counters are strictly incremental and never reset or lowered.
///
/// # Errors
///
/// Returns an error when the input version is malformed or a counter overflows.
pub fn bump_version(version: &str, class: BumpClass) -> Result<String, String> {
    let (major, minor, patch) = parse_version(version)?;
    let (new_major, new_minor, new_patch) = match class {
        BumpClass::Fix => (
            major,
            minor,
            patch
                .checked_add(1)
                .ok_or("patch version counter overflow")?,
        ),
        BumpClass::Feature => (
            major,
            minor
                .checked_add(1)
                .ok_or("minor version counter overflow")?,
            patch,
        ),
        BumpClass::Major => (
            major
                .checked_add(1)
                .ok_or("major version counter overflow")?,
            minor,
            patch,
        ),
    };
    Ok(format!("{new_major}.{new_minor}.{new_patch}"))
}

/// Result of bumping one component inside the manifest text.
pub struct BumpOutcome {
    /// Updated manifest text.
    content: String,
    /// Version before the bump.
    old_version: String,
    /// Version after the bump.
    new_version: String,
}

/// Bumps one component version inside manifest content while preserving layout.
///
/// # Errors
///
/// Returns an error when the component is missing, duplicated or malformed.
pub fn bump_manifest_content(
    content: &str,
    component_id: &str,
    class: BumpClass,
) -> Result<BumpOutcome, String> {
    let mut lines: Vec<String> = content.split_inclusive('\n').map(str::to_owned).collect();
    let mut in_component = false;
    let mut matched = false;
    let mut found = false;
    let mut updated = false;
    let mut old_version = String::new();
    let mut new_version = String::new();
    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed == "[[component]]" {
            if matched && !updated {
                return Err(format!("component '{component_id}' has no version field"));
            }
            in_component = true;
            matched = false;
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if matched && !updated {
                return Err(format!("component '{component_id}' has no version field"));
            }
            in_component = false;
            matched = false;
            continue;
        }
        if !in_component {
            continue;
        }
        if let Some(value) = parse_string_field(trimmed, "id")
            && value == component_id
        {
            matched = true;
            found = true;
        }
        if matched && let Some(value) = parse_string_field(trimmed, "version") {
            if updated {
                return Err(format!(
                    "component '{component_id}' has duplicate version fields"
                ));
            }
            old_version = value;
            new_version = bump_version(&old_version, class)?;
            let newline = if line.ends_with('\n') { "\n" } else { "" };
            *line = format!("version = \"{new_version}\"{newline}");
            updated = true;
        }
    }
    if matched && !updated {
        return Err(format!("component '{component_id}' has no version field"));
    }
    if !found {
        return Err(format!("component '{component_id}' not found in manifest"));
    }
    let updated_content = lines.concat();
    parse_manifest(&updated_content)?;
    Ok(BumpOutcome {
        content: updated_content,
        old_version,
        new_version,
    })
}

/// Validates a version transition against bump-only SemVer rules.
///
/// Returns the classification (`fix`, `feature` or `major`) when exactly one
/// counter increments by one and the others remain unchanged.
///
/// # Errors
///
/// Returns an error when a counter decreases, resets or changes by a different rule.
pub fn validate_bump(old: &str, new: &str) -> Result<&'static str, String> {
    let (old_major, old_minor, old_patch) = parse_version(old)?;
    let (new_major, new_minor, new_patch) = parse_version(new)?;
    if new_major < old_major || new_minor < old_minor || new_patch < old_patch {
        return Err(format!(
            "version {new} lowers a counter relative to {old}; counters must never reset or decrease"
        ));
    }
    let major_inc = old_major
        .checked_add(1)
        .is_some_and(|value| value == new_major);
    let minor_inc = old_minor
        .checked_add(1)
        .is_some_and(|value| value == new_minor);
    let patch_inc = old_patch
        .checked_add(1)
        .is_some_and(|value| value == new_patch);
    if major_inc && new_minor == old_minor && new_patch == old_patch {
        return Ok("major");
    }
    if minor_inc && new_major == old_major && new_patch == old_patch {
        return Ok("feature");
    }
    if patch_inc && new_major == old_major && new_minor == old_minor {
        return Ok("fix");
    }
    Err(format!(
        "version change from {old} to {new} does not follow bump-only SemVer rules"
    ))
}

/// Appends a machine-parseable changelog entry with a benchmark table placeholder.
///
/// # Errors
///
/// Returns an error when the changelog does not start with the expected header.
pub fn append_changelog_entry(
    content: &str,
    component_id: &str,
    new_version: &str,
    class: BumpClass,
    note: &str,
) -> Result<String, String> {
    if !content.starts_with("# Changelog") {
        return Err("CHANGELOG.md must start with '# Changelog'".to_owned());
    }
    let entry = format!(
        "## [{component_id} {new_version}] - {}\n\n- {note}\n\n### Benchmarks\n\n| Benchmark id | Environment class | Baseline | New result | Delta percent | Pass or fail | Report |\n| --- | --- | --- | --- | --- | --- | --- |\n| none | bootstrap skeleton has no benchmarked paths yet | n/a | n/a | n/a | n/a | docs/benchmarks/README.md |\n",
        class.as_str()
    );
    let mut updated = content.trim_end().to_owned();
    updated.push_str("\n\n");
    updated.push_str(&entry);
    Ok(updated)
}

/// Returns whether a changelog contains an entry for a component version.
#[must_use]
pub fn changelog_has_entry(changelog: &str, component_id: &str, version: &str) -> bool {
    let marker = format!("## [{component_id} {version}]");
    changelog
        .lines()
        .any(|line| line.trim().starts_with(&marker))
}

/// Validates a manifest transition and its changelog entries.
///
/// # Errors
///
/// Returns an error when a component is removed or added, a version decreases
/// or is not a valid bump, or a changelog entry is missing.
pub fn check_bump_transition(
    old_content: &str,
    new_content: &str,
    changelog: &str,
) -> Result<Vec<String>, String> {
    let old_components = parse_manifest(old_content)?;
    let new_components = parse_manifest(new_content)?;
    let mut changes: Vec<String> = Vec::new();
    for new_component in &new_components {
        let Some(old_component) = old_components
            .iter()
            .find(|candidate| candidate.id == new_component.id)
        else {
            return Err(format!(
                "component '{}' was added; add a recorded work package entry first",
                new_component.id
            ));
        };
        if old_component.version == new_component.version {
            continue;
        }
        let class = validate_bump(&old_component.version, &new_component.version)?;
        if !changelog_has_entry(changelog, &new_component.id, &new_component.version) {
            return Err(format!(
                "missing changelog entry '## [{} {}]' for version bump",
                new_component.id, new_component.version
            ));
        }
        changes.push(format!(
            "{}: {} -> {} ({class})",
            new_component.id, old_component.version, new_component.version
        ));
    }
    for old_component in &old_components {
        if !new_components
            .iter()
            .any(|candidate| candidate.id == old_component.id)
        {
            return Err(format!(
                "component '{}' was removed from release/versions.toml",
                old_component.id
            ));
        }
    }
    Ok(changes)
}

/// Rewrites every `tag_prefix = "alpha"` entry to `beta` without changing versions.
///
/// # Errors
///
/// Returns an error when the manifest is malformed or versions change.
pub fn promote_beta_content(content: &str) -> Result<String, String> {
    let before = parse_manifest(content)?;
    let mut lines: Vec<String> = content.split_inclusive('\n').map(str::to_owned).collect();
    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with("tag_prefix")
            && parse_string_field(trimmed, "tag_prefix").as_deref() == Some("alpha")
        {
            let newline = if line.ends_with('\n') { "\n" } else { "" };
            *line = format!("tag_prefix = \"beta\"{newline}");
        }
    }
    let updated = lines.concat();
    let after = parse_manifest(&updated)?;
    if before.len() != after.len() {
        return Err("promote-beta must not change component count".to_owned());
    }
    for old_component in &before {
        let Some(new_component) = after
            .iter()
            .find(|candidate| candidate.id == old_component.id)
        else {
            return Err(format!(
                "promote-beta lost component '{}'",
                old_component.id
            ));
        };
        if old_component.version != new_component.version {
            return Err(format!(
                "promote-beta must not change version of '{}'",
                old_component.id
            ));
        }
    }
    Ok(updated)
}

/// Returns the alpha pre-release tag for a component.
///
/// # Errors
///
/// Returns an error when the manifest is malformed or the component is missing.
pub fn alpha_tag_for_component(content: &str, component_id: &str) -> Result<String, String> {
    let components = parse_manifest(content)?;
    let component = components
        .iter()
        .find(|candidate| candidate.id == component_id)
        .ok_or_else(|| format!("component '{component_id}' not found in manifest"))?;
    Ok(format!("alpha-{}", component.version))
}

/// Runs the `bump` command, updating the manifest and changelog files.
///
/// # Errors
///
/// Returns an error on invalid arguments, missing files or malformed content.
pub fn run_bump(
    root: &Path,
    component_id: &str,
    class: BumpClass,
    note: &str,
) -> Result<(), DynError> {
    let manifest_path = root.join("release/versions.toml");
    let content = read_text(&manifest_path)?;
    let outcome = bump_manifest_content(&content, component_id, class)?;
    let components = parse_manifest(&outcome.content)?;
    let component = components
        .iter()
        .find(|candidate| candidate.id == component_id)
        .ok_or_else(|| format!("component '{component_id}' not found after bump"))?;
    let changelog_path = root.join(&component.changelog);
    let changelog = read_text(&changelog_path)?;
    let updated_changelog =
        append_changelog_entry(&changelog, component_id, &outcome.new_version, class, note)?;
    write_text(&manifest_path, &outcome.content)?;
    write_text(&changelog_path, &updated_changelog)?;
    out(&format!(
        "bump: {component_id} {} -> {} ({})",
        outcome.old_version,
        outcome.new_version,
        class.as_str()
    ))?;
    Ok(())
}

/// Runs the `bump-check` command against a git base or HEAD.
///
/// # Errors
///
/// Returns an error when the manifest or changelog is invalid or git fails.
pub fn run_bump_check(root: &Path, base: Option<&str>) -> Result<(), DynError> {
    let manifest_path = root.join("release/versions.toml");
    let current = read_text(&manifest_path)?;
    parse_manifest(&current)?;
    let base_ref = Some(base.unwrap_or("HEAD").to_owned());
    let mut old_content: Option<String> = None;
    if let Some(reference) = base_ref {
        let spec = format!("{reference}:release/versions.toml");
        let output = Command::new("git")
            .current_dir(root)
            .args(["show", &spec])
            .output();
        match output {
            Ok(result) if result.status.success() => {
                old_content = Some(String::from_utf8_lossy(&result.stdout).into_owned());
            }
            Ok(_) if base.is_some() => {
                return Err(
                    format!("base revision '{reference}' has no release/versions.toml").into(),
                );
            }
            Ok(_) => {}
            Err(error) if base.is_some() => return Err(error.into()),
            Err(_) => {}
        }
    }
    match old_content {
        None => {
            out("bump-check: ok (initial manifest state, no base revision)")?;
            Ok(())
        }
        Some(old) if old == current => {
            out("bump-check: ok (manifest unchanged)")?;
            Ok(())
        }
        Some(old) => {
            let components = parse_manifest(&current)?;
            let mut changelog = String::new();
            let mut seen_paths: Vec<String> = Vec::new();
            for component in components {
                if seen_paths.contains(&component.changelog) {
                    continue;
                }
                let path = root.join(&component.changelog);
                let content = read_text(&path)?;
                changelog.push_str(&content);
                changelog.push('\n');
                seen_paths.push(component.changelog);
            }
            let changes = check_bump_transition(&old, &current, &changelog)?;
            for change in &changes {
                out(&format!("bump-check: {change}"))?;
            }
            out(&format!(
                "bump-check: ok ({} version bump(s) validated)",
                changes.len()
            ))
        }
    }
}

/// Runs the `tag-alpha` command for one component.
///
/// # Errors
///
/// Returns an error when the component is missing or git tag creation fails.
pub fn run_tag_alpha(root: &Path, component_id: &str, create: bool) -> Result<(), DynError> {
    let manifest = read_text(&root.join("release/versions.toml"))?;
    let tag = alpha_tag_for_component(&manifest, component_id)?;
    if create {
        let status = Command::new("git")
            .current_dir(root)
            .args(["tag", &tag])
            .status()?;
        if !status.success() {
            return Err(format!("git tag {tag} failed").into());
        }
    }
    out(&format!("tag-alpha: {tag}"))?;
    Ok(())
}

/// Runs the `promote-beta` command, rewriting tag prefixes and leaving versions intact.
///
/// # Errors
///
/// Returns an error when the manifest is invalid or git tag creation fails.
pub fn run_promote_beta(root: &Path, create: bool) -> Result<(), DynError> {
    let manifest_path = root.join("release/versions.toml");
    let content = read_text(&manifest_path)?;
    let updated = promote_beta_content(&content)?;
    let components = parse_manifest(&updated)?;
    write_text(&manifest_path, &updated)?;
    for component in components {
        let tag = format!("beta-{}", component.version);
        if create {
            let status = Command::new("git")
                .current_dir(root)
                .args(["tag", &tag])
                .status()?;
            if !status.success() {
                return Err(format!("git tag {tag} failed").into());
            }
        }
        out(&format!("promote-beta: {} -> {tag}", component.id))?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::{
        BumpClass, alpha_tag_for_component, append_changelog_entry, bump_manifest_content,
        bump_version, changelog_has_entry, check_bump_transition, parse_manifest,
        promote_beta_content, validate_bump,
    };

    /// Builds a valid manifest fixture for bump tests.
    fn fixture_manifest(version: &str) -> String {
        format!(
            "version = 1\n\n[[component]]\nid = \"thornwall-node-oss\"\npath = \"server/node\"\nkind = \"server\"\nversion = \"{version}\"\nchangelog = \"CHANGELOG.md\"\ntag_prefix = \"alpha\"\n"
        )
    }

    /// All bump-only SemVer examples from the conventions increment correctly.
    #[test]
    fn bump_examples() -> Result<(), String> {
        assert_eq!(
            bump_version("1.0.0", BumpClass::Fix)?,
            "1.0.1",
            "fix example"
        );
        assert_eq!(
            bump_version("1.0.2", BumpClass::Feature)?,
            "1.1.2",
            "feature keeps patch counter"
        );
        assert_eq!(
            bump_version("1.2.2", BumpClass::Major)?,
            "2.2.2",
            "major keeps minor and patch counters"
        );
        assert_eq!(
            validate_bump("1.0.0", "1.0.1")?,
            "fix",
            "patch bump classification"
        );
        assert_eq!(
            validate_bump("1.0.2", "1.1.2")?,
            "feature",
            "minor bump classification"
        );
        assert_eq!(
            validate_bump("1.2.2", "2.2.2")?,
            "major",
            "major bump classification"
        );
        assert!(
            validate_bump("1.0.2", "1.1.0").is_err(),
            "reset patch counter must fail"
        );
        assert!(
            validate_bump("2.2.2", "1.2.2").is_err(),
            "lowered major counter must fail"
        );
        Ok(())
    }

    /// Manifest bumping changes only the target component version line.
    #[test]
    fn bumps_manifest_preserving_layout() -> Result<(), String> {
        let content = fixture_manifest("1.0.0");
        let outcome = bump_manifest_content(&content, "thornwall-node-oss", BumpClass::Fix)?;
        assert_eq!(outcome.old_version, "1.0.0", "old version must be reported");
        assert_eq!(outcome.new_version, "1.0.1", "new version must be reported");
        let parsed = parse_manifest(&outcome.content)?;
        assert_eq!(
            parsed.first().map(|c| c.version.as_str()),
            Some("1.0.1"),
            "manifest must contain bumped version"
        );
        Ok(())
    }

    /// Changelog insertion and batch transitions validate multiple components.
    #[test]
    fn changelog_and_batch_transition() -> Result<(), String> {
        let old = format!(
            "{}\n[[component]]\nid = \"edge-agent\"\npath = \"agents/agent-core\"\nkind = \"agent\"\nversion = \"2.0.0\"\nchangelog = \"CHANGELOG.md\"\ntag_prefix = \"alpha\"\n",
            fixture_manifest("1.0.0")
        );
        let mut new =
            bump_manifest_content(&old, "thornwall-node-oss", BumpClass::Feature)?.content;
        let second = bump_manifest_content(&new, "edge-agent", BumpClass::Fix)?;
        new = second.content;
        let mut changelog = String::from("# Changelog\n");
        changelog = append_changelog_entry(
            &changelog,
            "thornwall-node-oss",
            "1.1.0",
            BumpClass::Feature,
            "first intervention",
        )?;
        changelog = append_changelog_entry(
            &changelog,
            "edge-agent",
            "2.0.1",
            BumpClass::Fix,
            "second intervention",
        )?;
        assert!(
            changelog_has_entry(&changelog, "thornwall-node-oss", "1.1.0"),
            "first changelog entry must exist"
        );
        let changes = check_bump_transition(&old, &new, &changelog)?;
        assert_eq!(changes.len(), 2, "batch must report two bumps");
        let missing = check_bump_transition(&old, &new, "# Changelog\n");
        assert!(missing.is_err(), "missing changelog entries must fail");
        Ok(())
    }

    /// promote-beta rewrites only the tag prefix and keeps versions unchanged.
    #[test]
    fn promote_beta_keeps_versions() -> Result<(), String> {
        let content = fixture_manifest("0.1.0");
        let promoted = promote_beta_content(&content)?;
        let before = parse_manifest(&content)?;
        let after = parse_manifest(&promoted)?;
        assert_eq!(
            before.first().map(|c| c.version.as_str()),
            after.first().map(|c| c.version.as_str()),
            "promote-beta must not change version"
        );
        assert_eq!(
            after.first().map(|c| c.tag_prefix.as_str()),
            Some("beta"),
            "promote-beta must rewrite tag prefix"
        );
        let alpha = alpha_tag_for_component(&content, "thornwall-node-oss")?;
        assert_eq!(alpha, "alpha-0.1.0", "alpha tag must use component version");
        Ok(())
    }
}
