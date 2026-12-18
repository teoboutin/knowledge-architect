//! Exercise real Git scopes, worker scratch and journal replay. The
//! scripted client knows only the materials for its own assignment.
use super::*;
use crate::{ground::tests::repository, Execution};
use knowledge_architect_agents::{Backend, Event, Target, WorkerRequest, WorkerResponse};
use knowledge_architect_methodology::review::{Change, Moment};
use knowledge_architect_work::{Answer, Authority, Store, Work};
use std::{path::Path, sync::atomic::AtomicBool};

fn commit(root: &Path, text: &str) {
    std::fs::write(root.join("plan.md"), text).unwrap();
    knowledge_architect_git::git(root)
        .args(["add", "plan.md"])
        .output()
        .unwrap();
    knowledge_architect_git::git(root)
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=.git/no-hooks",
            "commit",
            "-qm",
            "message-marker",
        ])
        .output()
        .unwrap();
}

fn transcript() -> Vec<(String, String)> {
    vec![("discussion".into(), "transcript-marker".into())]
}

fn review(root: &Path, assembled: bool) -> ReviewScope {
    let base = knowledge_architect_git::commit_of(root, "HEAD").unwrap();
    commit(root, "patch-marker");
    ReviewScope {
        snapshot: snapshot::capture(root, Some(&base)).unwrap(),
        task: "Review the proposal".into(),
        standards: vec!["plan.md".into()],
        subject: Subject::Review {
            basis: Basis {
                moment: if assembled {
                    Moment::Merge
                } else {
                    Moment::Checkpoint
                },
                changes: if assembled {
                    [Change::TranscriptAssembly].into()
                } else {
                    Default::default()
                },
                rationale: "Only a plan".into(),
                boundaries: vec![],
                additional: Default::default(),
            },
            specifications: vec![],
            grounding: vec![("proposal".into(), "grounding-marker".into())],
            local_instructions: vec![],
            sessions: if assembled {
                transcript()
                    .into_iter()
                    .map(|(n, v)| (n, Artifact::of(v.as_bytes())))
                    .collect()
            } else {
                vec![]
            },
        },
    }
}

fn begin(store: &Store, work: &Work, scope: &ReviewScope) -> Work {
    Pass::begin(store, work, "fixture".into(), scope.clone()).unwrap()
}

fn answer(store: &Store, work: &Work) -> Work {
    let mut pending = work.operations().iter().flat_map(|op| op.questions());
    let (event, q) = pending.next().expect("pending judgement");
    assert_eq!(q.required, Authority::Main);
    assert!(pending.next().is_none());
    store
        .resume(
            work,
            event.attempt.clone(),
            format!("answer-{}", work.revision()),
            Answer {
                question: event.id.clone(),
                respondent: "main".into(),
                authority: Authority::Main,
                decision: "main-direction".into(),
                source: store.put(b"checked").unwrap(),
            },
        )
        .unwrap()
        .0
}

#[derive(Default)]
struct Workers {
    /// Role, attempt and required files in delivery order.
    calls: Vec<(String, String, String)>,
    /// Optional sources of each call, in the same order.
    optional: Vec<String>,
    first_partial: bool,
    malformed: bool,
    gap: bool,
}

