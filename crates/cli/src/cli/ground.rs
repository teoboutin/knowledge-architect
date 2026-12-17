//! Project orientation and the first recoverable activity.
mod checks;
mod record;
pub use checks::VerifyArgs;
pub use record::RecordArgs;
mod verify;
mod workers;
pub use verify::VerificationArgs;
mod resolve;
use super::{subject_id, workflow::Page, Manifest};
use clap::Args;
use knowledge_architect_git as git;
use knowledge_architect_methodology::{
    Activity, Condition, Cursor, Document, GuidanceRequest, Project, Purpose, Role,
};
use knowledge_architect_orchestration as engine;
use knowledge_architect_query::SearchRequest;
use knowledge_architect_work::{Answer, Authority, Context, Observation, Store, Work, WorkId};
pub use resolve::ResolveArgs;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};
use workers::Workers;

/// List candidate Work without creating any.
#[derive(Args, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrientArgs {
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
    /// Continue with the artifact and position printed by the preceding page.
    #[arg(long,value_name="DIGEST:UNIT@BYTE",value_parser=parse_cursor)]
    pub cursor: Option<String>,
}

/// Inspect one explicit Work identity.
#[derive(Args, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InspectArgs {
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
    /// Work id printed by orient.
    pub id: String,
    /// Verified verdicts for this subject, plus open concerns.
    #[arg(long,conflicts_with="source",value_parser=subject_id)]
    pub subject: Option<String>,
    /// Full digest of a reachable source.
    #[arg(long)]
    pub source: Option<String>,
    /// Continue the same view at this position.
    #[arg(long,value_name="DIGEST:UNIT@BYTE",value_parser=parse_cursor)]
    pub cursor: Option<String>,
}

/// Request main-session activity or grounding guidance without starting Work.
#[derive(Args, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuidanceArgs {
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
    /// Purpose of the proposed search.
    #[arg(long,value_parser=["design","audit","intake"])]
    pub purpose: Option<String>,
    /// Activity to guide. Use orient for the available names.
    #[arg(long, conflicts_with = "purpose", required_unless_present = "purpose")]
    pub activity: Option<String>,
    /// Include applicable conditional guidance. Repeat for multiple observations.
    #[arg(long = "observed")]
    #[serde(default)]
    pub observed: Vec<String>,
    /// Include an inactive project topic by its project/name.
    #[arg(long = "topic")]
    #[serde(default)]
    pub topics: Vec<String>,
    /// Continue the same guidance.
    #[arg(long,value_parser=parse_cursor)]
    pub cursor: Option<String>,
}

fn purpose(value: &str) -> Result<Purpose, String> {
    match value {
        "design" => Ok(Purpose::Design),
        "audit" => Ok(Purpose::Audit),
        "intake" => Ok(Purpose::Intake),
        _ => Err("unknown grounding purpose".into()),
    }
}

impl GuidanceArgs {
    fn request(&self) -> Result<GuidanceRequest, String> {
        let (activity, purpose) = match (&self.activity, &self.purpose) {
            (Some(name), None) => {
                let a: Activity = serde_json::from_value(serde_json::Value::String(name.clone()))
                    .map_err(|e| e.to_string())?;
                if !Activity::MAIN.contains(&a) {
                    return Err("use purpose for grounding".into());
                }
                (a, None)
            }
            (None, Some(name)) => (Activity::Ground, Some(purpose(name)?)),
            _ => return Err("choose an activity or a grounding purpose".into()),
        };
        let observed =
            serde_json::from_value(serde_json::json!(self.observed)).map_err(|e| e.to_string())?;
        Ok(GuidanceRequest {
            activity,
            role: Role::Main,
            purpose,
            observed,
            topics: self.topics.iter().cloned().collect(),
            revision: String::new(),
            budget: Default::default(),
        })
    }
    pub(super) fn validate(&self) -> Result<(), String> {
        self.request()?;
        self.cursor.as_deref().map(cursor).transpose().map(drop)
    }

    pub(super) fn run(self, root: &Path) -> Result<Page, String> {
        let mut req = self.request()?;
        req.revision = git::commit_of(root, "HEAD").map_err(|e| e.to_string())?;
        let source = additions(root)?;
        let answer = req.assemble(&project(source.as_deref())?)?;
        render(answer.document, self.cursor.as_deref())
    }
}

