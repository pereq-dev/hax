//! Running the external tools of the backend pipelines.

use std::path::Path;

use anyhow::{Context as _, Result, bail};

use super::package::FlsContext;
use crate::commands::{HaxEngineOutput, OutMsg};

/// Runs `command` to completion, without stdin. A failure aborts the other
/// runs, and the tools they started must not keep writing into the cache
/// after the driver exits: when the future is dropped, the whole process
/// group of the child is killed, not only the child.
pub async fn output_killed_on_drop(
    command: &mut tokio::process::Command,
) -> Result<std::process::Output> {
    #[cfg(unix)]
    command.process_group(0);
    let child = command
        .kill_on_drop(true)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;
    #[cfg(unix)]
    let mut group = GroupKill(child.id());
    let output = child.wait_with_output().await?;
    // The leader is reaped, so the group id may be reused: the group is not
    // killed after a completed run, even if a member is still running.
    #[cfg(unix)]
    {
        group.0 = None;
    }
    Ok(output)
}

/// Kills the process group led by the given process when dropped.
#[cfg(unix)]
struct GroupKill(Option<u32>);

#[cfg(unix)]
impl Drop for GroupKill {
    fn drop(&mut self) {
        if let Some(pid) = self.0 {
            // SAFETY: `killpg` only sends a signal.
            unsafe {
                libc::killpg(pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }
}

/// The stdout and stderr of a finished command, concatenated.
pub fn combined_output(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Runs `cargo hax <args>` and fails with its stderr and messages when it
/// exits with an error.
pub async fn cargo_hax(cwd: &Path, args: &[&str]) -> Result<HaxEngineOutput> {
    let mut command = tokio::process::Command::new("cargo");
    command.arg("hax").args(args).current_dir(cwd);
    let out = output_killed_on_drop(&mut command)
        .await
        .context("cannot run `cargo hax`")?;
    let output = HaxEngineOutput::from_output(&out)?;
    if output.error_code != 0 {
        let messages: Vec<String> = output.messages.iter().filter_map(OutMsg::render).collect();
        bail!(
            "`cargo hax {}` exited with code {}:\n{}{}",
            args.join(" "),
            output.error_code,
            output.stderr,
            messages.join("\n")
        );
    }
    Ok(output)
}

/// The version of the `cargo hax` on `PATH`, which must be built from the
/// version of the driver.
pub async fn hax_version(ctx: &FlsContext) -> Result<String> {
    let cwd = ctx.options.tests_crate_dir();
    let version = cargo_hax(&cwd, &["--version"]).await?;
    let hax = version
        .messages
        .iter()
        .find_map(|m| match m {
            OutMsg::Unknown(line) => line.trim().strip_prefix("version="),
            _ => None,
        })
        .context("cannot parse `cargo hax --version`")?
        .to_string();
    // A build from a checkout reports its commit, which would change the
    // recorded version with every commit; the nix build of CI reports the
    // package version. Record the package version for both. The commit is
    // not compared with the checkout: `hax-types` embeds it only when it
    // is rebuilt, so it can be older than the build.
    let package = env!("CARGO_PKG_VERSION");
    if hax.starts_with("untagged-git-rev-") || hax == package {
        Ok(package.to_string())
    } else {
        bail!(
            "`cargo hax` is version {hax} but the test driver is built from version {package}; use the `cargo-hax` of this checkout"
        )
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, io::Read, time::Duration};

    /// The grandchild holds the write end of a FIFO, so the reader sees EOF
    /// once it is dead, whether or not anything reaps it.
    #[tokio::test]
    async fn dropping_the_output_kills_the_grandchildren() {
        let dir = std::env::temp_dir().join(format!("fls-group-kill-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let fifo = dir.join("fifo");
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(status.success());

        let mut command = tokio::process::Command::new("sh");
        command.args(["-c", &format!("sleep 30 > {} & wait", fifo.display())]);
        let mut run = Box::pin(output_killed_on_drop(&mut command));
        let open = tokio::task::spawn_blocking({
            let fifo = fifo.clone();
            move || fs::File::open(fifo).unwrap()
        });
        let mut reader = tokio::select! {
            _ = &mut run => panic!("the command finished before it was dropped"),
            reader = open => reader.unwrap(),
        };
        drop(run);
        let eof = tokio::task::spawn_blocking(move || reader.read_to_end(&mut vec![]));
        let closed = tokio::time::timeout(Duration::from_secs(10), eof).await;
        let _ = fs::remove_dir_all(&dir);
        assert!(closed.is_ok(), "the grandchild survived");
    }
}
