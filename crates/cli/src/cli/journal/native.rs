//! Read a family source up to the exact prefix recorded for a review.
//! Nothing discovered later is silently counted as available then.
use super::{context, variable};
use knowledge_architect_transcript::{Actor, Event, Native, Position, Source, Tail};

fn find(family: &str) -> Result<Source, String> {
    let (provider, id) = family
        .split_once('=')
        .ok_or("expected provider-qualified family")?;
    let native = match provider {
        "CLAUDE_CODE_SESSION_ID" => Native::Claude,
        "CODEX_THREAD_ID" => Native::Codex,
        _ => return Err("unknown native family".into()),
    };
    Source::find(native, id)?.ok_or("native source unavailable".into())
}

#[cfg(target_os = "linux")]
pub(in crate::cli) fn boundary(family: &str) -> Option<String> {
    serde_json::to_string(&find(family).ok()?.mark().ok()?).ok()
}

#[derive(clap::Args, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extract {
    /// Exact provider-qualified family. Defaults to the current session family.
    #[arg(long)]
    family: Option<String>,
    /// First source line, starting at one.
    #[arg(long, default_value_t = 1)]
    #[serde(default = "first")]
    from: usize,
    /// Last source line, inclusive.
    #[arg(long)]
    to: Option<usize>,
    /// Focus on owner and agent messages, with interruption and compaction markers.
    #[arg(long)]
    #[serde(default)]
    conversation: bool,
    /// Include these tool calls and their results by native call id.
    #[arg(long)]
    #[serde(default)]
    tool: Vec<String>,
    /// Read beyond the review boundary or from a newly discovered source.
    #[arg(long)]
    #[serde(default)]
    pub(super) latest: bool,
}

fn first() -> usize {
    1
}

impl Extract {
    pub(super) fn render(&self) -> Result<String, String> {
        let ctx = context();
        let family = self
            .family
            .as_ref()
            .or(ctx.family.as_ref())
            .ok_or("unknown session. Supply --family")?;
        if self.from == 0 || self.to.is_some_and(|end| end < self.from) {
            return Err("invalid source range".into());
        }
        let frozen =
            !self.latest && ctx.worker.is_some() && variable("KLARCH_JOURNAL_THROUGH").is_some();
        let source = find(family)?;
        let snapshot = if frozen {
            let boundary = variable("KLARCH_NATIVE_THROUGH")
                .filter(|_| Some(family) == ctx.family.as_ref())
                .ok_or(
                    "no position for this source at dispatch. Use --latest for later evidence",
                )?;
            let position: Position = serde_json::from_str(&boundary).map_err(|e| e.to_string())?;
            source.through(&position)?
        } else {
            source.read(None, false)?
        };
        let scope = if frozen {
            "at review dispatch"
        } else {
            "at extraction"
        };
        let mut text=format!("Selected historical observations from {family} {scope}. Other source lines and unselected tools are omitted.\n");
        let end = serde_json::to_string(&snapshot.next).map_err(|e| e.to_string())?;
        text.push_str(&format!("\nNative prefix `{end}`\nA request alone does not establish that a tool ran or succeeded.\n"));
        for gap in snapshot.gaps {
            text.push_str(&format!("\nGap: {gap}\n"));
        }
        if snapshot.tail != Tail::Complete {
            text.push_str(&format!("\nIncomplete tail: {:?}\n", snapshot.tail));
        }
        let mut excluded = 0;
        if self.conversation {
            text.push_str("Conversation view. Attribution follows the source and does not prove display. Omit --conversation to inspect context and uncertain messages.\n");
        }
        let mut skipped = 0;
        let mut shown = 0;
        for row in snapshot.events {
            if row.line < self.from || self.to.is_some_and(|end| row.line > end) {
                continue;
            }
            let body = match &row.evidence.event {
                Event::Tool { .. } => {
                    if !row
                        .tool_id
                        .as_ref()
                        .is_some_and(|id| self.tool.contains(id))
                    {
                        skipped += 1;
                        continue;
                    }
                    serde_json::to_string_pretty(&row.evidence.event).map_err(|e| e.to_string())?
                }
                Event::Message if matches!(row.evidence.actor, Actor::Agent | Actor::Owner) => {
                    row.text
                }
                Event::Compaction if self.conversation => "[compaction]".to_string(),
                Event::Notice(kind) if kind == "interrupt" => row.text,
                _ if self.conversation => {
                    excluded += 1;
                    continue;
                }
                _ => row.text,
            };
            shown += 1;
            text.push_str(&format!(
                "\n### L{}.{} · {:?} · {}\n\n",
                row.line,
                row.item,
                row.evidence.actor,
                row.timestamp.as_deref().unwrap_or("time unknown")
            ));
            if let Some(id) = row.tool_id {
                text.push_str(&format!("Call {id}\n\n"));
            }
            for line in body.split('\n') {
                text.push_str(&format!("> {line}\n"));
            }
        }
        text.push_str(&format!(
            "\n{shown} observations selected. {skipped} tool observations omitted in range.\n"
        ));
        if excluded > 0 {
            text.push_str(&format!(
                "{excluded} context or unattributed observations omitted.\n"
            ));
        }
        text.push_str("Use --from and --to with inclusive native line numbers to inspect adjacent exchanges.\n");
        Ok(text)
    }
}
