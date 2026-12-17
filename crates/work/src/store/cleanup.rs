//! Reversible retirement of explicitly selected, unreferenced artifact bytes.
//! This store never erases Work or decides if a sole copy can be discarded.
use super::{message, plain, ProjectId, Store, Work, WorkId};
use crate::{Artifact, Observation};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// One actual or expected artifact location.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtifactReview {
    /// Absolute location to inspect.
    pub path: PathBuf,
    /// Facts established by the store and the remaining decision.
    pub disposition: Disposition,
}

/// Mechanical facts a main session can use to choose the next step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Disposition {
    /// At least one Work still names this content.
    Referenced,
    /// This project created these verified bytes. No stored Work refers to them.
    Unreferenced(Artifact),
    /// A recoverable copy is already set aside.
    Retained(Artifact),
    /// The tool cannot establish a safe action. Keep the file and investigate.
    Investigate {
        /// Fact that prevented automatic handling.
        reason: String,
        /// Question for the main session or an independent investigator.
        question: String,
    },
}

impl Work {
    /// Artifacts named by requests, event histories and evidence, including
    /// resolved matters. Retirement of a concern does not release its source.
    pub fn artifacts(&self) -> BTreeSet<&Artifact> {
        let mut artifacts = BTreeSet::new();
        for op in self.operations() {
            for (action, _, _) in op.actions() {
                artifacts.insert(&action.input);
            }
            for event in op.events() {
                let source = match &event.observation {
                    Observation::Started(_) => continue,
                    Observation::NotStarted(a)
                    | Observation::Report(a)
                    | Observation::Failure(a)
                    | Observation::Stopped(a) => a,
                    Observation::Answer(a) => &a.source,
                    Observation::Question(q) => &q.source,
                };
                artifacts.insert(source);
            }
        }
        for (_, record) in self.records() {
            artifacts.extend(record.sources());
        }
        artifacts
    }
}

fn investigate(reason: impl Into<String>) -> Disposition {
    Disposition::Investigate {
        reason: reason.into(),
        question: "Which work produced this material, and where can its contents be recovered?"
            .into(),
    }
}

impl Store {
    fn references(&self) -> Result<BTreeSet<Artifact>, String> {
        // One clone shares content addresses across all project prefixes.
        let mut statement = self
            .db
            .prepare("SELECT project,id,revision,snapshot FROM work")
            .map_err(message)?;
        let mut rows = statement.query([]).map_err(message)?;
        let mut all = BTreeSet::new();
        while let Some(row) = rows.next().map_err(message)? {
            let bytes: Vec<u8> = row.get(3).map_err(message)?;
            let work = Self::decode(
                &ProjectId(row.get(0).map_err(message)?),
                &WorkId(row.get(1).map_err(message)?),
                row.get(2).map_err(message)?,
                &bytes,
            )?;
            all.extend(work.artifacts().into_iter().cloned());
        }
        Ok(all)
    }

    fn owned(&self, retained: bool) -> Result<BTreeSet<Artifact>, String> {
        let mut statement = self
            .db
            .prepare("SELECT digest,artifact FROM owned WHERE project=?1 AND retained=?2")
            .map_err(message)?;
        let mut rows = statement
            .query(rusqlite::params![self.project.0, retained])
            .map_err(message)?;
        let mut all = BTreeSet::new();
        while let Some(row) = rows.next().map_err(message)? {
            let bytes: Vec<u8> = row.get(1).map_err(message)?;
            let artifact: Artifact = serde_json::from_slice(&bytes).map_err(message)?;
            if artifact.digest() != row.get::<_, String>(0).map_err(message)? {
                return Err("invalid artifact ownership row".into());
            }
            all.insert(artifact);
        }
        Ok(all)
    }

    /// Inspect live and retained content without changing any files. An
    /// unrecognized file is never treated as an abandoned artifact.
    ///
    /// # Errors
    ///
    /// The inventory or a snapshot cannot be read safely.
    pub fn review_artifacts(&self) -> Result<Vec<ArtifactReview>, String> {
        let tx = self.db.unchecked_transaction().map_err(message)?;
        let findings = self.inventory(None)?;
        tx.commit().map_err(message)?;
        Ok(findings
            .into_iter()
            .map(|(path, disposition)| ArtifactReview { path, disposition })
            .collect())
    }

