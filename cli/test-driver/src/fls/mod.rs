//! The FLS suite: one test file per language construct under `fls/src/`, run
//! as a whole crate through the Lean backend, the only backend with a runner
//! so far. The driver generates a cargo package per test, observes how far
//! the backend's pipeline gets, and compares the observed stage with the
//! stage the test header expects.

mod coverage;
mod exclusions;
mod ids;
mod lean;
mod package;
pub mod refresh;
mod results;
mod runner;
pub mod stage;
mod test;
mod triage;

use anyhow::{Result, ensure};
use hax_types::cli_options::BackendName;

use self::{package::FlsContext, runner::runner_for, test::FlsTest};
use crate::{
    cli::{Cli, FlsCommand},
    helpers::BackendNameExt,
    log::{BackendJobKind, JobKind},
};

/// Entry point of the `fls` subcommands.
pub async fn subcommand(options: &Cli, command: FlsCommand) -> Result<()> {
    match command {
        FlsCommand::Refresh { rev, check } => refresh::run(options, &rev, check),
        FlsCommand::Coverage => coverage::run(options).await,
        FlsCommand::Triage { chapter, all } => triage::run(options, &chapter, all).await,
    }
}

/// Entry point of the FLS suite.
pub async fn run(options: Cli) -> Result<()> {
    let ctx = FlsContext::new(options)?;
    let fls_dir = ctx.options.fls_dir();
    let tests = JobKind::ResolveTests
        .run(async |_| test::discover(&fls_dir))
        .await?;
    // A `--matching` value that names no test is most likely a typo.
    let paths: Vec<&str> = tests.iter().map(|test| test.path.as_str()).collect();
    let unmatched = ctx.options.unmatched_paths(&paths);
    ensure!(
        unmatched.is_empty(),
        "--matching selects no FLS test: {}",
        unmatched.join(", ")
    );

    // Without `--backend`, the suite runs the Lean backend only until an
    // engine runner exists.
    let backend = ctx.options.backend().unwrap_or(BackendName::Lean);
    let selected: Vec<&FlsTest> = tests
        .iter()
        .filter(|test| test.tiers.contains_key(&backend) && ctx.options.selects_path(&test.path))
        .collect();
    backend
        .job_kind(BackendJobKind::NumberBackendJobs(selected.len()))
        .report_no_message();
    let results_job = backend.job_kind(BackendJobKind::Phase {
        name: "results".into(),
    });

    let runner = runner_for(&ctx, backend)?;
    let tools = runner.tool_versions(&ctx).await?;
    let stages = runner.run(&ctx, &selected).await?;
    results_job
        .run(async |job| {
            for (name, version) in &tools {
                job.report_message(format!("{name} {version}"));
            }
            if ctx.options.no_verify() {
                job.report_message("results comparison skipped (--no-verify)");
                return Ok(());
            }
            results::check(&ctx, backend, &selected, &stages, job).await
        })
        .await
}
