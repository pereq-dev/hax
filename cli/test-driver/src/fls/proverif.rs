//! The ProVerif backend as an external pipeline: `cargo hax into proverif`
//! on every generated package, then two ProVerif runs per test that decide
//! `parsed` and `checked`.

use std::{collections::HashSet, fs, path::PathBuf, time::Duration};

use anyhow::{Context as _, Result, bail};
use futures::future::join_all;
use hax_types::cli_options::BackendName;

use super::{
    engine::{extract, extraction_dir},
    package::FlsContext,
    process::{combined_output, hax_version, output_killed_on_drop},
    runner::{PipelinePhase, PipelineSteps, ToolVersions},
    stage::{PROVERIF, Stage},
    test::FlsTest,
};
use crate::log::{JobKind, ReportMessage};

/// How long one ProVerif run on a test may take. ProVerif does not
/// terminate on every input.
const CHECK_TIMEOUT: Duration = Duration::from_secs(120);

/// The event a guard file emits when a guard function does not return
/// `true`.
const GUARD_EVENT: &str = "GuardFailed";

/// The unit value, which the engine passes for the parameter it gives a
/// function without parameters.
const UNIT: &str = "rust_primitives__hax__Tuple0__Tuple0";

pub struct Proverif {
    /// The cargo target directory shared by all generated packages, so that
    /// `hax-lib` and its dependencies compile once.
    target_dir: PathBuf,
    /// `hax-lib/proof-libs/proverif`.
    proof_lib: PathBuf,
}

fn parsed() -> Stage {
    PROVERIF.stage("parsed")
}

fn checked() -> Stage {
    PROVERIF.stage("checked")
}

impl Proverif {
    pub fn new(ctx: &FlsContext) -> Result<Self> {
        let proof_lib = ctx
            .hax_lib
            .join("proof-libs")
            .join("proverif")
            .canonicalize()
            .context("cannot resolve `hax-lib/proof-libs/proverif`")?;
        Ok(Self {
            target_dir: ctx.fls_cache.join("target"),
            proof_lib,
        })
    }

    /// The `-lib` arguments that load an extraction: the libraries of hax,
    /// with the model of `Result` the extraction names, then the extraction.
    fn lib_args(&self, dir: &std::path::Path, model: &str) -> Vec<String> {
        let result = if model.contains("hax_result_model__result_errors") {
            "result_errors"
        } else {
            "result"
        };
        let mut args = vec![];
        for lib in ["primitives", result, "cryptolib"] {
            args.push("-lib".to_string());
            args.push(self.proof_lib.join(lib).display().to_string());
        }
        if dir.join("missingdecl.pvl").exists() {
            args.extend(["-lib".to_string(), "missingdecl".to_string()]);
        }
        args.extend(["-lib".to_string(), "lib".to_string()]);
        args
    }

    /// The guard file of a test: a process that emits the guard event when
    /// a guard function fails or does not return `true`, and the query that
    /// the event is unreachable.
    fn guard_file(&self, ctx: &FlsContext, test: &FlsTest, model: &str) -> Result<String> {
        let mut processes = vec![];
        for equiv in &test.equiv {
            let name = std::iter::once(test.crate_name())
                .chain(equiv.module_path.iter().cloned())
                .chain(std::iter::once(equiv.name.clone()))
                .collect::<Vec<_>>()
                .join("__");
            let re = regex::Regex::new(&format!(r"(?m)^letfun\s+{}\s*\(", regex::escape(&name)))
                .unwrap();
            if !re.is_match(model) {
                bail!(
                    "equiv function `{}` of `{}` has no `letfun {name}` in {}",
                    equiv.name,
                    test.path,
                    extraction_dir(ctx, test, BackendName::ProVerif)
                        .join("lib.pvl")
                        .display()
                );
            }
            processes.push(format!(
                "  (let r = {name}({UNIT}) in (if r = True() then 0 else event {GUARD_EVENT}) else event {GUARD_EVENT})"
            ));
        }
        if processes.is_empty() {
            processes.push("  0".into());
        }
        Ok(format!(
            "event {GUARD_EVENT}.\nquery event({GUARD_EVENT}).\n\nprocess\n{}\n",
            processes.join("\n  |\n")
        ))
    }