impl Backend for Workers {
    fn target(&self, _: &str) -> Target {
        Target {
            harness: "fixture".into(),
            model: None,
        }
    }
    fn run(
        &mut self,
        req: &WorkerRequest,
        _: &AtomicBool,
        emit: &mut dyn FnMut(Event) -> Result<(), String>,
    ) -> Result<(), String> {
        if matches!(req.role.as_str(), "cold-implementer" | "spec-first") {
            let prompt = req.prompt();
            assert!(prompt.contains("history that reconstructs"));
            assert!(!prompt.contains("Choose proportionate history"));
            assert!(!prompt.contains("dependencies outside the selection"));
        }
        let optional_names = req
            .scope
            .split_once("Optional sources")
            .map(|(_, list)| list)
            .unwrap_or_default();
        let (mut files, mut optional) = (vec![], vec![]);
        for i in 1.. {
            let name = format!("material-{i}.md");
            let path = req.environment.scratch.join(&name);
            if !path.exists() {
                break;
            }
            let text = std::fs::read_to_string(path).unwrap();
            if optional_names.contains(&format!("- {name}:")) {
                optional.push(text);
            } else {
                files.push(text);
            }
        }
        self.optional.push(optional.join("\n"));
        let scope = &files[0];
        let key = scope
            .lines()
            .next()
            .unwrap()
            .strip_prefix("Assignment key: ")
            .unwrap();
        let coverage = scope
            .split_once("Subjects:\n")
            .unwrap()
            .1
            .lines()
            .map(|s| format!("- {s}"))
            .collect::<Vec<_>>()
            .join("\n");
        self.calls
            .push((req.role.clone(), req.attempt.clone(), files.join("\n")));
        let reply = if self.first_partial && self.calls.len() == 1 {
            WorkerResponse::Partial("partial-marker".into())
        } else if self.malformed {
            WorkerResponse::Report("bad format".into())
        } else {
            let gaps = if self.gap {
                "- missing evidence"
            } else {
                "none"
            };
            let finding = if self.gap {
                "- file | missing record | item"
            } else {
                "none"
            };
            WorkerResponse::Report(format!(
                "{key}\n## Coverage\n{coverage}\n## Checks\npeer-marker {}\n## Outside\nchecked callers\n## Findings\n{finding}\n## Gaps\n{gaps}\n## End review",
                req.role
            ))
        };
        emit(Event::Started("local".into()))?;
        emit(Event::Reply(reply))?;
        emit(Event::Exited(Some(0)))
    }
}

fn advance(
    root: &Path,
    store: &Store,
    work: Work,
    scope: &ReviewScope,
    workers: &mut Workers,
) -> ReviewResult {
    let mut extra = vec![];
    if let Subject::Review {
        sessions,
        local_instructions,
        ..
    } = &scope.subject
    {
        if !sessions.is_empty() {
            extra.extend(transcript());
        }
        if !local_instructions.is_empty() {
            extra.extend(local_pair());
        }
    }
    Pass::load(store, &work)
        .unwrap()
        .advance(
            &mut Execution {
                root,
                store,
                backend: workers,
                cancel: &AtomicBool::new(false),
            },
            work,
            &extra,
            || Ok(scope.clone()),
        )
        .unwrap()
}

/// No worker gets a different transcript from the one selected at
/// reservation. Mutation accepts an empty transcript list.
#[test]
fn changed_transcript() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let scope = review(root, true);
    let work = begin(&store, &work, &scope);
    let pass = Pass::load(&store, &work).unwrap();
    let mut workers = Workers::default();
    let mut execution = Execution {
        root,
        store: &store,
        backend: &mut workers,
        cancel: &AtomicBool::new(false),
    };
    for extra in [vec![], vec![("discussion".into(), "different".into())]] {
        assert!(pass
            .advance(&mut execution, work.clone(), &extra, || Ok(scope.clone()))
            .is_err());
    }
    assert!(workers.calls.is_empty());
}

fn local_pair() -> Vec<(String, String)> {
    vec![
        ("before".into(), "private-old".into()),
        ("after".into(), "private-new".into()),
    ]
}

