//! An invocation is scoped to one delivery. Saving its observations is
//! best effort. A failure to journal never changes the command's result.
use super::journal::context;
use knowledge_architect_journal::{Context, Event, Journal};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

pub(super) struct Invocation {
    journal: Journal,
    context: Context,
    key: String,
}

impl Invocation {
    fn begin(root: &Path, channel: &str, arguments: Value) -> Option<Self> {
        let mut journal = Journal::open(root).ok()?;
        let key = journal.identity().ok()?;
        let mut context = context();
        context.invocation = Some(key.clone());
        if channel == "mcp" {
            context.call = None;
        }
        let event = Event::Request {
            channel: channel.into(),
            arguments,
            cwd: std::env::current_dir().ok()?.display().to_string(),
            checkout: root.display().to_string(),
            version: env!("CARGO_PKG_VERSION").into(),
        };
        journal.append(&key, &context, &event).ok()?;
        Some(Self {
            journal,
            context,
            key,
        })
    }

    pub(super) fn cli(root: &Path) -> Option<Self> {
        let arguments = std::env::args_os()
            .skip(1)
            .map(|s| s.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        Self::begin(root, "cli", json!(arguments))
    }

    #[cfg(target_os = "linux")]
    pub(super) fn mcp(root: &Path, name: &str, args: &Value) -> Option<Self> {
        Self::begin(root, "mcp", json!({"tool":name,"arguments":args}))
    }

    #[cfg(target_os = "linux")]
    pub(super) fn bind(&mut self, operation: &str) {
        self.context.operation = Some(operation.to_owned());
    }

    pub(super) fn finish(
        mut self,
        output: String,
        diagnostic: String,
        write_failure: Option<String>,
    ) {
        let key = format!("{}/response", self.key);
        let _ = self.journal.append(
            &key,
            &self.context,
            &Event::Response {
                output,
                diagnostic,
                write_failure,
            },
        );
    }
}

// Capture the intended bytes even when stdout closes partway through.
// Return ordinary errors to the embedding program for its usual diagnostic.
pub(super) fn deliver(
    invocation: Option<Invocation>,
    output: String,
    result: Result<ExitCode, String>,
) -> Result<ExitCode, String> {
    let delivery = if output.is_empty() {
        Ok(())
    } else {
        let mut stdout = io::stdout().lock();
        stdout
            .write_all(output.as_bytes())
            .and_then(|()| stdout.flush())
    };
    let diagnostic = match &delivery {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => String::new(),
        Err(e) => format!("error: cannot write to stdout: {e}\n"),
        Ok(()) => result
            .as_ref()
            .err()
            .map(|e| format!("error: {e}\n"))
            .unwrap_or_default(),
    };
    if let Some(invocation) = invocation {
        invocation.finish(
            output,
            diagnostic.clone(),
            delivery.as_ref().err().map(ToString::to_string),
        );
    }
    if delivery.is_err() {
        let _ = io::stderr().write_all(diagnostic.as_bytes());
        return Ok(ExitCode::from(2));
    }
    result
}

pub(super) fn query(
    root: &Path,
    run: impl FnOnce() -> Result<ExitCode, String>,
) -> Result<ExitCode, String> {
    let Some(invocation) = Invocation::cli(root) else {
        return run();
    };
    let (result, output) = knowledge_architect_query::collect_output(run);
    deliver(Some(invocation), output, result)
}