/// Start a search using independent workers.
#[derive(Args, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundArgs {
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
    /// Search provider. Defaults to Claude when enabled, otherwise Codex.
    #[arg(long,value_parser=["claude","codex"])]
    pub worker: Option<String>,
    /// Seed reviewer provider. Defaults to the search provider.
    #[arg(long,value_parser=["claude","codex"])]
    pub seed_worker: Option<String>,
    /// Model requested from the search provider.
    #[arg(long)]
    pub model: Option<String>,
    /// Model requested from the seed reviewer provider.
    #[arg(long)]
    pub seed_model: Option<String>,
    /// Why the record is being searched.
    #[arg(long,value_parser=["design","audit","intake"])]
    pub purpose: String,
    /// Original discussion or specification files, shared with workers.
    #[arg(long, required = true)]
    pub work: Vec<PathBuf>,
    /// Entry to expand by the worklist rules.
    #[arg(long = "seed")]
    #[serde(default)]
    pub seeds: Vec<String>,
    /// Entry to include without expansion.
    #[arg(long = "pull-in")]
    #[serde(default)]
    pub pull_ins: Vec<String>,
    /// Path the work changes.
    #[arg(long)]
    #[serde(default)]
    pub planned: Vec<PathBuf>,
    /// Additional affected Component.
    #[arg(long = "component")]
    #[serde(default)]
    pub components: Vec<String>,
    /// Subject for the verdicts.
    #[arg(long="subject",value_parser=subject_id)]
    #[serde(default)]
    pub subjects: Vec<String>,
    /// Word bound per assignment.
    #[arg(long,default_value_t=super::DEFAULT_WORKLIST_BOUND)]
    #[serde(default = "default_bound")]
    pub bound: usize,
    /// Mark changes since a baseline commit.
    #[arg(long)]
    pub since: Option<String>,
    /// Plan file providing seeds.
    #[arg(long)]
    pub seeds_from: Option<PathBuf>,
}

/// Continue one saved search, optionally answering a pending question.
#[derive(Args, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeArgs {
    /// Print the versioned workflow result as JSON.
    #[arg(long)]
    #[serde(skip)]
    pub json: bool,
    /// Work id.
    pub id: String,
    /// Question id printed by inspect.
    #[arg(long,requires_all=["decision","respondent"])]
    pub question: Option<String>,
    /// Decision and supporting grounds.
    #[arg(long, requires = "question")]
    pub decision: Option<String>,
    /// Main session responsible for the decision.
    #[arg(long, requires = "question")]
    pub respondent: Option<String>,
    /// Remove an explicit seed in the selection ruling.
    #[arg(long = "drop-seed", requires = "question")]
    #[serde(default)]
    pub drop_seeds: Vec<String>,
    /// Add a seed in the selection ruling.
    #[arg(long = "add-seed", requires = "question")]
    #[serde(default)]
    pub add_seeds: Vec<String>,
    /// Add an entry without neighbours in the selection ruling.
    #[arg(long = "pull-in", requires = "question")]
    #[serde(default)]
    pub pull_ins: Vec<String>,
}

fn default_bound() -> usize {
    super::DEFAULT_WORKLIST_BOUND
}

fn parse_cursor(value: &str) -> Result<String, String> {
    cursor(value).map(|_| value.into())
}
fn cursor(value: &str) -> Result<Cursor, String> {
    let error = "expected DIGEST:UNIT@BYTE";
    let (digest, range) = value.split_once(':').ok_or(error)?;
    let (unit, offset) = range.split_once('@').ok_or(error)?;
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(error.into());
    }
    Ok(Cursor {
        artifact: digest.into(),
        unit: unit.parse().map_err(|_| error)?,
        offset: offset.parse().map_err(|_| error)?,
    })
}
fn render(document: Document, position: Option<&str>) -> Result<Page, String> {
    let page = document.page(
        position.map(cursor).transpose()?.as_ref(),
        Default::default(),
    )?;
    Ok(Page {
        delivery: page,
        question: false,
        check_passed: None,
        warnings: vec![],
    })
}
fn json<T: Serialize>(v: &T) -> Result<String, String> {
    serde_json::to_string(v).map_err(|e| e.to_string())
}
fn attributed(path: &Path, respondent: &str) -> Result<Vec<u8>, String> {
    if !path.is_file() {
        return Err("expected an evidence file".into());
    }
    let evidence =
        std::fs::read_to_string(path).map_err(|e| format!("cannot read UTF-8 evidence: {e}"))?;
    if evidence.trim().is_empty() {
        return Err("empty evidence for judgement".into());
    }
    serde_json::to_vec(&serde_json::json!({"respondent":respondent,"evidence":evidence}))
        .map_err(|e| e.to_string())
}
fn find(store: &Store, id: &str) -> Result<Work, String> {
    let key =
        serde_json::from_value(serde_json::Value::String(id.into())).map_err(|e| e.to_string())?;
    store
        .inspect(&key)?
        .ok_or("unknown Work id. Run orient".into())
}

