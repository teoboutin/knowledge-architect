//! Use anonymous files for bounded reads without a blocked pipe if a
//! descendant keeps a handle open. The caller retains its working directory.
use crate::Event;
use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::process::{Child, Command, ExitStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const MAX_CAPTURE: u64 = 16 * 1024 * 1024;

/// Polls allowing descendants that are already exiting to be reaped.
#[cfg(unix)]
const GRACE_POLLS: u32 = 50;

fn launch(command: &mut Command, prompt: &str) -> io::Result<(Child, File, File)> {
    let mut input = tempfile::tempfile()?;
    input.write_all(prompt.as_bytes())?;
    input.rewind()?;
    let output = tempfile::tempfile()?;
    let diagnostic = tempfile::tempfile()?;
    command
        .stdin(input)
        .stdout(output.try_clone()?)
        .stderr(diagnostic.try_clone()?);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    Ok((command.spawn()?, output, diagnostic))
}

fn stop(child: &mut Child) -> io::Result<ExitStatus> {
    #[cfg(unix)]
    {
        use rustix::process::{kill_process_group, Pid, Signal};
        if kill_process_group(Pid::from_child(child), Signal::KILL).is_err() {
            child.kill()?;
        }
    }
    #[cfg(not(unix))]
    child.kill()?;
    child.wait()
}

/// Whether the worker's process group still has members once its leader
/// has been reaped. A member that left the group goes undetected.
#[cfg(unix)]
fn surviving(pid: u32) -> Option<String> {
    use rustix::io::Errno;
    use rustix::process::{test_kill_process_group, Pid};
    let group = Pid::from_raw(i32::try_from(pid).ok()?)?;
    for _ in 0..GRACE_POLLS {
        if test_kill_process_group(group) == Err(Errno::SRCH) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Some(format!(
        "process group {pid} still has members after the worker ended"
    ))
}

#[cfg(not(unix))]
fn surviving(_: u32) -> Option<String> {
    None
}

fn capture(mut output: File) -> io::Result<Vec<u8>> {
    output.rewind()?;
    let mut bytes = Vec::new();
    output.take(MAX_CAPTURE + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_CAPTURE {
        return Err(io::Error::other("worker output too large"));
    }
    Ok(bytes)
}

/// Run one configured CLI and deliver its observations in order.
/// `launch_detail` is recorded alongside the process id and must be safe
/// to persist. The adapter decodes bounded stdout after the child exits.
/// A cancelled process may still yield evidence of a partial result.
/// On Unix a process group outliving its leader ends the observations
/// with [`Event::Surviving`], even after a clean exit and a reply.
///
/// # Errors
///
/// Returns a sink error if an observation could not be recorded. Failures
/// of the worker itself are reported as events.
pub fn execute(
    command: &mut Command,
    prompt: &str,
    launch_detail: &str,
    timeout: Duration,
    cancel: &AtomicBool,
    emit: &mut dyn FnMut(Event) -> Result<(), String>,
    decode: impl FnOnce(&[u8]) -> Result<Vec<Event>, String>,
) -> Result<(), String> {
    let start = Instant::now();
    let (mut child, output, diagnostic) = match launch(command, prompt) {
        Ok(pair) => pair,
        Err(e) => return emit(Event::NotStarted(e.to_string())),
    };
    let pid = child.id();
    let launch = format!("pid={pid} {launch_detail}");
    if let Err(e) = emit(Event::Started(launch.clone())) {
        let e = format!("{e}, reconcile {launch}");
        return match stop(&mut child) {
            Ok(_) => match surviving(pid) {
                Some(survivors) => Err(format!("{e}, {survivors}")),
                None => Err(e),
            },
            Err(stop) => Err(format!("{e}, worker termination uncertain: {stop}")),
        };
    }
    let status = loop {
        let reason = if cancel.load(Ordering::Relaxed) {
            Event::Cancelled
        } else if start.elapsed() >= timeout {
            Event::Timeout
        } else if [&output, &diagnostic]
            .iter()
            .any(|f| f.metadata().is_ok_and(|m| m.len() > MAX_CAPTURE))
        {
            Event::Failure("worker output too large".into())
        } else {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                }
                Err(e) => Event::Failure(e.to_string()),
            }
        };
        let stopped = stop(&mut child);
        emit(reason)?;
        match stopped {
            Ok(status) => break status,
            Err(e) => return emit(Event::Failure(format!("worker termination uncertain: {e}"))),
        }
    };
    match capture(output)
        .map_err(|e| e.to_string())
        .and_then(|bytes| decode(&bytes))
    {
        Ok(events) => {
            let diagnostics = diagnostic.metadata().is_ok_and(|m| m.len() > 0);
            for mut event in events {
                if let Event::Failure(reason) = &mut event {
                    if diagnostics {
                        reason.push_str(
                            ", CLI wrote diagnostics, check installed options and sign-in locally",
                        );
                    }
                }
                emit(event)?;
            }
        }
        Err(e) => {
            let hint = if diagnostic.metadata().is_ok_and(|m| m.len() > 0) {
                "CLI wrote diagnostics, check installed options and sign-in locally"
            } else {
                "inspect the worker launch and installed CLI"
            };
            emit(Event::Failure(format!("{e}, {hint}")))?;
        }
    }
    emit(Event::Exited(status.code()))?;
    match surviving(pid) {
        Some(survivors) => emit(Event::Surviving(survivors)),
        None => Ok(()),
    }
}

/// Check a local client's sign-in status without retaining account details.
///
/// # Errors
///
/// The command failed, timed out or reported an unavailable account.
pub fn readiness(command: &mut Command, harness: &str) -> Result<(), String> {
    let mut evidence = Vec::new();
    execute(
        command,
        "",
        "status",
        Duration::from_secs(20),
        &AtomicBool::new(false),
        &mut |event| {
            evidence.push(event);
            Ok(())
        },
        |_| Ok(Vec::new()),
    )?;
    if matches!(&evidence[..], [Event::Started(_), Event::Exited(Some(0))]) {
        Ok(())
    } else {
        Err(format!(
            "cannot use {harness}, check the installed client and its sign-in status"
        ))
    }
}