/// Assembly and closing read transcript evidence on opposite sides of
/// committed judgements. Cold and peer briefs cannot see privileged inputs.
/// Mutations give every worker the patch and commit messages, leak local
/// copies to transcript readers, or omit them from the instruction review.
#[test]
fn isolated_rounds() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let mut scope = review(root, true);
    let Subject::Review {
        local_instructions, ..
    } = &mut scope.subject
    else {
        unreachable!()
    };
    *local_instructions = local_pair()
        .into_iter()
        .map(|(label, text)| (label, Artifact::of(text.as_bytes())))
        .collect();
    assert!(scope.plan().is_err());
    let Subject::Review { basis, .. } = &mut scope.subject else {
        unreachable!()
    };
    basis.changes.insert(Change::AgentText);
    let work = begin(&store, &work, &scope);
    let mut workers = Workers::default();
    let first = advance(root, &store, work, &scope, &mut workers);
    assert!(!first.complete);
    assert_eq!(workers.calls.len(), 1);
    assert_eq!(workers.calls[0].0, "transcript-first");
    assert!(workers.calls[0].2.contains("transcript-marker"));
    let paused = advance(root, &store, first.work.clone(), &scope, &mut workers);
    assert_eq!(paused.work, first.work);
    assert_eq!(workers.calls.len(), 1);
    let middle = advance(
        root,
        &store,
        answer(&store, &first.work),
        &scope,
        &mut workers,
    );
    assert!(!middle.complete);
    let peers = &workers.calls[1..];
    assert!(peers.iter().any(|(name, _, _)| name == "cold-implementer"));
    assert!(peers
        .iter()
        .any(|(name, _, _)| name == "design-conformance"));
    for ((name, _, data), optional) in peers.iter().zip(&workers.optional[1..]) {
        assert!(
            !data.contains("peer-marker") && !data.contains("transcript-marker"),
            "{name}"
        );
        assert_eq!(
            data.contains("grounding-marker"),
            name == "design-conformance"
        );
        assert_eq!(data.contains("message-marker"), name != "cold-implementer");
        assert_eq!(data.contains("patch-marker"), name != "cold-implementer");
        // Change readers may consult grounding and sessions on demand.
        // The cold reader receives nothing beyond plan and standards.
        assert!(!optional.contains("peer-marker"), "{name}");
        assert_eq!(
            optional.contains("transcript-marker"),
            name != "cold-implementer",
            "{name}"
        );
        assert_eq!(
            optional.contains("grounding-marker"),
            !matches!(name.as_str(), "cold-implementer" | "design-conformance"),
            "{name}"
        );
    }
    let closing = advance(
        root,
        &store,
        answer(&store, &middle.work),
        &scope,
        &mut workers,
    );
    assert!(!closing.complete);
    let (name, _, data) = workers.calls.last().unwrap();
    assert_eq!(name, "transcript-last");
    assert!(workers
        .calls
        .iter()
        .any(|(name, _, _)| name == "agent-text"));
    for ((role, _, data), optional) in workers.calls.iter().zip(&workers.optional) {
        for (_, text) in local_pair() {
            assert_eq!(data.contains(&text), role == "agent-text", "{role}");
            assert!(!optional.contains(&text), "{role}");
        }
    }
    assert!(data.contains("transcript-marker") && data.contains("peer-marker cold-implementer"));
    let optional = workers.optional.last().unwrap();
    assert!(optional.contains("grounding-marker") && !data.contains("grounding-marker"));
    let done = advance(
        root,
        &store,
        answer(&store, &closing.work),
        &scope,
        &mut workers,
    );
    assert!(done.complete);
    assert_eq!(
        workers
            .calls
            .iter()
            .map(|c| c.0.clone())
            .collect::<Vec<_>>(),
        scope.assignments().unwrap()
    );
}

/// A partial answer awaits a ruling and a separate worker attempt.
/// A later edit invalidates even a pass with every required report.
/// Mutations hand off the respondent instead of the decision and
/// compare only the task text when rechecking the scope.
#[test]
fn partial_then_changed() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let scope = review(root, false);
    let mut workers = Workers {
        first_partial: true,
        ..Default::default()
    };
    let pending = advance(
        root,
        &store,
        begin(&store, &work, &scope),
        &scope,
        &mut workers,
    );
    assert!(!pending.complete);
    assert!(pending.work.assessment().unwrap().evidence.is_empty());
    let retry = advance(
        root,
        &store,
        answer(&store, &pending.work),
        &scope,
        &mut workers,
    );
    assert_eq!(workers.calls.len(), 2);
    assert_ne!(workers.calls[0].1, workers.calls[1].1);
    assert!(workers.calls[1].2.contains("partial-marker"));
    assert!(workers.calls[1].2.contains("main-direction"));
    let done = advance(
        root,
        &store,
        answer(&store, &retry.work),
        &scope,
        &mut workers,
    );
    assert!(done.complete);
    let pass = Pass::load(&store, &done.work).unwrap();
    commit(root, "repaired");
    let mut changed = scope.clone();
    changed.snapshot =
        snapshot::capture(root, Some(&scope.snapshot.range.as_ref().unwrap().base)).unwrap();
    assert!(pass.recheck(&store, &done.work, &changed).is_err());
    let stale = store.inspect(done.work.id()).unwrap().unwrap();
    assert!(pass.recheck(&store, &stale, &scope).is_err());
    let history = stale.assessment().unwrap();
    assert_eq!(history.evidence.len(), 1);
    assert!(history.evidence[0].invalidated_by.is_some());
}

