//! Extraction through the hax engine, the first step of the backends it
//! prints: `cargo hax into <backend>` on the generated package of a test.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Result, bail};
use hax_types::{cli_options::BackendName, diagnostics::message::HaxMessage};

use super::{package::FlsContext, process::output_killed_on_drop, test::FlsTest};
use crate::{
    commands::{HaxEngineOutput, OutMsg},
    log::JobKind,
};

/// The directory `cargo hax into <backend>` writes the extraction of a test to.
pub fn extraction_dir(ctx: &FlsContext, test: &FlsTest, backend: BackendName) -> PathBuf {
    let mut dir = ctx
        .package_dir(test)
        .join("proofs")
        .join(backend.to_string());
    dir.extend(backend.output_subdir());
    dir
}

/// Whether a message of `cargo hax` rejects the program: a diagnostic, or an
/// engine that exits with an error, but not one killed by a signal, which
/// `cargo hax` reports with the exit code -1.
fn rejects(message: &OutMsg) -> bool {
    match message {
        OutMsg::Hax(HaxMessage::Diagnostic { .. }) => true,
        OutMsg::Hax(HaxMessage::HaxEngineFailure { exit_code }) => *exit_code != -1,
        _ => false,
    }
}

/// Runs `cargo hax into <backend>` on the generated package of a test and
/// returns whether the engine extracted it. A failure the frontend or the
/// engine reports on the program, including an engine crash, rejects the
/// test; any other failure, such as a missing engine, an engine killed by a
/// signal, or a compilation error, fails the run.
pub async fn extract(
    ctx: &FlsContext,
    test: &FlsTest,
    backend: BackendName,
    target_dir: &Path,
    job: &JobKind,
) -> Result<bool> {
    let dir = ctx.generate_package(test)?;
    let _ = fs::remove_dir_all(extraction_dir(ctx, test, backend));

    let mut command = tokio::process::Command::new("cargo");
    command
        .args(["hax", "--message-format", "json", "into"])
        .arg(backend.to_string())
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", target_dir);
    let output = HaxEngineOutput::from_output(&output_killed_on_drop(&mut command).await?)?;
    output.report_stderr_and_stdout(job.clone());
    if output.error_code == 0 {
        return Ok(true);
    }
    match output
        .messages
        .iter()
        .find(|m| rejects(m))
        .and_then(OutMsg::render)
    {
        Some(message) => {
            job.report_message(message);
            Ok(false)
        }
        None => bail!(
            "`cargo hax into {backend}` failed on `{}` without a diagnostic of the frontend or the engine; its output is in the log",
            test.path
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_failures() {
        let failure = |exit_code| OutMsg::Hax(HaxMessage::HaxEngineFailure { exit_code });
        assert!(rejects(&failure(2)));
        assert!(!rejects(&failure(-1)));
    }
}
