// SPDX-License-Identifier: Apache-2.0

//! Developer automation entry point for the Thornwall Core workspace.

mod branch;
mod ci;
mod dash;
mod license;
mod lint_sync;
mod policy;
mod toolchain;
mod util;
mod versions;

use util::{DynError, out, workspace_root};
use versions::BumpClass;

/// Prints the xtask command list.
///
/// # Errors
///
/// Returns an error when standard output cannot be written.
fn print_usage() -> Result<(), DynError> {
    out("Thornwall Core xtask automation")?;
    out("Commands:")?;
    out("  check-policy                 scan for forbidden cfg feature and unsafe usage")?;
    out("  check-toolchain              verify pinned nightly toolchain and build profiles")?;
    out("  lint-sync                    verify canonical clippy table and crate inheritance")?;
    out("  lint-dash                    reject Unicode dashes in workspace files")?;
    out("  license-check                verify SPDX headers against the license matrix")?;
    out("  bump <component> <fix|feature|major> [note]")?;
    out("                               bump component version and insert changelog entry")?;
    out("  bump-check [--base <ref>]    validate manifest transitions against a base revision")?;
    out("  tag-alpha <component> [--create]")?;
    out("  promote-beta [--create-tag]  rewrite alpha tag prefix to beta without version bump")?;
    out("  branch-check [--branch <name>]")?;
    out("  ci [--fast|--full]           run local gates, full mode uses Docker Compose")?;
    out("  bench                        explain that no benchmarked paths exist yet")?;
    out("  help                         show this message")?;
    Ok(())
}

/// Parses the optional `--base <ref>` argument of `bump-check`.
fn parse_base_arg(args: &[String]) -> Result<Option<String>, DynError> {
    let mut base: Option<String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--base" {
            let value = iter
                .next()
                .ok_or("--base requires a git revision argument")?;
            base = Some(value.clone());
        } else {
            return Err(format!("unknown bump-check argument '{arg}'").into());
        }
    }
    Ok(base)
}

/// Parses `tag-alpha` arguments into component id and tag creation flag.
fn parse_tag_alpha_args(args: &[String]) -> Result<(String, bool), DynError> {
    let mut component: Option<String> = None;
    let mut create = false;
    for arg in args {
        if arg == "--create" {
            create = true;
        } else if component.is_some() {
            return Err(format!("unexpected tag-alpha argument '{arg}'").into());
        } else {
            component = Some(arg.clone());
        }
    }
    let component = component.ok_or("usage: xtask tag-alpha <component> [--create]")?;
    Ok((component, create))
}

/// Parses `promote-beta` arguments into the tag creation flag.
fn parse_promote_beta_args(args: &[String]) -> Result<bool, DynError> {
    let mut create = false;
    for arg in args {
        if arg == "--create-tag" {
            create = true;
        } else {
            return Err(format!("unknown promote-beta argument '{arg}'").into());
        }
    }
    Ok(create)
}

/// Parses `branch-check` arguments into an optional branch override.
fn parse_branch_args(args: &[String]) -> Result<Option<String>, DynError> {
    let mut branch: Option<String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--branch" {
            let value = iter
                .next()
                .ok_or("--branch requires a branch name argument")?;
            branch = Some(value.clone());
        } else {
            return Err(format!("unknown branch-check argument '{arg}'").into());
        }
    }
    Ok(branch)
}

/// Runs the selected xtask subcommand.
///
/// # Errors
///
/// Returns an error for unknown commands, bad arguments or failed checks.
fn run(args: &[String]) -> Result<(), DynError> {
    let Some(command) = args.first().map(String::as_str) else {
        print_usage()?;
        return Ok(());
    };
    let rest: Vec<String> = args.iter().skip(1).cloned().collect();
    match command {
        "check-policy" => policy::run(&workspace_root()?),
        "check-toolchain" => toolchain::run(&workspace_root()?),
        "lint-sync" => lint_sync::run(&workspace_root()?),
        "lint-dash" => dash::run(&workspace_root()?),
        "license-check" => license::run(&workspace_root()?),
        "bump" => {
            let component = rest
                .first()
                .ok_or("usage: xtask bump <component> <fix|feature|major> [note]")?;
            let class_token = rest
                .get(1)
                .ok_or("usage: xtask bump <component> <fix|feature|major> [note]")?;
            let class = BumpClass::parse(class_token)?;
            let note = if rest.len() > 2 {
                rest.iter()
                    .skip(2)
                    .cloned()
                    .collect::<Vec<String>>()
                    .join(" ")
            } else {
                format!("{} change for {component}", class.as_str())
            };
            versions::run_bump(&workspace_root()?, component, class, &note)
        }
        "bump-check" => {
            let base = parse_base_arg(&rest)?;
            versions::run_bump_check(&workspace_root()?, base.as_deref())
        }
        "tag-alpha" => {
            let (component, create) = parse_tag_alpha_args(&rest)?;
            versions::run_tag_alpha(&workspace_root()?, &component, create)
        }
        "promote-beta" => {
            let create = parse_promote_beta_args(&rest)?;
            versions::run_promote_beta(&workspace_root()?, create)
        }
        "branch-check" => {
            let branch = parse_branch_args(&rest)?;
            branch::run(branch.as_deref())
        }
        "ci" => {
            let mode = ci::parse_ci_args(&rest)?;
            ci::run(&workspace_root()?, mode)
        }
        "bench" => {
            out(
                "bench: no benchmarked paths exist yet in the bootstrap skeleton; see benchmarks/manifest.toml",
            )?;
            Ok(())
        }
        "help" | "--help" | "-h" => print_usage(),
        other => Err(format!("unknown xtask command '{other}'; run 'xtask help'").into()),
    }
}

/// Entry point for the xtask automation binary.
fn main() -> Result<(), DynError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args)
}
