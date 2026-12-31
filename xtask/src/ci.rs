// SPDX-License-Identifier: Apache-2.0

//! Local CI orchestration for fast filesystem gates and full container gates.

use crate::util::{DynError, out};
use crate::{branch, dash, license, lint_sync, policy, toolchain, versions};
use std::io::Read as _;
use std::path::Path;
use std::process::Command;

/// Execution mode for the local CI harness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CiMode {
    /// Runs Rust formatting, lints, tests and xtask policy gates without containers.
    Fast,
    /// Runs the fast gates and the Docker Compose PostgreSQL, Garage and RustFS smoke test.
    Full,
}

/// Parses `ci` subcommand arguments.
///
/// With no flags the fast mode is selected.
///
/// # Errors
///
/// Returns an error for unknown flags or conflicting mode flags.
pub fn parse_ci_args(args: &[String]) -> Result<CiMode, String> {
    let mut fast = false;
    let mut full = false;
    for arg in args {
        match arg.as_str() {
            "--fast" => fast = true,
            "--full" => full = true,
            other => {
                return Err(format!(
                    "unknown ci argument '{other}': expected --fast or --full"
                ));
            }
        }
    }
    if fast && full {
        return Err("--fast and --full cannot be combined".to_owned());
    }
    if full {
        Ok(CiMode::Full)
    } else {
        Ok(CiMode::Fast)
    }
}

/// Runs a child program and fails when it exits unsuccessfully.
///
/// # Errors
///
/// Returns an error when spawning fails or the command exits non-zero.
fn run_command(root: &Path, program: &str, args: &[&str]) -> Result<(), DynError> {
    out(&format!("ci: running {program} {}", args.join(" ")))?;
    let status = Command::new(program)
        .args(args)
        .current_dir(root)
        .status()?;
    if !status.success() {
        return Err(format!("ci: command failed: {program} {}", args.join(" ")).into());
    }
    Ok(())
}

/// Resource limits for the container-backed full mode run.
struct DevEnv {
    /// Generated local PostgreSQL password.
    postgres_password: String,
    /// Generated local Garage RPC secret.
    garage_rpc_secret: String,
    /// Generated local Garage admin token.
    garage_admin_token: String,
    /// Generated local RustFS access key.
    rustfs_access_key: String,
    /// Generated local RustFS secret key.
    rustfs_secret_key: String,
}

/// Generates a random hex string from `/dev/urandom`.
///
/// # Errors
///
/// Returns an error when random bytes cannot be read or hex encoding fails.
fn random_hex(byte_count: usize) -> Result<String, DynError> {
    let mut bytes = vec![0u8; byte_count];
    let mut file = std::fs::File::open("/dev/urandom")?;
    file.read_exact(&mut bytes)?;
    let mut encoded = String::new();
    for byte in bytes {
        use std::fmt::Write as _;
        write!(&mut encoded, "{byte:02x}").map_err(|_| "hex encoding failed")?;
    }
    Ok(encoded)
}

impl DevEnv {
    /// Generates ephemeral local development credentials for one full run.
    ///
    /// # Errors
    ///
    /// Returns an error when random generation fails.
    fn generate() -> Result<Self, DynError> {
        Ok(Self {
            postgres_password: random_hex(24)?,
            garage_rpc_secret: random_hex(32)?,
            garage_admin_token: random_hex(24)?,
            rustfs_access_key: format!("dev{}", random_hex(8)?),
            rustfs_secret_key: random_hex(32)?,
        })
    }
}

/// Builds a docker compose command with the ephemeral development credentials.
fn compose_command(root: &Path, args: &[&str], env: &DevEnv) -> Command {
    let mut command = Command::new("docker");
    command
        .current_dir(root)
        .args([
            "compose",
            "-f",
            "docker-compose.dev.yml",
            "--profile",
            "full",
        ])
        .args(args)
        .env("POSTGRES_PASSWORD", &env.postgres_password)
        .env("GARAGE_RPC_SECRET", &env.garage_rpc_secret)
        .env("GARAGE_ADMIN_TOKEN", &env.garage_admin_token)
        .env("RUSTFS_ACCESS_KEY", &env.rustfs_access_key)
        .env("RUSTFS_SECRET_KEY", &env.rustfs_secret_key);
    command
}