/// An audit covers an unchanged inventory and cannot consume a review
/// range. Mutation lets a review reuse completed audit Work once
/// all questions have answers.
#[test]
fn unchanged_audit() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let mut scope = review(root, false);
    let change = scope.clone();
    scope.subject = Subject::Audit {
        axis: AuditAxis::Tripwire,
        local: vec![],
        inventory: vec![("watch".into(), "plan.md".into())],
        exclusions: Default::default(),
        history: vec![],
    };
    assert!(scope.assignments().is_err());
    scope.snapshot = snapshot::capture(root, None).unwrap();
    let mut workers = Workers::default();
    let pending = advance(
        root,
        &store,
        begin(&store, &work, &scope),
        &scope,
        &mut workers,
    );
    assert_eq!(workers.calls.len(), scope.assignments().unwrap().len());
    assert!(!pending.complete);
    let done = advance(
        root,
        &store,
        answer(&store, &pending.work),
        &scope,
        &mut workers,
    );
    assert!(done.complete);
    assert!(Pass::begin(&store, &done.work, "fixture".into(), change.clone()).is_err());
    scope.subject = change.subject;
    assert!(scope.assignments().is_err());
}

/// A gap is a judgement point. No verification receipt exists until
/// a further assessment actually covers the subject. Mutation accepts
/// a report with one outstanding gap.
#[test]
fn gap_needs_evidence() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let scope = review(root, false);
    let mut workers = Workers {
        gap: true,
        ..Default::default()
    };
    let gap = advance(
        root,
        &store,
        begin(&store, &work, &scope),
        &scope,
        &mut workers,
    );
    assert!(!gap.complete);
    assert!(gap.work.assessment().unwrap().evidence.is_empty());
    workers.gap = false;
    let retry = advance(
        root,
        &store,
        answer(&store, &gap.work),
        &scope,
        &mut workers,
    );
    assert_eq!(workers.calls.len(), 2);
    assert!(!retry.complete);
    assert_eq!(retry.work.assessment().unwrap().evidence.len(), 1);
}

/// Identical partial reports still need separate rulings. Keep the
/// concern through retry. Mutation always reuses the first ruling.
#[test]
fn repeated_gap() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let scope = review(root, false);
    let mut workers = Workers {
        gap: true,
        ..Default::default()
    };
    let gap = advance(
        root,
        &store,
        begin(&store, &work, &scope),
        &scope,
        &mut workers,
    );
    let again = advance(
        root,
        &store,
        answer(&store, &gap.work),
        &scope,
        &mut workers,
    );
    assert_eq!(workers.calls.len(), 2);
    assert_eq!(again.work.assessment().unwrap().obligations.len(), 1);
    assert_eq!(
        again
            .work
            .operations()
            .iter()
            .flat_map(|op| op.questions())
            .count(),
        1
    );
}

/// Two identical coverage rows cannot hide a missing subject. A report
/// with an unrelated key cannot count. Mutation checks only for too few
/// rows before comparing the sets of subjects.
#[test]
fn exact_coverage() {
    let step = Step {
        id: "review".into(),
        brief: "check".into(),
        access: Some(Access::Change),
        subjects: vec!["first".into(), "second".into()],
        requires: vec![],
    };
    let raw = "key\n## Coverage\n- first\n- second\n## Checks\nread\n## Outside\nchecked\n## Findings\nnone\n## Gaps\nnone\n## End review";
    assert!(report::check(&step, "key", raw).is_ok());
    assert!(report::check(&step, "foreign", raw).is_err());
    for text in [
        raw.replace("second", "first"),
        raw.replace("- second\n", ""),
        raw.replace("- second", "- second\n- second"),
        format!("{raw}\n{raw}"),
    ] {
        assert!(report::check(&step, "key", &text).is_err());
    }
}

