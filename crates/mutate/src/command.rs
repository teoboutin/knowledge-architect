//! Runs one of the caller's commands, shows its output as it comes and keeps what a verdict needs.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use crate::interrupt::Interrupt;
use crate::output::{Output, Stream};

/// How often a silent command is looked at.
const TICK: Duration = Duration::from_millis(10);
/// How long to go on reading once the command has ended. A process it left in the background can
/// hold its output open for as long as it lives.
const LINGER: Duration = Duration::from_secs(1);
/// How long the command may take to end by itself after an interruption.
const GRACE: Duration = Duration::from_millis(500);

/// How a command ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum End {
    Success,
    /// With the exit status in words, such as `exit status 101`.
    Failure(String),
    /// Ended by a signal, such as `signal 9 (SIGKILL)`. Only Unix says so.
    Signal(String),
    /// This run was interrupted meanwhile.
    Interrupted,
}

impl From<ExitStatus> for End {
    fn from(status: ExitStatus) -> Self {
        let words = status.to_string().replacen(": ", " ", 1);
        match status.code() {
            Some(0) => End::Success,
            Some(_) => End::Failure(words),
            None => End::Signal(words),
        }
    }
}

pub(crate) struct Finished {
    pub(crate) end: End,
    pub(crate) output: Output,
}

/// Runs `command` from `root`. An error says why there is no result, as when it cannot start.
pub(crate) fn run(
    root: &Path,
    command: &[String],
    interrupt: &Interrupt,
) -> Result<Finished, String> {
    let cannot = |e: std::io::Error| format!("cannot run {:?}: {e}", command[0]);
    let mut child = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(cannot)?;
    let followed = follow(&mut child, interrupt);
    if followed.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    followed.map_err(cannot)
}

fn follow(child: &mut Child, interrupt: &Interrupt) -> std::io::Result<Finished> {
    let (sender, chunks) = channel();
    if let Some(stdout) = child.stdout.take() {
        read_apart(stdout, Stream::Out, sender.clone())?;
    }
    if let Some(stderr) = child.stderr.take() {
        read_apart(stderr, Stream::Err, sender.clone())?;
    }
    drop(sender);

    let mut output = Output::default();
    let mut open = true;
    let mut status = None;
    let mut last_event = Instant::now();
    let mut asked_to_stop = None;
    let end = loop {
        match chunks.recv_timeout(TICK) {
            Ok((stream, bytes)) => {
                show(stream, &bytes);
                output.take(stream, &bytes);
                last_event = Instant::now();
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                open = false;
                if status.is_none() {
                    std::thread::sleep(TICK);
                }
            }
        }
        if status.is_none() {
            status = child.try_wait()?;
            last_event = if status.is_some() {
                Instant::now()
            } else {
                last_event
            };
        }
        if interrupt.received() {
            let since = *asked_to_stop.get_or_insert_with(Instant::now);
            if status.is_none() && since.elapsed() > GRACE {
                // Ctrl-C reaches the command too. A signal sent to this process alone does not.
                let _ = child.kill();
                status = Some(child.wait()?);
            }
            if status.is_some() {
                break End::Interrupted;
            }
        }
        if let Some(status) = status {
            if !open || last_event.elapsed() > LINGER {
                break End::from(status);
            }
        }
    };
    output.finish();
    Ok(Finished { end, output })
}

/// Reads `from` in a thread of its own, so that a slow reader of our output never keeps the
/// command waiting.
fn read_apart(
    mut from: impl Read + Send + 'static,
    stream: Stream,
    to: Sender<(Stream, Vec<u8>)>,
) -> std::io::Result<()> {
    std::thread::Builder::new().spawn(move || {
        let mut buffer = [0; 8192];
        loop {
            match from.read(&mut buffer) {
                Ok(0) => return,
                Ok(n) => {
                    if to.send((stream, buffer[..n].to_vec())).is_err() {
                        return;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return,
            }
        }
    })?;
    Ok(())
}

/// Passes the bytes on. A reader that has gone away must not stop the run before it restores.
fn show(stream: Stream, bytes: &[u8]) {
    let _ = match stream {
        Stream::Out => {
            let mut out = std::io::stdout().lock();
            out.write_all(bytes).and_then(|()| out.flush())
        }
        Stream::Err => std::io::stderr().write_all(bytes),
    };
}