    /// Runs ProVerif in the extraction directory of a test and returns
    /// whether it passes the stage: parsing the extraction, or proving the
    /// guard query.
    async fn run(
        &self,
        ctx: &FlsContext,
        test: &FlsTest,
        stage: Stage,
        job: &JobKind,
    ) -> Result<bool> {
        let _permit = ctx.options.semaphore_permit_for_test().await?;
        let dir = extraction_dir(ctx, test, BackendName::ProVerif);
        let model = fs::read_to_string(dir.join("lib.pvl"))
            .with_context(|| format!("cannot read {}", dir.join("lib.pvl").display()))?;
        let (file, text) = if stage == parsed() {
            // `lib.pvl` has no `process`, which ProVerif requires.
            ("_fls_parse.pv", "process\n  0\n".to_string())
        } else {
            match self.guard_file(ctx, test, &model) {
                Ok(guard) => ("_fls_guard.pv", guard),
                Err(e) => {
                    job.report_message(format!("{e:#}; `{}` fails `checked`", test.path));
                    return Ok(false);
                }
            }
        };
        fs::write(dir.join(file), text)?;
        let mut command = tokio::process::Command::new("proverif");
        if stage == parsed() {
            command.arg("-parse-only");
        }
        command
            .args(self.lib_args(&dir, &model))
            .arg(file)
            .current_dir(&dir);
        let out =
            match tokio::time::timeout(CHECK_TIMEOUT, output_killed_on_drop(&mut command)).await {
                Ok(out) => out.context("cannot run `proverif`")?,
                Err(_) => {
                    job.report_message(format!(
                        "ProVerif did not finish on `{}` within {}s",
                        test.path,
                        CHECK_TIMEOUT.as_secs()
                    ));
                    return Ok(false);
                }
            };
        let text = combined_output(&out);
        if !out.status.success() {
            job.report(ReportMessage::Stdout(format!("{}:\n{text}", test.path)));
            return Ok(false);
        }
        if stage == checked() {
            let proved = format!("RESULT not event({GUARD_EVENT}) is true.");
            if !text.lines().any(|l| l.trim() == proved) {
                let result = text
                    .lines()
                    .filter(|l| l.starts_with("RESULT"))
                    .collect::<Vec<_>>()
                    .join("\n");
                job.report_message(format!("{}: {result}", test.path));
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl PipelineSteps for Proverif {
    fn backend(&self) -> BackendName {
        BackendName::ProVerif
    }

    fn phase_name(&self, phase: PipelinePhase) -> String {
        match phase {
            PipelinePhase::Canary => "canary".into(),
            PipelinePhase::Extract => "cargo hax into proverif".into(),
            PipelinePhase::Prepare => "prepare".into(),
            PipelinePhase::Batch(stage) if stage == checked() => "proverif: guards".into(),
            PipelinePhase::Batch(_) => "proverif: parse".into(),
        }
    }

    async fn extract(&self, ctx: &FlsContext, test: &FlsTest, job: JobKind) -> Result<Stage> {
        let extracted = extract(ctx, test, BackendName::ProVerif, &self.target_dir, &job).await?;
        let stage = PROVERIF.stage(if extracted { "extracted" } else { "rejected" });
        job.report_message(format!("stage: {}", stage.as_str()));
        Ok(stage)
    }

    async fn prepare(&self, _: &FlsContext, _: &[&FlsTest], _: JobKind) -> Result<()> {
        Ok(())
    }

    fn batch_stages(&self) -> Vec<Stage> {
        vec![parsed(), checked()]
    }

    async fn run_batch(
        &self,
        ctx: &FlsContext,
        stage: Stage,
        tests: &[&FlsTest],
        job: JobKind,
    ) -> Result<HashSet<String>> {
        let results = join_all(tests.iter().map(|test| self.run(ctx, test, stage, &job))).await;
        let mut failed = HashSet::new();
        for (test, ok) in tests.iter().zip(results) {
            if !ok? {
                failed.insert(test.path.clone());
            }
        }
        job.report_message(format!("{} tests, {} failed", tests.len(), failed.len()));
        Ok(failed)
    }

    async fn tool_versions(&self, ctx: &FlsContext) -> Result<ToolVersions> {
        let mut command = tokio::process::Command::new("proverif");
        command.arg("-help");
        let out = output_killed_on_drop(&mut command)
            .await
            .context("cannot run `proverif`: is it on PATH?")?;
        let text = combined_output(&out);
        let version = regex::Regex::new(r"Proverif (\S+?)\.?\s")
            .unwrap()
            .captures(&text)
            .map(|c| c[1].to_string())
            .context("cannot parse the version of `proverif -help`")?;
        Ok(vec![
            ("hax".to_string(), hax_version(ctx).await?),
            ("proverif".to_string(), version),
        ])
    }
}