/// A removed watch goes to a separate reader with both the ruling and
/// the committed change. Mutation omits deletions from the assignment.
#[test]
fn application_evidence() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let mut scope = review(root, false);
    scope.subject = Subject::Application {
        axis: AuditAxis::Tripwire,
        changed: vec![],
        deleted: vec!["old-watch".into()],
        history: vec![("ruling".into(), "decision-marker".into())],
    };
    let mut workers = Workers::default();
    let result = advance(
        root,
        &store,
        begin(&store, &work, &scope),
        &scope,
        &mut workers,
    );
    assert!(!result.complete);
    assert_eq!(workers.calls.len(), 1);
    let inputs = &workers.calls[0].2;
    assert!(inputs.contains("Subjects:\nold-watch"));
    assert!(inputs.contains("decision-marker"));
    assert!(inputs.contains("diff --git"));
}

/// A cold reader gets the source needed to derive cases and no hints
/// from the patch or discussion. Mutation omits its specification.
#[test]
fn independent_cases() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let mut scope = review(root, false);
    if let Subject::Review { basis, .. } = &mut scope.subject {
        basis.changes.insert(Change::ExternalSpecification);
        basis.boundaries.push("parser".into());
    }
    assert!(scope.assignments().is_err());
    if let Subject::Review { specifications, .. } = &mut scope.subject {
        specifications.push(("grammar".into(), "standard-marker".into()));
    }
    let mut workers = Workers::default();
    advance(
        root,
        &store,
        begin(&store, &work, &scope),
        &scope,
        &mut workers,
    );
    let (name, _, data) = workers.calls.last().unwrap();
    assert_eq!(name, "spec-first");
    assert!(data.contains("standard-marker"));
    assert!(!data.contains("grounding-marker") && !data.contains("patch-marker"));
}

/// A disposition made during transcript repair does not rewrite the
/// earlier assignment. Mutation includes every later decision.
#[test]
fn transcript_retry() {
    use knowledge_architect_work::{Disposition, Record, Resolution};
    let (dir, store, work) = repository();
    let root = dir.path();
    let scope = review(root, true);
    let mut workers = Workers {
        gap: true,
        ..Default::default()
    };
    let gap = advance(
        root,
        &store,
        begin(&store, &work, &scope),
        &scope,
        &mut workers,
    );
    let checked = store
        .record(
            &gap.work,
            Record::Decide(Resolution {
                concerns: vec![gap.work.assessment().unwrap().obligations[0].id.clone()],
                reason: "later-disposition".into(),
                source: store.put(b"evidence").unwrap(),
                disposition: Disposition::Retired,
            }),
        )
        .unwrap();
    workers.gap = false;
    let repaired = advance(root, &store, answer(&store, &checked), &scope, &mut workers);
    assert_eq!(workers.calls.len(), 2);
    assert!(!workers.calls[1].2.contains("later-disposition"));
    assert_eq!(repaired.work.assessment().unwrap().evidence.len(), 1);
}

/// A clean retry cannot erase a gap report's finding from the closing
/// reader's account. Mutations omit raises or misassign their ordinals.
#[test]
fn closing_concerns() {
    use knowledge_architect_work::{Disposition, Record, Resolution};
    let (dir, store, work) = repository();
    let root = dir.path();
    let mut scope = review(root, true);
    let Subject::Review { basis, .. } = &mut scope.subject else {
        unreachable!()
    };
    basis.changes.clear();
    let source = store.put(b"private-evidence").unwrap();
    let work = store
        .record(
            &begin(&store, &work, &scope),
            Record::Raise {
                reason: "prior concern".into(),
                source: source.clone(),
            },
        )
        .unwrap();
    let mut workers = Workers {
        gap: true,
        ..Default::default()
    };
    let gap = advance(root, &store, work, &scope, &mut workers);
    workers.gap = false;
    let repaired = advance(
        root,
        &store,
        answer(&store, &gap.work),
        &scope,
        &mut workers,
    );
    let assessment = repaired.work.assessment().unwrap();
    let checked = store
        .record(
            &repaired.work,
            Record::Decide(Resolution {
                concerns: assessment
                    .obligations
                    .iter()
                    .map(|o| o.id.clone())
                    .collect(),
                reason: "shared repair".into(),
                source,
                disposition: Disposition::Resolved,
            }),
        )
        .unwrap();
    advance(root, &store, answer(&store, &checked), &scope, &mut workers);
    let (role, _, data) = workers.calls.last().unwrap();
    assert_eq!(role, "transcript-last");
    assert!(!data.contains("private-evidence"));
    let history: serde_json::Value = serde_json::from_str(
        data.lines()
            .find(|line| line.contains("shared repair"))
            .unwrap(),
    )
    .unwrap();
    let rows = history.as_array().unwrap();
    assert!(rows
        .windows(2)
        .all(|pair| pair[0]["revision"].as_i64().unwrap() < pair[1]["revision"].as_i64().unwrap()));
    assert_eq!(rows[0]["record"]["Raise"]["reason"], "prior concern");
    assert_eq!(
        rows[1]["record"]["Raise"]["reason"],
        "consistency: file | missing record | item"
    );
    assert!(rows[2]["record"]["Verify"].is_object());
    let resolved = &rows.last().unwrap()["record"]["Decide"]["concerns"];
    for i in 0..2 {
        assert_eq!(rows[i]["raised"][0]["index"], i);
        assert_eq!(rows[i]["raised"][0], resolved[i]);
    }
}

