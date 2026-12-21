//! Local investigative worker adapter for the unmodified Claude Code CLI.
//! The caller owns scratch, session evidence and any recovery decisions.
#![warn(unreachable_pub)]

const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// The Component directory supplied to the checker under
/// `design@check@checker-directories-are-compiled-in`.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The crate directory at build time, used to detect a different checkout
/// under `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The package name declared by this crate.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");

mod wire;

/// Replay a supervised capture without constructing or launching another command.
pub fn decoder(expected: Option<String>) -> Box<dyn knowledge_architect_agents::Decoder> {
    Box::new(wire::Stream::new(expected))
}

#[cfg(test)]
use knowledge_architect_agents::Event;
use knowledge_architect_agents::{Backend, Prepared, WorkerRequest};
use std::path::PathBuf;
use std::process::Command;
#[cfg(test)]
use std::sync::atomic::AtomicBool;

/// A separately installed Claude Code executable. Authentication remains
/// entirely within the CLI. This adapter does not read or forward tokens.
pub struct Claude {
    /// Absolute path or a command name resolved on the host PATH.
    pub executable: PathBuf,
    /// Optional model chosen for this assignment.
    pub model: Option<String>,
}

#[cfg(test)]
type Sink<'a> = dyn FnMut(Event) -> Result<(), String> + 'a;

/// Local investigation and web research tools, both offered and allowed.
const TOOLS: &str = "Read,Glob,Grep,Bash,Edit,Write,WebSearch,WebFetch";

fn command(backend: &Claude, request: &WorkerRequest, id: &str) -> Command {
    let mut command = Command::new(&backend.executable);
    request.environment.apply(&mut command);
    command.env("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1").args([
        "-p",
        "--verbose",
        "--system-prompt",
        "You are an independent worker. Follow the provided assignment and reply format.",
        "--output-format",
        "stream-json",
        if matches!(
            request.conversation,
            knowledge_architect_agents::Conversation::Start
        ) {
            "--session-id"
        } else {
            "--resume"
        },
        id,
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--setting-sources",
        "",
        "--permission-mode",
        "dontAsk",
        "--tools",
        TOOLS,
        "--allowedTools",
        TOOLS,
    ]);
    for dir in request.environment.writable() {
        command.arg("--add-dir").arg(dir);
    }
    if let Some(model) = &backend.model {
        command.arg(format!("--model={model}"));
    }
    command
}

#[cfg(test)]
fn execute(
    command: &mut Command,
    prompt: &str,
    id: &str,
    timeout: std::time::Duration,
    cancel: &AtomicBool,
    emit: &mut Sink<'_>,
) -> Result<(), String> {
    knowledge_architect_agents::process::execute(
        command,
        prompt,
        &format!("requested-session={id}"),
        timeout,
        cancel,
        emit,
        |bytes| {
            Ok(knowledge_architect_agents::Decoder::complete(
                &mut wire::Stream::new(Some(id.into())),
                bytes,
            ))
        },
    )
}

impl Backend for Claude {
    fn target(&self, _: &str) -> knowledge_architect_agents::Target {
        knowledge_architect_agents::Target {
            harness: "claude".into(),
            model: self.model.clone(),
        }
    }

    fn preflight(&self, _: &str) -> Result<(), String> {
        knowledge_architect_agents::process::readiness(
            Command::new(&self.executable).args(["auth", "status"]),
            "claude",
        )
    }

    fn prepare(&self, request: &WorkerRequest) -> Result<Prepared, String> {
        request.validate()?;
        if !self.executable.is_absolute()
            && self.executable.file_name() != Some(self.executable.as_os_str())
        {
            return Err("use a command name or absolute executable path".into());
        }
        if request.target != self.target(&request.role) {
            return Err("worker target changed".into());
        }
        let resume = request.conversation.handle(&request.target.harness)?;
        let id = resume
            .map(str::to_owned)
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let command = command(self, request, &id);
        let expected = Some(id);
        Ok(Prepared {
            command,
            input: request.prompt(),
            decoder: decoder(expected.clone()),
            expected,
        })
    }
}

#[cfg(test)]
mod tests;