/// Runs docker compose and fails on a non-zero exit status.
///
/// # Errors
///
/// Returns an error when compose cannot run or returns a failure.
fn run_compose(root: &Path, args: &[&str], env: &DevEnv) -> Result<(), DynError> {
    out(&format!("ci: docker compose {}", args.join(" ")))?;
    let status = compose_command(root, args, env).status()?;
    if !status.success() {
        return Err(format!("ci: docker compose failed: {}", args.join(" ")).into());
    }
    Ok(())
}

/// Verifies that the three development services are running and PostgreSQL accepts connections.
///
/// # Errors
///
/// Returns an error when a service is missing or the PostgreSQL smoke check fails.
fn smoke_full(root: &Path, env: &DevEnv) -> Result<(), DynError> {
    let output =
        compose_command(root, &["ps", "--status", "running", "--services"], env).output()?;
    if !output.status.success() {
        return Err("ci: docker compose ps failed".into());
    }
    let services = String::from_utf8_lossy(&output.stdout);
    for required in ["garage", "postgres", "rustfs"] {
        if !services.lines().any(|line| line.trim() == required) {
            return Err(format!(
                "ci: expected running service '{required}', got: {}",
                services.trim()
            )
            .into());
        }
    }
    let status = compose_command(
        root,
        &[
            "exec",
            "-T",
            "postgres",
            "pg_isready",
            "-U",
            "thornwall",
            "-d",
            "thornwall",
        ],
        env,
    )
    .status()?;
    if !status.success() {
        return Err("ci: PostgreSQL smoke check failed".into());
    }
    out("ci: full container smoke checks passed")?;
    Ok(())
}

/// Runs all fast gates without containers.
///
/// # Errors
///
/// Returns an error when any gate fails.
pub fn run_fast(root: &Path) -> Result<(), DynError> {
    run_command(root, "cargo", &["fmt", "--all", "--", "--check"])?;
    run_command(
        root,
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run_command(root, "cargo", &["test", "--workspace"])?;
    policy::run(root)?;
    toolchain::run(root)?;
    lint_sync::run(root)?;
    license::run(root)?;
    dash::run(root)?;
    branch::run(None)?;
    versions::run_bump_check(root, None)?;
    out("ci: fast gates passed")?;
    Ok(())
}

/// Runs the full local harness including Docker Compose smoke checks.
///
/// The compose stack is always torn down with volumes removed after the run.
///
/// # Errors
///
/// Returns an error when any fast gate or container gate fails.
pub fn run_full(root: &Path) -> Result<(), DynError> {
    run_fast(root)?;
    let env = DevEnv::generate()?;
    let up_result = run_compose(root, &["up", "-d", "--wait", "--wait-timeout", "180"], &env)
        .and_then(|()| smoke_full(root, &env));
    let down_result = run_compose(root, &["down", "-v", "--remove-orphans"], &env);
    match (up_result, down_result) {
        (Ok(()), Ok(())) => {
            out("ci: full gates passed")?;
            Ok(())
        }
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(error),
    }
}

/// Runs the local CI harness in the requested mode.
///
/// # Errors
///
/// Returns an error when any gate fails.
pub fn run(root: &Path, mode: CiMode) -> Result<(), DynError> {
    match mode {
        CiMode::Fast => run_fast(root),
        CiMode::Full => run_full(root),
    }
}

#[cfg(test)]
#[allow(
    clippy::panic_in_result_fn,
    reason = "test functions use assertions to report failures"
)]
mod tests {
    use super::{CiMode, parse_ci_args};

    /// Fast and full flags select the matching mode and defaults to fast.
    #[test]
    fn parses_ci_modes() -> Result<(), String> {
        assert_eq!(parse_ci_args(&[])?, CiMode::Fast, "default must be fast");
        let fast = vec!["--fast".to_owned()];
        assert_eq!(
            parse_ci_args(&fast)?,
            CiMode::Fast,
            "--fast must select fast"
        );
        let full = vec!["--full".to_owned()];
        assert_eq!(
            parse_ci_args(&full)?,
            CiMode::Full,
            "--full must select full"
        );
        let both = vec!["--fast".to_owned(), "--full".to_owned()];
        assert!(parse_ci_args(&both).is_err(), "conflicting flags must fail");
        let unknown = vec!["--bogus".to_owned()];
        assert!(parse_ci_args(&unknown).is_err(), "unknown flag must fail");
        Ok(())
    }
}