impl OrientArgs {
    pub(super) fn validate(&self) -> Result<(), String> {
        self.cursor.as_deref().map(cursor).transpose().map(drop)
    }
    pub(super) fn run(self, root: &Path) -> Result<Page, String> {
        let works = Store::existing(root)?
            .map(|s| s.candidates())
            .transpose()?
            .unwrap_or_default();
        let mut doc = engine::candidates(&works)?;
        doc.units
            .insert(0, format!("Project checkout {}", root.display()));
        doc.units.insert(0,format!("Start with guidance --activity session. Ask for the activity at hand using one of {}. For search guidance use --purpose design, audit or intake. Preview review or audit with --scope FILE --preview before dispatch. Use record to open obligations with evidence and verify to run the working checker on a clean commit. Resolve concerns with evidence. Read every page of the returned instructions.",json(&Activity::MAIN)?));
        doc.units.insert(0,"Use ground for a new search with the original work. It launches enabled workers. Choose --worker and --seed-worker with ground. Inspect a Work id before resuming it. Use inspect --source with a question's digest to read it. Give the main session's reasoned ruling through resume. Escalate irreversible decisions to the owner.".into());
        render(doc, self.cursor.as_deref())
    }
}
impl InspectArgs {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.subject.is_some() && self.source.is_some() {
            return Err("select either a subject or a source".into());
        }
        if let Some(s) = &self.subject {
            subject_id(s)?;
        }
        self.cursor.as_deref().map(cursor).transpose().map(drop)
    }
    pub(super) fn run(self, root: &Path, loaded: &mut Option<WorkId>) -> Result<Page, String> {
        let store = Store::existing(root)?.ok_or("no Work recorded")?;
        let work = find(&store, &self.id)?;
        *loaded = Some(work.id().clone());
        render(
            view(
                &store,
                &work,
                self.subject.as_deref(),
                self.source.as_deref(),
            )?,
            self.cursor.as_deref(),
        )
        .map(|page| page.for_work(&work))
    }
}

impl GroundArgs {
    pub(super) fn validate(&self) -> Result<Purpose, String> {
        for id in &self.subjects {
            subject_id(id)?;
        }
        if self.work.is_empty()
            || self.work.iter().any(|p| p.as_os_str().is_empty())
            || self.bound == 0
        {
            return Err("supply work and a positive bound".into());
        }
        for name in [&self.worker, &self.seed_worker].into_iter().flatten() {
            if !matches!(name.as_str(), "claude" | "codex") {
                return Err("unknown worker provider".into());
            }
        }
        purpose(&self.purpose)
    }
    fn prepare(
        &self,
        manifest: &Manifest,
        checker: &[&Path],
        revision: &str,
    ) -> Result<engine::SearchState, String> {
        self.validate()?;
        let prepared = SearchRequest {
            bound: self.bound,
            seeds: &self.seeds,
            pull_ins: &self.pull_ins,
            planned: &self.planned,
            components: &self.components,
            subjects: &self.subjects,
            work: &self.work,
            since: self.since.as_deref(),
            seeds_from: self.seeds_from.as_deref(),
        }
        .prepare(manifest, checker)?;
        engine::SearchState::freeze(revision.into(), prepared)
    }
    pub(super) fn run(
        mut self,
        manifest: &Manifest,
        checker: &[&Path],
        created: &mut Option<WorkId>,
    ) -> Result<Page, String> {
        let root = manifest.root();
        for path in self
            .work
            .iter_mut()
            .chain(&mut self.planned)
            .chain(&mut self.seeds_from)
        {
            *path = std::path::absolute(&*path).map_err(|e| e.to_string())?;
        }
        let workers = Workers::resolve(&mut self, manifest)?;
        let setup = Setup::load(root, self.validate()?)?;
        let state = self.prepare(manifest, checker, &setup.revision)?;
        let store = Store::open(root)?;
        let work = store.create(
            format!("{} grounding for {:?}", self.purpose, self.work),
            Context {
                checkout: root.display().to_string(),
                commit: setup.commit.clone(),
                session: None,
                reference: None,
            },
        )?;
        *created = Some(work.id().clone());
        let parameters = json(&Saved {
            args: self,
            methodology: setup.source.clone(),
        })?;
        let work = engine::Selection::begin(&store, &work, parameters, &state)?;
        setup.advance((root, workers), &store, work, &state, None, || {
            Err("unreviewed selection cannot publish".into())
        })
    }
}

