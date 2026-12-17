//! Shared request validation and results. Neither transport parses prose to
//! identify a Work, a pending question or a continuation.
mod server;
pub use server::mcp;

use super::{
    output, GroundArgs, GuidanceArgs, InspectArgs, Manifest, OrientArgs, ResolveArgs, ResumeArgs,
    VerificationArgs,
};
use knowledge_architect_methodology::{Cursor, Delivery};
use knowledge_architect_work::{Work, WorkId};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Request {
    Review(VerificationArgs),
    Audit(VerificationArgs),
    Resolve(ResolveArgs),
    Orient(OrientArgs),
    Inspect(InspectArgs),
    Guidance(GuidanceArgs),
    Ground(GroundArgs),
    Resume(ResumeArgs),
}

pub(super) struct Page {
    pub delivery: Delivery,
    pub question: bool,
    pub warnings: Vec<String>,
}

impl Page {
    pub(super) fn for_work(mut self, work: &Work) -> Self {
        self.question = work
            .operations()
            .iter()
            .any(|op| !op.cancelled() && op.questions().next().is_some());
        self
    }
}

struct Response {
    work: Option<WorkId>,
    outcome: Result<Page, String>,
}

fn position(cursor: &Cursor) -> String {
    format!("{}:{}@{}", cursor.artifact, cursor.unit, cursor.offset)
}

// Do not echo an entire rejected argument or underlying tool output.
pub(super) fn diagnostic(message: &str) -> String {
    const LIMIT: usize = 2048;
    if message.len() <= LIMIT {
        return message.to_owned();
    }
    format!(
        "{}… [diagnostic truncated]",
        &message[..message.floor_char_boundary(LIMIT)]
    )
}

impl Response {
    fn envelope(&self, build: &str) -> Value {
        let (status, text, cursor, next, warnings) = match &self.outcome {
            Ok(p) => (
                if p.question { "question" } else { "ok" },
                p.delivery.text.clone(),
                Some(position(&p.delivery.start)),
                p.delivery.next.as_ref().map(position),
                p.warnings.as_slice(),
            ),
            Err(e) => ("blocked", diagnostic(e), None, None, &[][..]),
        };
        let mut bounded = warnings
            .iter()
            .take(4)
            .map(|w| diagnostic(w))
            .collect::<Vec<_>>();
        if warnings.len() > bounded.len() {
            bounded.push(format!(
                "{} further warnings. Inspect worker receipts and pool leases.",
                warnings.len() - bounded.len()
            ));
        }
        json!({"version":1,"status":status,"text":text,"cursor":cursor,"next":next,"build":build,"work":self.work,"warnings":bounded})
    }
}

impl Request {
    pub(super) fn validate(&self) -> Result<(), String> {
        match self {
            Self::Review(a) | Self::Audit(a) => a.validate(),
            Self::Resolve(a) => a.validate(),
            Self::Orient(a) => a.validate(),
            Self::Inspect(a) => a.validate(),
            Self::Guidance(a) => a.validate(),
            Self::Ground(a) => a.validate().map(drop),
            Self::Resume(a) => a.validate(),
        }
    }

    fn execute(self, manifest: &Manifest, checker: &[&Path]) -> Response {
        let mut work = None;
        let outcome = match self {
            Self::Review(a) => a.run(manifest, checker, &mut work, false),
            Self::Audit(a) => a.run(manifest, checker, &mut work, true),
            Self::Resolve(a) => a.run(manifest.root(), &mut work),
            Self::Orient(a) => a.run(manifest.root()),
            Self::Inspect(a) => a.run(manifest.root(), &mut work),
            Self::Guidance(a) => a.run(manifest.root()),
            Self::Ground(a) => a.run(manifest, checker, &mut work),
            Self::Resume(a) => a.run(manifest, checker, &mut work),
        };
        Response { work, outcome }
    }

    pub(super) fn cli(self, manifest: &Manifest, checker: &[&Path]) -> Result<ExitCode, String> {
        let machine = match &self {
            Self::Review(a) | Self::Audit(a) => a.json,
            Self::Resolve(a) => a.json,
            Self::Orient(a) => a.json,
            Self::Inspect(a) => a.json,
            Self::Guidance(a) => a.json,
            Self::Ground(a) => a.json,
            Self::Resume(a) => a.json,
        };
        let build = machine.then(server::build).transpose()?;
        let response = self.execute(manifest, checker);
        if let Some(build) = build {
            output::write(format_args!("{}\n", response.envelope(&build)));
            return Ok(if response.outcome.is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            });
        }
        let page = response.outcome?;
        for warning in page.warnings {
            let _ = writeln!(std::io::stderr(), "warning: {warning}");
        }
        output::write(format_args!("{}\n", page.delivery.text));
        Ok(ExitCode::SUCCESS)
    }
}
