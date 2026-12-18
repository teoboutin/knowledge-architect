//! Freeze explicit inputs. Restrict review attachments to the intended readers.
use super::*;
use engine::review::{audit::AuditAxis, snapshot, Pass, ReviewScope, Subject};
use knowledge_architect_methodology::review::Basis;
use knowledge_architect_transcript::{review_evidence, ReviewEvidence, ReviewSource};
use knowledge_architect_work::Artifact;
use std::collections::BTreeMap;

/// Run or preview an independent review or audit.
#[derive(Args, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationArgs {
    /// JSON scope file. Resolve attachments relative to this file.
    #[arg(long)]
    pub scope: PathBuf,
    /// Worker harness for this pass.
    #[arg(long,value_parser=["claude","codex"])]
    pub worker: Option<String>,
    /// Model requested from that harness.
    #[arg(long)]
    pub model: Option<String>,
    /// Preview assignments and audit coverage without starting Work or running workers.
    #[arg(long)]
    #[serde(default)]
    pub preview: bool,
    /// Continue a preview.
    #[arg(long,requires="preview",value_parser=parse_cursor)]
    pub cursor: Option<String>,
    /// Return the versioned envelope.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    task: String,
    standards: Vec<String>,
    baseline: String,
    basis: Basis,
    #[serde(default)]
    grounding: Vec<PathBuf>,
    #[serde(default)]
    specifications: Vec<PathBuf>,
    #[serde(default)]
    sessions: Vec<ReviewSource>,
    local_instructions: Option<[PathBuf; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Audit {
    task: String,
    standards: Vec<String>,
    axis: AuditAxis,
    #[serde(default)]
    exclusions: BTreeMap<String, String>,
    #[serde(default)]
    history: Vec<PathBuf>,
    #[serde(default)]
    corpus: Vec<String>,
    #[serde(default)]
    include_local: bool,
    application: Option<Application>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Application {
    baseline: String,
    changed: Vec<String>,
    deleted: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Request {
    path: PathBuf,
    digest: Artifact,
    audit: bool,
    worker: String,
    model: Option<String>,
    ends: Vec<usize>,
}
struct Capture {
    scope: ReviewScope,
    scratch: Vec<(String, String)>,
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}
const LOCAL: &str = ".knowledge-architect/local.md";

fn machine_file(principal: &Path) -> Result<Option<PathBuf>, String> {
    let dir = principal.join(".knowledge-architect");
    let path = principal.join(LOCAL);
    for (p, is_dir) in [(&dir, true), (&path, false)] {
        match p.symlink_metadata() {
            Ok(m) if plain(&m) && if is_dir { m.is_dir() } else { m.is_file() } => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            _ => return Err(format!("expected plain path for {LOCAL}")),
        }
    }
    if !matches!(dir.join(".git").symlink_metadata(),Err(e) if e.kind()==std::io::ErrorKind::NotFound)
        || git::indexed_under(principal, Path::new(LOCAL))
            .map_err(|e| e.to_string())?
            .is_some()
        || !git::gitignore_files_cover(principal, LOCAL).map_err(|e| e.to_string())?
    {
        return Err(format!(
            "protect {LOCAL} in the principal checkout before a workflow audit"
        ));
    }
    Ok(Some(path))
}

fn attachments(base: &Path, paths: &[PathBuf]) -> Result<Vec<(String, String)>, String> {
    paths
        .iter()
        .map(|p| Ok((p.display().to_string(), read(&base.join(p))?)))
        .collect()
}

// A clean consumer generally has no methodology source tree. Freeze the
// instructions from the running executable like the scratch-only local
// material. Recapture on resume so a changed bundle invalidates the scope.
fn workflow_materials(
    root: &Path,
    inventory: &mut Vec<(String, String)>,
    exclusions: &BTreeMap<String, String>,
    scratch: &mut Vec<(String, String)>,
) -> Result<(), String> {
    use knowledge_architect_methodology::{audit_guidance, review};
    let mut bundled = audit_guidance()?;
    bundled.push(("bundle:review-briefs".into(), review::audit_briefs()?));
    bundled.push((
        "bundle:audit-briefs".into(),
        engine::review::audit::audit_briefs()?,
    ));
    for (id, text) in bundled {
        inventory.push((id.clone(), "pinned executable, scratch material".into()));
        if !exclusions.contains_key(&id) {
            scratch.push((id, text));
        }
    }
    const SOURCE: &str = ".knowledge-architect/methodology.toml";
    if let Some((id, location)) = inventory.iter_mut().find(|(id, _)| id == SOURCE) {
        if !exclusions.contains_key(id) {
            let source = additions(root)?.ok_or("missing project additions")?;
            let text = Project::parse(&source)?.audit_additions();
            if !text.is_empty() {
                location.push_str(" and expanded additions in scratch");
                scratch.push((id.clone(), text));
            }
        }
    }
    Ok(())
}

fn digests(scratch: &[(String, String)]) -> Vec<(String, Artifact)> {
    scratch
        .iter()
        .map(|(k, v)| (k.clone(), Artifact::of(v.as_bytes())))
        .collect()
}
impl Request {
    fn capture(&mut self, manifest: &Manifest, checker: &[&Path]) -> Result<Capture, String> {
        let root = manifest.root();
        let data = read(&self.path)?;
        if Artifact::of(data.as_bytes()) != self.digest {
            return Err("scope file changed, repeat the pass".into());
        }
        let base = self.path.parent().ok_or("missing scope directory")?;
        let mut scratch = vec![];
        let scope = if self.audit {
            let Audit {
                task,
                standards,
                axis,
                exclusions,
                history,
                corpus,
                include_local,
                application,
            } = serde_json::from_str(&data).map_err(|e| e.to_string())?;
            if let Some(Application {
                baseline,
                changed,
                deleted,
            }) = application
            {
                if include_local || !corpus.is_empty() || !exclusions.is_empty() {
                    return Err("application checks require changed and deleted lists only".into());
                }
                ReviewScope {
                    task,
                    standards,
                    snapshot: snapshot::capture(root, Some(&baseline))?,
                    subject: Subject::Application {
                        axis,
                        changed,
                        deleted,
                        history: attachments(base, &history)?,
                    },
                }
            } else {
                let snapshot = snapshot::capture(root, None)?;
                let inventory = if axis == AuditAxis::AgenticWorkflow {
                    if corpus.iter().any(|p| !snapshot.files.contains(p)) {
                        return Err("workflow corpus requires tracked paths".into());
                    }
                    let mut entries: Vec<_> = snapshot
                        .files
                        .iter()
                        .filter(|p| {
                            corpus.contains(p)
                                || matches!(p.as_str(), "AGENTS.md" | "CLAUDE.md")
                                || p.starts_with(".claude/")
                                || p.starts_with(".agents/")
                                || p.starts_with(".knowledge-architect/")
                                || p.starts_with("crates/methodology/src/")
                        })
                        .map(|p| (p.clone(), p.clone()))
                        .collect();
                    let principal = git::registered_worktrees(root)
                        .map_err(|e| e.to_string())?
                        .principal;
                    if snapshot.files.iter().any(|p| p.eq_ignore_ascii_case(LOCAL)) {
                        return Err(
                            "remove tracked machine information before a workflow audit".into()
                        );
                    }
                    if let Some(path) = machine_file(&principal)? {
                        entries.push((LOCAL.into(), "principal checkout, scratch only".into()));
                        if !exclusions.contains_key(LOCAL) {
                            if !include_local {
                                return Err(format!("review local instructions before sending them to workflow workers. Set include_local or explain the exclusion for {LOCAL}"));
                            }
                            scratch.push((LOCAL.into(), read(&path)?));
                        }
                    }
                    workflow_materials(root, &mut entries, &exclusions, &mut scratch)?;
                    entries
                } else {
                    if include_local || !corpus.is_empty() {
                        return Err("extra workflow paths require agentic-workflow".into());
                    }
                    knowledge_architect_query::audit_inventory(
                        manifest,
                        checker,
                        if axis == AuditAxis::Tripwire {
                            "tripwire"
                        } else {
                            "design-record"
                        },
                    )?
                };
                ReviewScope {
                    task,
                    standards,
                    snapshot,
                    subject: Subject::Audit {
                        axis,
                        local: digests(&scratch),
                        inventory,
                        exclusions,
                        history: attachments(base, &history)?,
                    },
                }
            }
        } else {
            let Review {
                task,
                standards,
                baseline,
                basis,
                grounding,
                specifications,
                mut sessions,
                local_instructions,
            } = serde_json::from_str(&data).map_err(|e| e.to_string())?;
            let snapshot = snapshot::capture(root, Some(&baseline))?;
            for (s, end) in sessions.iter_mut().zip(&self.ends) {
                s.through_line = Some(*end);
            }
            let mut ends = vec![];
            for e in review_evidence(root, &sessions) {
                let e = e?;
                ends.push(e.through_line);
                let label = format!("{} L{}-{}", e.handle, e.from_line, e.through_line);
                scratch.push((label, session_file(&e)?));
            }
            self.ends = ends;
            let sessions = digests(&scratch);
            if let Some(paths) = local_instructions {
                for (label, path) in ["before", "after"].into_iter().zip(paths) {
                    scratch.push((
                        format!("local instructions {label}"),
                        read(&base.join(path))?,
                    ));
                }
            }
            let local_instructions = digests(&scratch[sessions.len()..]);
            ReviewScope {
                task,
                standards,
                snapshot,
                subject: Subject::Review {
                    basis,
                    grounding: attachments(base, &grounding)?,
                    specifications: attachments(base, &specifications)?,
                    sessions,
                    local_instructions,
                },
            }
        };
        Ok(Capture { scope, scratch })
    }
    fn drive(
        &mut self,
        manifest: &Manifest,
        checker: &[&Path],
        store: &Store,
        work: Work,
        scratch: &[(String, String)],
    ) -> Result<Page, String> {
        let pass = Pass::load(store, &work)?;
        let mut workers = Workers::single(manifest, &self.worker, &self.model, false)?;
        let mut execution = engine::Execution {
            root: manifest.root(),
            store,
            backend: &mut workers,
            cancel: &AtomicBool::new(false),
        };
        let result = pass.advance(&mut execution, work, scratch, || {
            self.capture(manifest, checker).map(|c| c.scope)
        })?;
        let mut page = render(view(store, &result.work, None, None)?, None)?.for_work(&result.work);
        page.warnings = result.warnings;
        Ok(page)
    }
}
impl VerificationArgs {
    pub(in crate::cli) fn validate(&self) -> Result<(), String> {
        if let Some(position) = &self.cursor {
            if !self.preview {
                return Err("cursor requires preview".into());
            }
            cursor(position)?;
        }
        Ok(())
    }
    pub(in crate::cli) fn run(
        self,
        manifest: &Manifest,
        checker: &[&Path],
        loaded: &mut Option<WorkId>,
        audit: bool,
    ) -> Result<Page, String> {
        let root = manifest.root();
        let path = std::path::absolute(self.scope).map_err(|e| e.to_string())?;
        let mut request = Request {
            digest: Artifact::of(read(&path)?.as_bytes()),
            path,
            audit,
            worker: self.worker.unwrap_or_else(|| {
                if manifest.serves_claude() {
                    "claude".into()
                } else {
                    "codex".into()
                }
            }),
            model: self.model,
            ends: vec![],
        };
        let Capture { scope, scratch } = request.capture(manifest, checker)?;
        if self.preview {
            let (calls, units) = scope.preview()?;
            return render(
                Document {
                    revision: Artifact::of(json(&scope)?.as_bytes()).digest().into(),
                    summary: format!(
                        "{calls} independent assignments at {}, no workers launched. Repairs may require additional calls.",
                        scope.snapshot.head
                    ),
                    units,
                },
                self.cursor.as_deref(),
            );
        }
        scope.assignments()?;
        Workers::single(manifest, &request.worker, &request.model, true)?;
        let store = Store::open(root)?;
        let work = store.create(
            scope.task.clone(),
            Context {
                checkout: root.display().to_string(),
                commit: scope.snapshot.head.clone(),
                session: None,
                reference: None,
            },
        )?;
        *loaded = Some(work.id().clone());
        let id = json(work.id())?;
        Pass::begin(&store, &work, json(&request)?, scope)
            .and_then(|work| request.drive(manifest, checker, &store, work, &scratch))
            .map_err(|e| format!("inspect {id} before resuming. {e}"))
    }
}
pub(super) fn resume(
    args: &ResumeArgs,
    manifest: &Manifest,
    checker: &[&Path],
    work: Work,
) -> Result<Page, String> {
    if args.changes() {
        return Err("verification has no seed rulings".into());
    }
    let store = Store::open(manifest.root())?;
    let pass = Pass::load(&store, &work)?;
    let mut request: Request = serde_json::from_str(&pass.parameters).map_err(|e| e.to_string())?;
    let capture = match request.capture(manifest, checker) {
        Ok(c) => c,
        Err(e) => {
            Pass::invalidate(&store, &work, &e)?;
            return Err(e);
        }
    };
    pass.recheck(&store, &work, &capture.scope)?;
    let work = args.answer(&store, work)?;
    request.drive(manifest, checker, &store, work, &capture.scratch)
}

/// Keep each redacted event on its own line. Serializing the whole
/// evidence object would turn the message stream into one escaped string.
fn session_file(e: &ReviewEvidence) -> Result<String, String> {
    let header = json(&serde_json::json!({
        "handle": e.handle, "from_line": e.from_line, "through_line": e.through_line,
        "forked_from": e.forked_from, "continued_by": e.continued_by, "gaps": e.gaps,
    }))?;
    Ok(format!(
        "{header}\nMessages\n{}Scratch tool events\n{}",
        e.messages, e.tools
    ))
}

#[test]
fn scratch_session_keeps_individually_searchable_events() {
    let evidence = ReviewEvidence {
        handle: "trial".into(),
        from_line: 12,
        through_line: 14,
        forked_from: None,
        continued_by: None,
        gaps: vec!["missing call".into()],
        messages: "{\"line\":12}\n{\"line\":13}\n".into(),
        tools: "{\"line\":14}\n".into(),
    };
    let file = session_file(&evidence).unwrap();
    let mut lines = file.lines();
    let header: serde_json::Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(header["gaps"][0], "missing call");
    assert_eq!(header["through_line"], 14);
    assert_eq!(
        lines.collect::<Vec<_>>(),
        [
            "Messages",
            r#"{"line":12}"#,
            r#"{"line":13}"#,
            "Scratch tool events",
            r#"{"line":14}"#
        ]
    );
}
