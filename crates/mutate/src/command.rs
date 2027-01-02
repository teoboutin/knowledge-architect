//! Runs one of the caller's commands, shows its output as it comes and keeps what a verdict needs.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use knowledge_architect_git::REPOSITORY_VARIABLES;

use crate::interrupt::Interrupt;
use crate::output::{Output, Stream};

/// How often the command is looked at.
const TICK: Duration = Duration::from_millis(10);
/// How long to go on reading once the command has ended. A process it left in the background can
/// hold its output open, and go on printing, for as long as it lives.
const LINGER: Duration = Duration::from_secs(1);
/// The same where the output still waits for whoever reads ours. The file holds the mutant
/// meanwhile, so this has an end too.
const PATIENCE: Duration = Duration::from_secs(10);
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

/// Runs `command` from `root` and shows `heading` above its output. An error says why there is no
/// result, as when the command cannot start. The heading is not shown then.
///
/// Hand over what belongs above the output, and do not print it before the call. The file can hold
/// the mutant already. A line of the caller's own would wait for a reader that has stalled, and
/// nothing would restore the file meanwhile, not even after a signal.
pub(crate) fn run(
    root: &Path,
    heading: &str,
    command: &[String],
    interrupt: &Interrupt,
) -> Result<Finished, String> {
    let cannot = |e: std::io::Error| format!("cannot run {:?}: {e}", command[0]);
    let mut child = Command::new(&command[0]);
    // The command is usually a test, and one that makes a repository would otherwise write into the
    // one that Git names for a hook. The gates do the same, see
    // `design@gates@gates-drop-git-repository-variables-and-rustc-bootstrap`.
    for variable in REPOSITORY_VARIABLES {
        child.env_remove(variable);
    }
    let mut child = child
        .env_remove("GIT_INDEX_FILE")
        .args(&command[1..])
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(cannot)?;
    let followed = follow(&mut child, heading, interrupt);
    if followed.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    followed.map_err(cannot)
}

fn follow(child: &mut Child, heading: &str, interrupt: &Interrupt) -> std::io::Result<Finished> {
    let shared = Arc::new(Shared {
        heading: heading.to_string(),
        ..Shared::default()
    });
    let mut readers = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        readers.push(read_apart(stdout, Stream::Out, &shared)?);
    }
    if let Some(stderr) = child.stderr.take() {
        readers.push(read_apart(stderr, Stream::Err, &shared)?);
    }

    let mut ended: Option<(ExitStatus, Instant)> = None;
    let mut asked_to_stop = None;
    let mut was_showing = false;
    // This loop never writes, so that nobody who reads our output slowly can delay the restore.
    let (end, cut_short) = loop {
        if ended.is_none() {
            ended = child.try_wait()?.map(|status| (status, Instant::now()));
        }
        if interrupt.received() {
            let since = *asked_to_stop.get_or_insert_with(Instant::now);
            if ended.is_none() && since.elapsed() > GRACE {
                // Ctrl-C reaches the command too. A signal sent to this process alone does not.
                let _ = child.kill();
                child.wait()?;
                break (End::Interrupted, true);
            }
            if ended.is_some() {
                break (End::Interrupted, true);
            }
        }
        // Between two pieces a reader shows nothing for an instant, so one look is not enough.
        let showing = shared.showing.load(Ordering::SeqCst) > 0;
        let waits_for_our_reader = showing || was_showing;
        was_showing = showing;
        if let Some((status, at)) = ended {
            if readers.iter().all(JoinHandle::is_finished) {
                break (End::from(status), false);
            }
            let limit = if waits_for_our_reader {
                PATIENCE
            } else {
                LINGER
            };
            if at.elapsed() > limit {
                break (End::from(status), waits_for_our_reader);
            }
        }
        std::thread::sleep(TICK);
    };
    shared.stop.store(true, Ordering::SeqCst);
    let mut output = std::mem::take(&mut *shared.output());
    output.finish(cut_short);
    Ok(Finished { end, output })
}

/// What the readers and the run tell each other.
#[derive(Default)]
struct Shared {
    heading: String,
    heading_shown: OnceLock<()>,
    output: Mutex<Output>,
    /// How many readers are writing to our own output, which can wait for whoever reads it.
    showing: AtomicUsize,
    /// Nobody needs the rest.
    stop: AtomicBool,
}

impl Shared {
    fn output(&self) -> MutexGuard<'_, Output> {
        self.output.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes to our own output, and counts as showing for as long as that takes.
    fn showing(&self, write: impl FnOnce()) {
        self.showing.fetch_add(1, Ordering::SeqCst);
        write();
        self.showing.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Reads `from` in a thread of its own and passes it on. The next piece is read only once this one
/// is written, so a command that prints faster than anyone reads has to wait, as it would without
/// us, and nothing piles up in memory.
fn read_apart(
    mut from: impl Read + Send + 'static,
    stream: Stream,
    shared: &Arc<Shared>,
) -> std::io::Result<JoinHandle<()>> {
    let shared = Arc::clone(shared);
    std::thread::Builder::new().spawn(move || {
        // Whichever reader comes second waits here, so the heading is above all of the output.
        shared.showing(|| {
            shared
                .heading_shown
                .get_or_init(|| show(Stream::Out, shared.heading.as_bytes()));
        });
        let mut buffer = [0; 8192];
        while !shared.stop.load(Ordering::SeqCst) {
            match from.read(&mut buffer) {
                Ok(0) => return,
                Ok(n) => {
                    shared.output().take(stream, &buffer[..n]);
                    shared.showing(|| show(stream, &buffer[..n]));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return,
            }
        }
    })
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
