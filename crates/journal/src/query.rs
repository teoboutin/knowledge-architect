//! Select originals through their disposable index. Keep sessionless
//! observations out of the default family view.
use super::*;
use regex::Regex;
use rusqlite::params;

/// One explicit population. Discovery never ranges over every project.
#[derive(Clone, Debug)]
pub enum Scope {
    /// One native family, including associated workers.
    Family(String),
    /// No reliable native family identifier.
    Manual,
    /// All attempts of an identified operation.
    Operation(String),
    /// One supervised attempt, including descendants.
    Worker(String),
}

/// Filters on an identified population.
pub struct Selection {
    /// Family, worker, operation or explicitly sessionless observations.
    pub scope: Scope,
    /// Include records published no later than this local sequence.
    pub through: Option<i64>,
    /// Optional event type, for example report or note.
    pub kind: Option<String>,
    /// One outer call.
    pub call: Option<String>,
    /// Literal or regular expression over rendered evidence.
    pub pattern: Option<Regex>,
}

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Missing artifacts limit search coverage without suppressing other results.
#[derive(Default)]
pub struct Matches {
    /// Records matching the selection.
    pub records: Vec<Record>,
    /// Unsearchable original bytes, by observation id.
    pub gaps: Vec<(i64, String)>,
}

fn contains(value: &serde_json::Value, re: &Regex) -> bool {
    use serde_json::Value;
    match value {
        Value::Array(values) => values.iter().any(|v| contains(v, re)),
        Value::Object(values) => values.values().any(|v| contains(v, re)),
        Value::String(s) => re.is_match(s),
        _ => false,
    }
}

impl Journal {
    fn matches(&self, event: &Event, re: &Regex) -> Result<bool, String> {
        let file = match event {
            Event::Worker {
                observation: WorkerEvent::Report { file } | WorkerEvent::Prompt { file },
                ..
            } => Some(file),
            Event::Worker {
                observation: WorkerEvent::Assignment { brief, .. },
                ..
            } => {
                let bytes = self.read(brief)?;
                return Ok(contains(
                    &serde_json::from_slice(&bytes).map_err(error)?,
                    re,
                ));
            }
            _ => None,
        };
        if let Some(file) = file {
            return Ok(re.is_match(&String::from_utf8_lossy(&self.read(file)?)));
        }
        Ok(contains(&serde_json::to_value(event).map_err(error)?, re))
    }

    /// Select matching records in publication order.
    ///
    /// # Errors
    /// SQLite, decoding or evidence retrieval failed.
    pub fn select(&self, filter: &Selection) -> Result<Matches, String> {
        let (field, value) = match &filter.scope {
            Scope::Family(f) => ("family", Some(f)),
            Scope::Worker(w) => ("worker", Some(w)),
            Scope::Operation(o) => ("operation", Some(o)),
            Scope::Manual => ("worker IS NULL AND family", None),
        };
        let sql = format!(
            "SELECT seq FROM listing WHERE project=?1 AND {field} IS ?2
             AND (?3 IS NULL OR seq<=?3)
             AND (?4 IS NULL OR kind=?4 OR (kind='worker' AND
                 (SELECT event FROM entries WHERE entries.seq=listing.seq) ->> '$.observation.type'=?4))
             AND (?5 IS NULL OR (call=?5 AND worker IS ?6)) ORDER BY seq"
        );
        let ids = self
            .db
            .prepare(&sql)
            .map_err(error)?
            .query_map(
                params![
                    self.location.prefix(),
                    value,
                    filter.through,
                    filter.kind,
                    filter.call,
                    match &filter.scope {
                        Scope::Worker(w) => Some(w),
                        _ => None,
                    }
                ],
                |r| r.get(0),
            )
            .map_err(error)?
            .collect::<Result<Vec<i64>, _>>()
            .map_err(error)?;
        let mut found = Matches::default();
        for id in ids {
            let record = self.get(id)?.ok_or("missing journal original")?;
            if let Some(re) = &filter.pattern {
                match self.matches(&record.event, re) {
                    Ok(true) => (),
                    Ok(false) => continue,
                    Err(reason) => {
                        found.gaps.push((id, reason));
                        continue;
                    }
                }
            }
            found.records.push(record);
        }
        Ok(found)
    }

    /// Show original worker material after verifying its immutable address.
    /// The invocation and tool metadata remain distinct from authored text.
    ///
    /// # Errors
    /// Serialization failed or the referenced content is missing or damaged.
    pub fn detail(&self, record: &Record) -> Result<String, String> {
        let mut text = serde_json::to_string_pretty(record).map_err(error)?;
        let file = match &record.event {
            Event::Worker {
                observation:
                    WorkerEvent::Report { file }
                    | WorkerEvent::Prompt { file }
                    | WorkerEvent::Assignment { brief: file, .. },
                ..
            } => file,
            _ => return Ok(text),
        };
        let bytes = match self.read(file) {
            Ok(bytes) => bytes,
            Err(reason) => return Ok(format!("{text}\nGap retrieving original: {reason}")),
        };
        let path = self
            .location
            .directory()
            .join("artifacts")
            .join(file.digest());
        text.push_str(&format!(
            "\nOriginal {}\n{}",
            path.display(),
            String::from_utf8_lossy(&bytes)
        ));
        Ok(text)
    }

    /// Identify other observations of this invocation, call, attempt or
    /// operation. Shared family alone is not evidence of such a relationship.
    ///
    /// # Errors
    /// Database read or decoding failure.
    pub fn related(&self, record: &Record, through: Option<i64>) -> Result<Vec<Record>, String> {
        let c = &record.context;
        let mut stmt = self
            .db
            .prepare(
                "SELECT seq FROM listing WHERE project=?1 AND seq<>?2 AND (?3 IS NULL OR seq<=?3)
             AND (operation=?4 OR worker=?5 OR invocation=?6 OR (family=?7 AND worker IS ?5 AND call=?8))
             ORDER BY seq",
            )
            .map_err(error)?;
        let rows = stmt
            .query_map(
                params![
                    self.location.prefix(),
                    record.id,
                    through,
                    c.operation,
                    c.worker,
                    c.invocation,
                    c.family,
                    c.call
                ],
                |r| r.get(0),
            )
            .map_err(error)?;
        rows.map(|id| {
            self.get(id.map_err(error)?)?
                .ok_or("missing journal original".into())
        })
        .collect()
    }
}