impl ResumeArgs {
    fn changes(&self) -> bool {
        !self.drop_seeds.is_empty() || !self.add_seeds.is_empty() || !self.pull_ins.is_empty()
    }
    pub(super) fn validate(&self) -> Result<(), String> {
        match (&self.question, &self.decision, &self.respondent) {
            (None, None, None) if !self.changes() => Ok(()),
            (Some(q), Some(d), Some(r)) if [q, d, r].iter().all(|v| !v.trim().is_empty()) => {
                if self.changes() && !q.starts_with("ruling-") {
                    return Err("only a selection ruling can revise seeds".into());
                }
                Ok(())
            }
            _ => Err("give the question, decision and respondent together".into()),
        }
    }
    fn answer(&self, store: &Store, mut work: Work) -> Result<Work, String> {
        if let (Some(q), Some(decision), Some(respondent)) =
            (&self.question, &self.decision, &self.respondent)
        {
            let ticket = work
                .operations()
                .iter()
                .flat_map(|op| op.events())
                .find(|e| e.id == *q && matches!(e.observation, Observation::Question(_)))
                .ok_or("unknown question for this Work")?
                .attempt
                .clone();
            let answer = Answer {
                question: q.clone(),
                decision: decision.clone(),
                respondent: respondent.clone(),
                authority: Authority::Main,
                source: store.put(json(self)?.as_bytes())?,
            };
            work = store
                .resume(&work, ticket, format!("answer-{q}"), answer)?
                .0;
        }
        Ok(work)
    }

    fn revised(&self, original: &GroundArgs) -> Result<GroundArgs, String> {
        let mut next = original.clone();
        for seed in &self.drop_seeds {
            if !next.seeds.contains(seed) || self.add_seeds.contains(seed) {
                return Err(format!("cannot remove {seed} from explicit seeds"));
            }
            next.seeds.retain(|s| s != seed);
        }
        next.seeds.extend(self.add_seeds.clone());
        next.pull_ins.extend(self.pull_ins.clone());
        Ok(next)
    }
    pub(super) fn run(
        self,
        manifest: &Manifest,
        checker: &[&Path],
        loaded: &mut Option<WorkId>,
    ) -> Result<Page, String> {
        let root = manifest.root();
        let existing = Store::existing(root)?.ok_or("no Work recorded")?;
        let mut work = find(&existing, &self.id)?;
        *loaded = Some(work.id().clone());
        if engine::review::Pass::applies(&work) {
            drop(existing);
            return verify::resume(&self, manifest, checker, work);
        }
        if !work
            .operations()
            .iter()
            .any(|op| op.scope() == "ground/selection/v1")
        {
            return Err("this Work has no suspended worker activity. Use inspect, record, verify or resolve".into());
        }
        let selection = engine::Selection::load(&existing, &work)?;
        let saved: Saved =
            serde_json::from_str(&selection.parameters).map_err(|e| e.to_string())?;
        let args = saved.args;
        drop(existing);
        let store = Store::open(root)?;
        let withdraw = |error: String| -> String {
            match engine::unavailable(&store,&work,&error){
                Ok(())=>format!("Cannot reestablish search coverage. Inspect Work before starting a new selection. {error}"),
                Err(e)=>format!("{error}. Cannot record unavailable evidence: {e}")
            }
        };
        let setup = Setup::load(root, args.validate()?).map_err(&withdraw)?;
        let original = args
            .prepare(manifest, checker, &setup.revision)
            .map_err(&withdraw)?;
        selection.recheck(&store, &work, &original)?;
        let workers = Workers::saved(&args, manifest)?;
        let prior = engine::Selection::ruling(&work)
            .map(|a| {
                serde_json::from_slice::<ResumeArgs>(&store.read(&a.source)?)
                    .map_err(|e| e.to_string())
            })
            .transpose()?;
        let ruling = prior.as_ref().unwrap_or(&self);
        let current = ruling.revised(&args)?;
        let revised = if ruling.changes() {
            let result = current.prepare(manifest, checker, &setup.revision);
            Some(if prior.is_some() {
                result.map_err(withdraw)?
            } else {
                result?
            })
        } else {
            None
        };
        work = self.answer(&store, work)?;
        setup.advance(
            (root, workers),
            &store,
            work,
            &original,
            revised.as_ref(),
            || {
                let latest = Setup::load(root, current.validate()?)?;
                current.prepare(manifest, checker, &latest.revision)
            },
        )
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    args: GroundArgs,
    methodology: Option<String>,
}

fn project(source: Option<&str>) -> Result<Project, String> {
    source
        .map(Project::parse)
        .transpose()
        .map(Option::unwrap_or_default)
}

// The exact same overview is reachable through inspect even after restart.
// Reassemble main guidance from the pinned project text.
fn view(
    store: &Store,
    work: &Work,
    subject: Option<&str>,
    source: Option<&str>,
) -> Result<Document, String> {
    let mut doc = engine::inspect(store, work, subject, source)?;
    if subject.is_none()
        && source.is_none()
        && work
            .operations()
            .iter()
            .any(|op| op.scope() == "ground/selection/v1")
    {
        let selection = engine::Selection::load(store, work)?;
        let saved: Saved =
            serde_json::from_str(&selection.parameters).map_err(|e| e.to_string())?;
        let mut observed = std::collections::BTreeSet::new();
        if work
            .operations()
            .iter()
            .any(|op| op.questions().next().is_some())
        {
            observed.insert(Condition::DecisionPending);
        }
        if work
            .records()
            .any(|(_, r)| matches!(r, knowledge_architect_work::Record::Change { .. }))
        {
            observed.insert(Condition::InputChanged);
        }
        let request = GuidanceRequest {
            activity: Activity::Ground,
            role: Role::Main,
            purpose: Some(saved.args.validate()?),
            revision: doc.revision.clone(),
            observed,
            topics: Default::default(),
            budget: Default::default(),
        };
        let guidance = request.assemble(&project(saved.methodology.as_deref())?)?;
        doc.units.splice(0..0, guidance.document.units);
    }
    Ok(doc)
}

struct Setup {
    source: Option<String>,
    project: Project,
    purpose: Purpose,
    commit: String,
    revision: String,
}

impl Setup {
    fn load(root: &Path, purpose: Purpose) -> Result<Self, String> {
        let commit = git::commit_of(root, "HEAD").map_err(|e| e.to_string())?;
        let source = additions(root)?;
        let project = project(source.as_deref())?;
        let guidance = GuidanceRequest {
            activity: Activity::Ground,
            role: Role::Main,
            purpose: Some(purpose),
            revision: commit.clone(),
            observed: Default::default(),
            topics: Default::default(),
            budget: Default::default(),
        }
        .assemble(&project)?;
        Ok(Self {
            source,
            project,
            purpose,
            commit,
            revision: guidance.document.revision.clone(),
        })
    }

