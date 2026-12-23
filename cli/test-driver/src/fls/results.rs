//! The comparison of the observed stages with the `@<backend>(stage)` lines
//! of the tests, and the rewriting of those lines.

use std::{fs, path::Path, str::FromStr};

use anyhow::{Context as _, Result, bail};
use hax_types::cli_options::BackendName;

use super::{
    package::FlsContext,
    runner::Stages,
    stage::{Stage, classify},
    test::FlsTest,
};
use crate::{
    directives::{Directive, TestDirective},
    log::JobKind,
};

/// The text of a test file with the `@<backend>(stage)` line set to `stage`:
/// removed for the top stage, otherwise replaced in place or inserted after
/// the `@<backend>(tier)` line.
fn with_stage(text: &str, backend: BackendName, stage: Stage) -> Result<String> {
    let mut lines: Vec<String> = text.split_inclusive('\n').map(String::from).collect();
    let header_len = lines
        .iter()
        .position(|l| {
            let l = l.trim();
            !l.is_empty() && !l.starts_with("//!")
        })
        .unwrap_or(lines.len());
    let find = |is_key: fn(&TestDirective, BackendName) -> bool| {
        lines[..header_len].iter().position(|l| {
            let directive = l.trim().strip_prefix("//!").map(str::trim);
            match directive.and_then(|d| Directive::from_str(d.strip_prefix('@')?.trim()).ok()) {
                Some(Directive::Test(d)) => is_key(&d, backend),
                _ => false,
            }
        })
    };
    let stage_line =
        find(|d, backend| matches!(d, TestDirective::Stage { backend: b, .. } if *b == backend));
    let tier_line =
        find(|d, backend| matches!(d, TestDirective::Tier { backend: b, .. } if *b == backend));
    let new = (!stage.is_top()).then(|| format!("//! @{backend}(stage): {}\n", stage.as_str()));
    match (stage_line, new) {
        (Some(i), Some(new)) => lines[i] = new,
        (Some(i), None) => {
            lines.remove(i);
        }
        (None, Some(new)) => {
            let i = tier_line.with_context(|| {
                format!("no `@{backend}(tier)` line to place `@{backend}(stage)` after")
            })?;
            if !lines[i].ends_with('\n') {
                lines[i].push('\n');
            }
            lines.insert(i + 1, new);
        }
        (None, None) => {}
    }
    Ok(lines.concat())
}

/// Compares the observed stages of the tests that ran with their
/// `@<backend>(stage)` lines; with `--update-results` the lines that differ
/// are rewritten, otherwise the run fails and a patch that rewrites them is
/// written to the cache directory.
pub async fn check(
    ctx: &FlsContext,
    backend: BackendName,
    tests: &[&FlsTest],
    observed: &Stages,
    job: JobKind,
) -> Result<()> {
    let mut changed = vec![];
    for test in tests {
        let stage = *observed
            .get(&test.path)
            .with_context(|| format!("no stage observed for `{}`", test.path))?;
        job.report_message(format!(
            "{}: {} ({})",
            test.path,
            stage.as_str(),
            classify(test.tiers[&backend], stage).as_str()
        ));
        let expected = test.stages[&backend];
        if stage != expected {
            let old = fs::read_to_string(&test.source)?;
            let new = with_stage(&old, backend, stage)
                .with_context(|| format!("in {}", test.source.display()))?;
            changed.push((test, expected, stage, old, new));
        }
    }
    if changed.is_empty() {
        job.report_message(format!("{} tests, stages unchanged", tests.len()));
        return Ok(());
    }
    for (test, expected, stage, _, _) in &changed {
        job.report_message(format!(
            "{}: expected `{}`, observed `{}`",
            test.path,
            expected.as_str(),
            stage.as_str()
        ));
    }
    if ctx.options.update_results() {
        for (test, _, _, _, new) in &changed {
            fs::write(&test.source, new)?;
        }
        job.report_message(format!("rewrote {} tests", changed.len()));
        return Ok(());
    }
    let root = ctx.options.tests_crate_dir();
    let root = root.parent().unwrap_or(&root);
    let patch: String = changed
        .iter()
        .map(|(test, _, _, old, new)| {
            let path = relative(&test.source, root);
            similar::TextDiff::from_lines(old, new)
                .unified_diff()
                .header(&format!("a/{path}"), &format!("b/{path}"))
                .to_string()
        })
        .collect();
    let patch_path = ctx
        .options
        .cache_dir()
        .join("fls-stages")
        .join(format!("{backend}.patch"));
    fs::create_dir_all(patch_path.parent().unwrap())?;
    fs::write(&patch_path, &patch)?;
    job.report_message(patch);
    bail!(
        "observed stages differ from the `@{backend}(stage)` lines of {} tests; rerun with `--update-results`, or apply {} with `git apply`",
        changed.len(),
        patch_path.display()
    )
}

fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fls::stage::LEAN;

    const HEAD: &str = "//! @fls: fls_a\n//! @title: T\n//! @lean(tier): supported\n";
    const BODY: &str =
        "//! @lean(reason): why\n\n// @lean(stage): not a header line\npub fn f() {}\n";

    fn rewrite(text: &str, stage: &str) -> String {
        with_stage(text, BackendName::Lean, LEAN.stage(stage)).unwrap()
    }

    #[test]
    fn inserts_after_the_tier() {
        assert_eq!(
            rewrite(&format!("{HEAD}{BODY}"), "aeneas-rejected"),
            format!("{HEAD}//! @lean(stage): aeneas-rejected\n{BODY}")
        );
    }

    #[test]
    fn replaces_in_place() {
        let text = format!(
            "{HEAD}//! @lean(reason): why\n//! @lean(stage): extracted\n\npub fn f() {{}}\n"
        );
        assert_eq!(
            rewrite(&text, "aeneas-rejected"),
            text.replace("extracted", "aeneas-rejected")
        );
    }

    #[test]
    fn ignores_lines_below_the_header() {
        let text = format!("{HEAD}{BODY}//! @lean(stage): extracted\n");
        assert_eq!(rewrite(&text, "checked"), text);
    }

    #[test]
    fn removes_for_the_top_stage() {
        let text = format!("{HEAD}//! @lean(stage): extracted\n{BODY}");
        assert_eq!(rewrite(&text, "checked"), format!("{HEAD}{BODY}"));
        assert_eq!(
            rewrite(&format!("{HEAD}{BODY}"), "checked"),
            format!("{HEAD}{BODY}")
        );
    }

    #[test]
    fn needs_a_tier_line() {
        let text = "//! @fls: fls_a\npub fn f() {}\n";
        assert!(with_stage(text, BackendName::Lean, LEAN.stage("extracted")).is_err());
    }
}