/// A malformed response can trigger repair only while the original
/// inputs hold. Mutation skips rechecking the first retry.
#[test]
fn changed_before_retry() {
    let (dir, store, work) = repository();
    let root = dir.path();
    let scope = review(root, false);
    let mut workers = Workers {
        malformed: true,
        ..Default::default()
    };
    let work = begin(&store, &work, &scope);
    let mut calls = 0;
    let pass = Pass::load(&store, &work).unwrap();
    let result = pass.advance(
        &mut Execution {
            root,
            store: &store,
            backend: &mut workers,
            cancel: &AtomicBool::new(false),
        },
        work,
        &[],
        || {
            calls += 1;
            let mut current = scope.clone();
            if calls > 1 {
                current.task = "changed".into();
            }
            Ok(current)
        },
    );
    assert!(result.is_err());
    assert_eq!(workers.calls.len(), 1);
}

/// Selection follows the delivery table row by row with distinct markers:
/// what each role must read, what it may consult and what it never
/// receives. Catches leaking a scratch-only source as durable, sessions or
/// the local pair to the wrong role, or an optional source made required.
#[test]
fn evidence_table() {
    use crate::MaterialUse::{Optional, Required};
    let (dir, _, _) = repository();
    let mut scope = review(dir.path(), true);
    let Subject::Review {
        specifications,
        local_instructions,
        ..
    } = &mut scope.subject
    else {
        unreachable!()
    };
    specifications.push(("grammar".into(), "standard-marker".into()));
    *local_instructions = local_pair()
        .into_iter()
        .map(|(label, text)| (label, Artifact::of(text.as_bytes())))
        .collect();
    let transient = transcript()
        .into_iter()
        .chain(local_pair())
        .collect::<Vec<_>>();
    let reports = BTreeMap::from([("cold".to_string(), "peer-marker".to_string())]);
    let step = |id: &str, access, requires: &[&str]| Step {
        id: id.into(),
        brief: String::new(),
        access: Some(access),
        subjects: vec![id.into()],
        requires: requires.iter().map(|s| s.to_string()).collect(),
    };
    // Role, access, prerequisites, then markers in required reads, in
    // optional sources and in neither.
    type Row<'a> = (&'a str, Access, &'a [&'a str], &'a [&'a str], &'a [&'a str]);
    let rows: [Row; 6] = [
        ("cold", Access::Cold, &[], &[], &[]),
        (
            "spec",
            Access::Specification,
            &[],
            &["standard-marker"],
            &[],
        ),
        (
            "consistency",
            Access::Change,
            &[],
            &["message-marker", "patch-marker"],
            &["standard-marker", "grounding-marker", "transcript-marker"],
        ),
        (
            "agent-text",
            Access::Change,
            &[],
            &[
                "message-marker",
                "patch-marker",
                "private-old",
                "private-new",
            ],
            &["standard-marker", "grounding-marker", "transcript-marker"],
        ),
        (
            "design-conformance",
            Access::Grounding,
            &[],
            &[
                "message-marker",
                "patch-marker",
                "standard-marker",
                "grounding-marker",
            ],
            &["transcript-marker"],
        ),
        (
            "transcript-last",
            Access::Transcript,
            &["cold"],
            &[
                "message-marker",
                "patch-marker",
                "transcript-marker",
                "peer-marker",
                "history-marker",
            ],
            &["standard-marker", "grounding-marker"],
        ),
    ];
    let all = [
        "message-marker",
        "patch-marker",
        "standard-marker",
        "grounding-marker",
        "transcript-marker",
        "private-old",
        "private-new",
        "peer-marker",
        "history-marker",
    ];
    for (id, access, requires, required, optional) in rows {
        let history = (access == Access::Transcript).then(|| "history-marker".to_string());
        let step = step(id, access, requires);
        let (materials, extra) =
            drive::select_evidence(&scope, &step, "key", &reports, history, &transient).unwrap();
        assert_eq!(materials[0].0, "scope", "{id}");
        let find = |marker: &str| {
            let durable = materials.iter().any(|(_, text)| text.contains(marker));
            let more = extra.iter().filter(|m| m.content.contains(marker));
            let handling = more.clone().map(|m| m.handling).collect::<Vec<_>>();
            for m in more {
                // Sessions and local instructions never enter Work.
                let private = marker.starts_with("private") || marker == "transcript-marker";
                assert_eq!(m.scratch_only, private, "{id} {marker}");
            }
            (durable, handling)
        };
        for marker in all {
            let (durable, handling) = find(marker);
            let delivered = if required.contains(&marker) {
                durable != (handling == [Required])
            } else if optional.contains(&marker) {
                !durable && handling == [Optional]
            } else {
                !durable && handling.is_empty()
            };
            assert!(delivered, "{id} {marker} {durable} {handling:?}");
        }
    }
    let step = step("cold", Access::Transcript, &["missing"]);
    assert!(drive::select_evidence(
        &scope,
        &step,
        "key",
        &reports,
        Some(String::new()),
        &transient
    )
    .is_err());
}

