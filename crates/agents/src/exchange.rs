use super::*;

/// A continuation requires a native identity confirmed by the selected provider.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Conversation {
    /// A new context. A provider may reserve a handle during preparation.
    Start,
    /// Resume this specific conversation. No implicit replacement is allowed.
    Continue(Binding),
}

/// What is known about a native context before the next exchange.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    /// Harness namespace.
    pub harness: String,
    /// Locally allocated name, if any.
    pub requested: Option<String>,
    /// Identifier actually observed from this harness.
    pub confirmed: Option<String>,
    /// Provider location needed for lookup, if any.
    pub location: Option<PathBuf>,
}

impl Conversation {
    /// Resolve a continuation without guessing a thread from local history.
    ///
    /// # Errors
    /// The harness or handle disagrees, is missing or is unconfirmed.
    pub fn handle(&self, harness: &str) -> Result<Option<&str>, String> {
        let Self::Continue(binding) = self else {
            return Ok(None);
        };
        if let Some(id) = binding.confirmed.as_deref() {
            if binding.harness == harness
                && !id.trim().is_empty()
                && !id.starts_with('-')
                && !id.contains('\0')
                && binding
                    .requested
                    .as_deref()
                    .is_none_or(|requested| requested == id)
            {
                return Ok(Some(id));
            }
        }
        Err("no matching confirmed handle. Inspect the conversation or explicitly start a replacement with selected evidence".into())
    }
}

/// A prepared local command contains only explicit environment changes.
/// Rebuild it on every attempt with the currently leased paths.
pub struct Prepared {
    /// Unspawned program, arguments, working directory and environment changes.
    pub command: Command,
    /// Exact text to supply on standard input.
    pub input: String,
    /// Session expected on the wire, where known.
    pub expected: Option<String>,
    /// Provider-specific interpretation of output.
    pub decoder: Box<dyn Decoder>,
}

/// Provider protocol for one invocation.
pub trait Decoder {
    /// Consume one complete JSON record.
    fn record(&mut self, line: &[u8]) -> Vec<Event>;
    /// Report any missing final events.
    fn finish(&mut self) -> Vec<Event>;

    /// Decode a completed capture with the same logic used for live records.
    fn complete(&mut self, bytes: &[u8]) -> Vec<Event> {
        let mut events = Vec::new();
        for line in bytes.split(|&b| b == b'\n') {
            if !line.trim_ascii().is_empty() {
                events.extend(self.record(line));
            }
        }
        events.extend(self.finish());
        events
    }
}

/// First nonblank line used to ask the main session for judgement.
pub const QUESTION: &str = "[klarch:question]";

/// Interpretation of a worker's exact delivered text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reply<'a> {
    /// No intervention marker. The consumer judges usefulness and validity.
    Text(&'a str),
    /// The first nonblank line asks for intervention.
    Question {
        /// Full unmodified answer.
        original: &'a str,
        /// Material after the marker.
        body: &'a str,
    },
    /// Damaged marker or missing body. Retain the original for inspection.
    Ambiguous(&'a str),
}

/// Interpret the first nonblank line only. A quoted example later in the
/// report has no bearing on whether intervention is requested.
pub fn interpret(original: &str) -> Reply<'_> {
    let trimmed = original.trim_start();
    let (line, body) = trimmed.split_once('\n').unwrap_or((trimmed, ""));
    let first = line.trim_end();
    if first == QUESTION && !body.trim().is_empty() {
        Reply::Question { original, body }
    } else if first.is_empty() || first.to_ascii_lowercase().starts_with("[klarch") {
        Reply::Ambiguous(original)
    } else {
        Reply::Text(original)
    }
}
