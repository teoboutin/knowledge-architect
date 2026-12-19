//! An optional per-entry worksheet. Ordinary investigations need only a text reply.
use super::*;
use knowledge_architect_agents::OutputFile;
use std::collections::BTreeSet;

/// The complete assignment for one worksheet. Only the correspondence of
/// sections to selected records is mechanically verifiable.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Worksheet {
    /// Canonical references in selection order.
    pub ids: Vec<String>,
    /// Earlier draft to edit when explicitly continuing this assignment.
    pub draft: Option<Artifact>,
}

impl Worksheet {
    /// Give the worker a section per entry and its exact local check command.
    pub fn file(&self, check: String) -> OutputFile {
        OutputFile {
            path: "classification.md".into(),
            template: Some(
                self.ids
                    .iter()
                    .map(|id| format!("## {id}\n\n"))
                    .collect::<String>()
                    .into_bytes(),
            ),
            check,
        }
    }

    /// Check the original assignment without interpreting the worker's judgements.
    ///
    /// # Errors
    /// Malformed UTF-8, unknown, missing, repeated or empty sections.
    pub fn validate(&self, bytes: &[u8]) -> Result<(), Vec<String>> {
        let text = std::str::from_utf8(bytes).map_err(|e| vec![e.to_string()])?;
        let mut expected = self.ids.iter().map(String::as_str).collect::<BTreeSet<_>>();
        let mut errors = vec![];
        let mut empty = None;
        let mut started = false;
        for line in text.lines() {
            if let Some(id) = line.strip_prefix("## ").map(str::trim) {
                if let Some(previous) = empty.take() {
                    errors.push(format!("empty section for {previous}"));
                }
                if !expected.remove(id) {
                    errors.push(format!("unexpected or repeated section {id}"));
                }
                empty = Some(id);
                started = true;
            } else if !line.trim().is_empty() {
                if !started {
                    errors.push("start with the first ## entry heading".into());
                    started = true;
                }
                empty = None;
            }
        }
        if let Some(last) = empty {
            errors.push(format!("empty section for {last}"));
        }
        errors.extend(
            expected
                .into_iter()
                .map(|id| format!("missing section {id}")),
        );
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

impl Worksheet {
    /// Use the same byte limit and file handling for the local check and capture.
    ///
    /// # Errors
    /// Missing file, modified assignment or incomplete classification.
    pub fn check_local(dir: &std::path::Path, digest: &str) -> Result<(), String> {
        let bytes = std::fs::read(dir.join("assignment.json")).map_err(|e| e.to_string())?;
        if Artifact::of(&bytes).digest() != digest {
            return Err("assignment changed".into());
        }
        let worksheet: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let file = worksheet.file("local".into());
        file.collect(dir, knowledge_architect_agents::DRAFT_LIMIT, |b| {
            worksheet.validate(b)
        })?
        .verdict
        .map_err(|errors| errors.join("\n"))
    }

    #[cfg(target_os = "linux")]
    pub(super) fn prepare(
        &self,
        db: &mut Store,
        runner: &knowledge_architect_execution::supervision::Runner,
        dir: &std::path::Path,
        prefix: &[&str],
    ) -> Result<OutputFile, String> {
        use std::fs;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        fs::write(dir.join("assignment.json"), &bytes).map_err(|e| e.to_string())?;
        fs::copy("/proc/self/exe", dir.join("klarch-check")).map_err(|e| e.to_string())?;
        let mut check = "./klarch-check".to_string();
        for arg in prefix {
            check.push_str(&format!(" '{}'", arg.replace('\'', "'\"'\"'")));
        }
        check.push_str(&format!(
            " internal-check {}",
            Artifact::of(&bytes).digest()
        ));
        let file = self.file(check);
        let draft = self.draft.as_ref().map(|id| db.read(id)).transpose()?;
        file.prepare(dir, draft.as_deref())?;
        runner.expect_output(db, &file)?;
        Ok(file)
    }
}

impl Worksheet {
    /// Locate the submitted bytes even when validation failed.
    pub fn submitted(attempt: &Attempt) -> Option<Artifact> {
        attempt.observations.iter().find_map(|o| match &o.fact {
            Fact::Capture(label, id) if label == "draft/classification.md" => Some(id.clone()),
            _ => None,
        })
    }
}

pub(super) fn evaluate(db: &Store, attempt: &Attempt) -> Result<Option<Artifact>, Vec<String>> {
    let brief: Brief =
        serde_json::from_slice(&db.read(&attempt.request.brief).map_err(|e| vec![e])?)
            .map_err(|e| vec![e.to_string()])?;
    let Some(sheet) = brief.worksheet else {
        return Ok(None);
    };
    let id = Worksheet::submitted(attempt)
        .ok_or_else(|| vec!["no classification received".to_owned()])?;
    sheet.validate(&db.read(&id).map_err(|e| vec![e])?)?;
    Ok(Some(id))
}