/// Local audit originals must stay in scratch. Application checks receive
/// the committed change and ruling without the audit's local attachments.
#[test]
fn audit_and_application_materials() {
    use crate::MaterialUse::Required;
    let (dir, _, _) = repository();
    let mut scope = review(dir.path(), false);
    let history = vec![("ruling".into(), "decision-marker".into())];
    let step = Step {
        id: "review".into(),
        brief: String::new(),
        access: Some(Access::Change),
        subjects: vec!["selected".into()],
        requires: vec![],
    };
    let local = vec![("machine".into(), "local-marker".to_string())];
    scope.subject = Subject::Audit {
        axis: AuditAxis::AgenticWorkflow,
        local: vec![("machine".into(), Artifact::of(b"local-marker"))],
        inventory: vec![
            ("selected".into(), "selected-marker".into()),
            ("other".into(), "unselected-marker".into()),
        ],
        exclusions: Default::default(),
        history: history.clone(),
    };
    let (durable, extra) =
        drive::select_evidence(&scope, &step, "key", &BTreeMap::new(), None, &local).unwrap();
    let text = serde_json::to_string(&durable).unwrap();
    assert!(text.contains("selected-marker") && text.contains("decision-marker"));
    for omit in ["local-marker", "unselected-marker", "patch-marker"] {
        assert!(!text.contains(omit));
    }
    assert_eq!(extra.len(), 1);
    assert!(extra[0].scratch_only && extra[0].content == "local-marker");
    assert_eq!(extra[0].handling, Required);
    scope.subject = Subject::Application {
        axis: AuditAxis::Tripwire,
        history,
        changed: vec!["changed-marker".into()],
        deleted: vec!["deleted-marker".into()],
    };
    let (durable, extra) =
        drive::select_evidence(&scope, &step, "key", &BTreeMap::new(), None, &[]).unwrap();
    assert!(extra.is_empty());
    let text = serde_json::to_string(&durable).unwrap();
    for marker in [
        "changed-marker",
        "deleted-marker",
        "message-marker",
        "patch-marker",
        "decision-marker",
    ] {
        assert!(text.contains(marker));
    }
}