    fn advance(
        &self,
        (root, mut workers): (&Path, Workers<'_>),
        store: &Store,
        work: Work,
        original: &engine::SearchState,
        revised: Option<&engine::SearchState>,
        before_publish: impl FnOnce() -> Result<engine::SearchState, String>,
    ) -> Result<Page, String> {
        let id = json(work.id())?;
        let mut execution = engine::Execution {
            root,
            store,
            backend: &mut workers,
            cancel: &AtomicBool::new(false),
        };
        let activity = engine::Grounding {
            project: &self.project,
            purpose: self.purpose,
            commit: &self.commit,
        };
        let result = activity
            .advance(&mut execution, work, original, revised, before_publish)
            .map_err(|e| format!("inspect {id} before resuming. {e}"))?;
        let doc = view(store, &result.work, None, None)?;
        let mut page = render(doc, None)?.for_work(&result.work);
        page.warnings = result.warnings;
        Ok(page)
    }
}

fn additions(root: &Path) -> Result<Option<String>, String> {
    let rel = Path::new(".knowledge-architect/methodology.toml");
    let tracked = git::indexed_paths(root)
        .map_err(|e| e.to_string())?
        .iter()
        .any(|p| p == rel);
    let path = root.join(rel);
    for (p, dir) in [
        (root.join(".knowledge-architect"), true),
        (path.clone(), false),
    ] {
        match std::fs::symlink_metadata(&p) {
            Ok(m) if plain(&m) && ((dir && m.is_dir()) || (!dir && m.is_file())) => (),
            Err(e) if !tracked && e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            _ => {
                return Err(format!(
                    "expected a plain tracked methodology source at {}",
                    p.display()
                ))
            }
        }
    }
    if !tracked {
        return Err(format!("untracked methodology at {}", path.display()));
    }
    std::fs::read_to_string(path)
        .map(Some)
        .map_err(|e| e.to_string())
}

fn plain(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 == 0
    }
    #[cfg(not(windows))]
    {
        !meta.is_symlink()
    }
}