    // Filter expensive byte verification to the requested digest during a move.
    fn inventory(&self, selected: Option<&str>) -> Result<BTreeMap<PathBuf, Disposition>, String> {
        let used = self.references()?;
        let owned = self.owned(false)?;
        let saved = self.owned(true)?;
        let mut findings = BTreeMap::new();
        let live = self.root.join("artifacts");
        let retained = self.root.join("retained");
        let mut aliases = BTreeSet::new();
        for dir in [&live, &retained] {
            if plain(dir)?.is_none() {
                continue;
            }
            for entry in std::fs::read_dir(dir).map_err(message)? {
                let entry = entry.map_err(message)?;
                if let Ok(name) = entry.file_name().into_string() {
                    let canonical = name.to_ascii_lowercase();
                    if canonical != name {
                        aliases.insert(canonical);
                    }
                }
                findings.insert(
                    entry.path(),
                    investigate("unrecognized file or ownership belongs elsewhere"),
                );
            }
        }
        let mut by_digest = BTreeMap::<_, BTreeSet<_>>::new();
        for artifact in owned.iter().chain(&saved).chain(&used) {
            if selected.is_none_or(|name| artifact.digest() == name) {
                by_digest
                    .entry(artifact.digest())
                    .or_default()
                    .insert(artifact);
            }
        }
        for (digest, records) in by_digest {
            let artifact = *records.first().expect("group has a record");
            let is_saved = saved.contains(artifact);
            let (dir, other) = if is_saved {
                (&retained, &live)
            } else {
                (&live, &retained)
            };
            let path = dir.join(digest);
            let disposition = if records.len() != 1 || (is_saved && used.contains(artifact)) {
                investigate("conflicting artifact references or locations")
            } else if aliases.contains(digest)
                || !findings.contains_key(&path)
                || findings.contains_key(&other.join(digest))
            {
                investigate("missing, ambiguous or duplicated artifact path")
            } else if let Err(e) = crate::artifact::read_in(dir, artifact) {
                investigate(e)
            } else if is_saved {
                Disposition::Retained(artifact.clone())
            } else if used.contains(artifact) {
                Disposition::Referenced
            } else {
                Disposition::Unreferenced(artifact.clone())
            };
            findings.insert(path, disposition);
        }
        Ok(findings)
    }

    fn recheck_location(&self) -> Result<(), String> {
        let parent = self.root.parent().ok_or("missing state parent")?;
        let principal = parent.parent().ok_or("missing checkout")?;
        if !self.root.ends_with(super::RULE.trim_matches('/'))
            || !plain(parent)?.is_some_and(|m| m.is_dir())
            || !plain(&self.root)?.is_some_and(|m| m.is_dir())
        {
            return Err("unverified state location".into());
        }
        Self::check_location(principal)
    }

    /// Set aside one explicitly selected artifact without destroying its bytes.
    /// Recheck ownership, live references and contents under the writer lock.
    ///
    /// # Errors
    ///
    /// A reference exists, ownership is unclear, the destination is occupied,
    /// or the filesystem cannot keep a second name for the original file.
    pub fn retain_unused(&self, artifact: &Artifact) -> Result<PathBuf, String> {
        self.relocate(artifact, true)
    }

    /// Restore a retained artifact without overwriting an active file.
    ///
    /// # Errors
    ///
    /// Ownership, location, content or exclusive creation cannot be verified.
    pub fn restore_retained(&self, artifact: &Artifact) -> Result<PathBuf, String> {
        self.relocate(artifact, false)
    }

    fn relocate(&self, artifact: &Artifact, retain: bool) -> Result<PathBuf, String> {
        let tx = self.writer()?;
        let (from, to, required) = if retain {
            (
                "artifacts",
                "retained",
                Disposition::Unreferenced(artifact.clone()),
            )
        } else {
            (
                "retained",
                "artifacts",
                Disposition::Retained(artifact.clone()),
            )
        };
        let src = self.root.join(from).join(artifact.digest());
        if self.inventory(Some(artifact.digest()))?.get(&src) != Some(&required) {
            return Err(
                "keep the artifact and inspect its references, ownership and location".into(),
            );
        }
        self.recheck_location()?;
        if tx
            .execute(
                "UPDATE owned SET retained=?1 WHERE digest=?2 AND project=?3 AND retained=?4",
                rusqlite::params![retain, artifact.digest(), self.project.0, !retain],
            )
            .map_err(message)?
            != 1
        {
            return Err("unverified artifact ownership".into());
        }
        let origin = self.root.join(from);
        crate::artifact::read_in(&origin, artifact)?;

        let dir = self.root.join(to);
        if plain(&dir)?.is_none() {
            std::fs::create_dir(&dir).map_err(message)?;
        }
        let dest = dir.join(artifact.digest());
        std::fs::hard_link(&src, &dest).map_err(message)?;
        // A failure here can leave both names. Never remove the original
        // until the second name has passed the same integrity check.
        crate::artifact::read_in(&dir, artifact)?;
        #[cfg(unix)]
        for directory in [dir.as_path(), self.root.as_path()] {
            std::fs::File::open(directory)
                .and_then(|d| d.sync_all())
                .map_err(message)?;
        }
        std::fs::remove_file(&src).map_err(message)?;
        tx.commit().map_err(message)?;
        Ok(dest)
    }
}
