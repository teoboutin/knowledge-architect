//! Exercise coverage and replay using a disposable clone and the real Work journal.
use super::*;
use knowledge_architect_git::git;
use knowledge_architect_work::{Context, Event, Observation};
use tempfile::TempDir;

const QUOTE: &str = "one two three four five six seven eight";

fn prepared() -> PreparedSearch {
    let mut files = vec![
        (
            "agents.txt".into(),
            "agent-1 unit first\nagent-2 unit second\n".into(),
        ),
        ("work.txt".into(), "subject whole-work\n".into()),
    ];
    let mut shown = String::from("selected first\nselected second\n\n");
    for (agent, name) in [("agent-1", "first"), ("agent-2", "second")] {
        shown.push_str(&format!("=== {name}\n\n```text\n{name}  docs/file.md:1\n\n{QUOTE}\n```\n\n```text\nno references\n```\n\n"));
        files.push((format!("{agent}/entries.md").into(), name.to_string()));
        files.push((format!("{agent}/report.md").into(), format!("- {name}")));
    }
    files.push(("shown.md".into(), shown));
    PreparedSearch {
        titles: "titles".into(),
        agents: 2,
        files,
        work: vec![("draft".into(), "source text".into())],
        summary: Vec::new(),
    }
}

pub(crate) fn state() -> SearchState {
    SearchState::freeze("head".into(), prepared()).unwrap()
}

pub(crate) fn report(which: &str, demands: &str) -> String {
    format!("- {which} | verdict: constrains | against: - | action: none | owner-question: | quote: {QUOTE} | reason: check {which}\n\n## Decided\n\n## Met outside the task\n\n## Demands\n{demands}\n## End demands\n")
}

pub(crate) fn repository() -> (TempDir, Store, Work) {
    let temp = TempDir::with_prefix("klarch-ground-").unwrap();
    let root = temp.path();
    std::fs::write(
        root.join(".gitignore"),
        "/.knowledge-architect/state/\n/.knowledge-architect/worktrees/\n/target/\n",
    )
    .unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", ".gitignore"],
        &[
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
            "fixture",
        ],
    ] {
        git(root).args(args).output().unwrap();
    }
    let store = Store::open(root).unwrap();
    let work = store
        .create(
            "ground".into(),
            Context {
                checkout: "here".into(),
                session: None,
                reference: None,
                commit: "head".into(),
            },
        )
        .unwrap();
    (temp, store, work)
}

pub(crate) fn deliver(
    store: &Store,
    work: &Work,
    id: &OperationId,
    index: usize,
    raw: &str,
) -> Work {
    let (claimed, dispatch) = store.claim(work, id, index).unwrap();
    let report = store.put(raw.as_bytes()).unwrap();
    store
        .observe(
            &claimed,
            Event {
                id: format!("report-{index}"),
                attempt: dispatch.attempt,
                observation: Observation::Report(report),
            },
        )
        .unwrap()
        .0
}

/// A malformed quote must be repaired. Unassessed, truncated and
/// misattributed demands never establish coverage.
/// Mutation caught by ignoring unexpected demand identities.
#[test]
fn repair_and_coverage() {
    let s = state();
    let one = report("first", "- first | none");
    let two = report("second", "- second | cite the decision");
    assert!(s
        .check("agent-1", &one.replace("three", "missing"))
        .is_err());
    assert!(s.check("agent-1", &one).is_ok());
    for bad in [
        "",
        "- second | wrong",
        "- first | none\n- first | conflict",
        "- first | none\n- second | foreign",
        "- first | x\n- first | x",
    ] {
        assert!(s.check("agent-1", &report("first", bad)).is_err());
    }
    assert!(s
        .check("agent-2", &two.replace("## End demands", ""))
        .is_err());
    let a = ("agent-1", one.as_str());
    let b = ("agent-2", two.as_str());
    assert!(s.verify(&[a]).is_err());
    assert!(s.verify(&[a, b, b]).is_err());
    assert!(s.verify(&[b, a]).is_ok());
}

/// No output file includes this light demand. Work still exposes it
/// independently on restart and repeat publication never duplicates it.
/// Mutation caught by dropping explicit demands from verification findings.
#[test]
fn demands_survive_summary_and_restart() {
    let (dir, store, work) = repository();
    let id = store.operation_id().unwrap();
    let search = state();
    let reserved = search.reserve(&store, &work, id.clone()).unwrap();
    let first = deliver(
        &store,
        &reserved,
        &id,
        0,
        &report("first", "- first | document the assumption"),
    );
    assert!(search.publish(&store, &first, &id).is_err());
    assert!(first.assessment().unwrap().evidence.is_empty());
    let complete = deliver(&store, &first, &id, 1, &report("second", "- second | none"));
    let (saved, summary) = search.publish(&store, &complete, &id).unwrap();
    assert!(summary
        .checked
        .files
        .iter()
        .all(|(_, text)| !text.contains("document the assumption")));
    drop(store);
    let reopened = Store::open(dir.path()).unwrap();
    let current = reopened.inspect(work.id()).unwrap().unwrap();
    assert_eq!(current, saved);
    let assessment = current.assessment().unwrap();
    assert_eq!(assessment.evidence.len(), 2);
    assert_eq!(assessment.obligations.len(), 1);
    assert!(assessment.obligations[0].open());
    assert!(assessment.obligations[0]
        .reason
        .contains("document the assumption"));
    let input = assessment.evidence[0].request;
    let loaded = SearchState::load(&reopened, input).unwrap();
    assert_eq!(loaded.publish(&reopened, &current, &id).unwrap().0, saved);
    let changed = reopened
        .record(
            &current,
            Record::Change {
                input: input.clone(),
                reason: "new source".into(),
                source: reopened.put(b"updated").unwrap(),
            },
        )
        .unwrap();
    assert!(loaded.publish(&reopened, &changed, &id).is_err());
    assert!(loaded.publish(&reopened, &current, &id).is_err());
}

/// A missing assignment template, duplicate input or absent discussion
/// cannot be treated as a prepared search.
/// Mutation caught by accepting an empty evidence list.
#[test]
fn incomplete_preparation_fails() {
    let mut p = prepared();
    p.work.clear();
    assert!(SearchState::freeze("head".into(), p).is_err());
    let mut p = prepared();
    p.files.push(p.files[0].clone());
    assert!(SearchState::freeze("head".into(), p).is_err());
    let mut p = prepared();
    p.files.remove(2);
    assert!(SearchState::freeze("head".into(), p).is_err());
}

/// Removing one assessment from a longer section cannot hide its demand.
/// A second marker with different whitespace cannot replace the first.
/// Mutation caught by accepting a subset of required assessments.
#[test]
fn account_for_each_graded_identity() {
    let mut inputs = prepared();
    inputs.agents = 1;
    inputs.files.retain(|(p, _)| !p.starts_with("agent-2"));
    inputs.files[0].1 = inputs.files[0].1.replace("agent-2", "agent-1");
    let s = SearchState::freeze("head".into(), inputs).unwrap();
    let first = report("first", "- first | none");
    let second = report("second", "- second | check");
    let both = format!("{}\n{}", first.lines().next().unwrap(), second);
    assert!(s.check("agent-1", &both).is_err());
    let full = both.replace("- second | check", "- first | none\n- second | check");
    assert!(s.check("agent-1", &full).is_ok());
    let duplicate = full.replace("## Demands", "## Demands  \n- first | hidden\n## Demands");
    assert!(s.check("agent-1", &duplicate).is_err());
}

/// Only an explicit absence permits a second launch. A clean question
/// preserves its source. Uncertain termination keeps the lease.
/// Replay keeps all provider observations, even those optional for delivery.
/// Mutation probes remove the release guard after a timeout and drop
/// usage observations from the saved delivery.
#[test]
fn recover_invocations() {
    use crate::{Assignment, Execution};
    use knowledge_architect_agents::{Event as Fact, Scripted, Usage, WorkerResponse};
    use std::sync::atomic::AtomicBool;

    let (dir, store, work) = repository();
    let root = dir.path();
    let mut job = Assignment {
        name: "review".into(),
        commit: knowledge_architect_git::rev_parse(root, "HEAD").unwrap(),
        instructions: "review".into(),
        contract: "give concerns".into(),
        materials: vec![("../original".into(), "exact".into())],
    };
    let invoke = |work: &Work, id: &OperationId, events: Vec<Fact>| {
        Execution {
            root,
            store: &store,
            backend: &mut Scripted(events),
            cancel: &AtomicBool::new(false),
        }
        .run(work, id.clone(), "test".into(), &job)
        .unwrap()
    };
    let id = store.operation_id().unwrap();
    let absent = invoke(&work, &id, vec![Fact::NotStarted("missing".into())]);
    assert!(absent.report.is_none());
    let start = Fact::Started("pid=42".into());
    let events = vec![
        start.clone(),
        Fact::Session("session-123".into()),
        Fact::Usage(Usage {
            read: Some(19),
            written: Some(5),
        }),
        Fact::Reply(WorkerResponse::Report("complete".into())),
        Fact::Exited(Some(0)),
    ];
    let done = invoke(&absent.work, &id, events.clone());
    assert_eq!(done.report.as_deref(), Some("complete"));
    let (_, ticket, status) = done.work.operations()[0].actions().next().unwrap();
    let Status::Reported(source) = status else {
        panic!("missing report")
    };
    let saved: serde_json::Value = serde_json::from_slice(&store.read(source).unwrap()).unwrap();
    assert_eq!(
        saved["attempt"],
        serde_json::to_value(ticket.unwrap()).unwrap()
    );
    assert_eq!(saved["events"], serde_json::to_value(&events).unwrap());
    let replay = invoke(&work, &id, vec![]);
    assert_eq!(replay.work, done.work);
    assert_eq!(replay.report, done.report);
    let id = store.operation_id().unwrap();
    let asked = invoke(
        &done.work,
        &id,
        vec![
            start.clone(),
            Fact::Reply(WorkerResponse::Question {
                question: "which?".into(),
                alternatives: vec![],
                evidence: "two".into(),
            }),
            Fact::Exited(Some(0)),
        ],
    );
    assert!(asked.report.is_none());
    let (_, q) = asked.work.operations()[1].questions().next().unwrap();
    assert_eq!(q.text, "which?");
    assert!(String::from_utf8(store.read(&q.source).unwrap())
        .unwrap()
        .contains("two"));
    let id = store.operation_id().unwrap();
    let failed = invoke(&asked.work, &id, vec![start, Fact::Timeout]);
    assert!(failed.warnings.iter().any(|w| w.contains("retained")));
    assert_eq!(invoke(&failed.work, &id, vec![]).work, failed.work);
    job.contract.push('!');
    assert!(Execution {
        root,
        store: &store,
        backend: &mut Scripted(vec![]),
        cancel: &AtomicBool::new(false)
    }
    .run(&failed.work, id, "test".into(), &job)
    .is_err());
}

/// Seed review must finish before any partition can start. Losing slot
/// access after a malformed report leaves its repair queued. A repeated
/// ruling after restart cannot launch another search. Changed work
/// invalidates every verification in this selection.
/// Mutation probe skips rechecking the original proposal.
#[test]
fn resume_with_repair() {
    use crate::{Execution, Grounding, Selection};
    use knowledge_architect_agents::{Backend, Event as Fact, WorkerRequest, WorkerResponse};
    use knowledge_architect_methodology::{Project, Purpose};
    use knowledge_architect_work::{Answer, Authority};
    use std::{path::PathBuf, sync::atomic::AtomicBool};
    struct Workers {
        gitignore: PathBuf,
        calls: usize,
    }
    impl Backend for Workers {
        fn target(&self, _: &str) -> knowledge_architect_agents::Target {
            knowledge_architect_agents::Target {
                harness: "fixture".into(),
                model: None,
            }
        }

        fn run(
            &mut self,
            req: &WorkerRequest,
            _: &AtomicBool,
            emit: &mut dyn FnMut(Fact) -> Result<(), String>,
        ) -> Result<(), String> {
            let material = |i| {
                std::fs::read_to_string(req.environment.scratch.join(format!("material-{i}.md")))
                    .unwrap()
            };
            assert_eq!(material(1), "source text");
            self.calls += 1;
            let response = match self.calls {
                1 => {
                    assert_eq!(material(3), "titles");
                    "## Seed doubts\nnone\n## Omissions\ncheck first\n## Outside findings\nnone"
                        .into()
                }
                2 => {
                    assert_eq!(material(4), "first");
                    std::fs::write(&self.gitignore, "/.knowledge-architect/state/\n").unwrap();
                    report("first", "- first | none").replace("three", "absent")
                }
                3 => {
                    assert!(material(6).contains("absent"));
                    assert!(material(7).contains("quotation"), "{}", material(7));
                    report("first", "- first | keep the caveat")
                }
                4 => report("second", "- second | none"),
                _ => panic!("duplicate invocation"),
            };
            emit(Fact::Started("process".into()))?;
            emit(Fact::Reply(WorkerResponse::Report(response)))?;
            emit(Fact::Exited(Some(0)))
        }
    }

    let (dir, store, work) = repository();
    let root = dir.path();
    let commit = knowledge_architect_git::rev_parse(root, "HEAD").unwrap();
    let activity = Grounding {
        project: &Project::default(),
        purpose: Purpose::Design,
        commit: &commit,
    };
    let mut workers = Workers {
        gitignore: root.join(".gitignore"),
        calls: 0,
    };
    let rules = std::fs::read(&workers.gitignore).unwrap();
    let work = Selection::begin(&store, &work, "args".into(), &state()).unwrap();
    let pending = activity
        .advance(
            &mut Execution {
                root,
                store: &store,
                backend: &mut workers,
                cancel: &AtomicBool::new(false),
            },
            work,
            &state(),
            None,
            || Ok(state()),
        )
        .unwrap();
    assert_eq!(workers.calls, 1);
    let work = pending.work;
    let (event, _) = work.operations()[0].questions().next().unwrap();
    let answer = Answer {
        question: event.id.clone(),
        respondent: "main".into(),
        authority: Authority::Main,
        decision: "first already covered".into(),
        source: store.put(b"checked listing").unwrap(),
    };
    drop(store);
    let store = Store::open(root).unwrap();
    let resume = || {
        store
            .resume(
                &work,
                event.attempt.clone(),
                "answer".into(),
                answer.clone(),
            )
            .unwrap()
            .0
    };
    let mut run = |current, proposal: &SearchState| {
        activity.advance(
            &mut Execution {
                root,
                store: &store,
                backend: &mut workers,
                cancel: &AtomicBool::new(false),
            },
            current,
            proposal,
            None,
            || Ok(state()),
        )
    };
    let mut changed = prepared();
    changed.work[0].1.push('!');
    let different = SearchState::freeze("head".into(), changed).unwrap();
    assert!(run(work.clone(), &different).is_err());
    assert!(run(resume(), &state()).is_err());
    std::fs::write(root.join(".gitignore"), rules).unwrap();
    let finished = run(resume(), &state()).unwrap();
    assert!(finished.complete.is_some());
    assert_eq!(finished.work.assessment().unwrap().obligations.len(), 1);
    assert_eq!(run(resume(), &state()).unwrap().work, finished.work);
    let mut changed = prepared();
    changed.work[0].1.push('!');
    assert!(run(
        resume(),
        &SearchState::freeze("head".into(), changed).unwrap()
    )
    .is_err());
    assert!(resume()
        .assessment()
        .unwrap()
        .evidence
        .iter()
        .all(|e| e.invalidated_by.is_some()));
    assert_eq!(workers.calls, 4);
}

/// Supply each resolved work path once, as counted by the partitioner.
/// Conflicting reads of one file cannot form a stable proposal.
/// Mutation probe retains repeated copies of the original evidence.
#[test]
fn work_budget_and_delivery_agree() {
    let mut p = prepared();
    p.work.push(p.work[0].clone());
    assert_eq!(
        SearchState::freeze("head".into(), p)
            .unwrap()
            .frozen
            .evidence
            .len(),
        1
    );
    let mut p = prepared();
    p.work.push(("draft".into(), "different".into()));
    assert!(SearchState::freeze("head".into(), p).is_err());
}

/// The ordinary inspection path used by resume must show the exact direct notice,
/// even on a later page. Dropping the frozen summary loses it on restart.
#[test]
fn applicability_notice_survives_reopen_and_paging() {
    let (dir, store, work) = repository();
    let mut request = prepared();
    let notice = "uncertain applicability: assumption@memory at docs/assumptions.md:3: line 5: unknown component; selected conservatively";
    request.summary = vec!["private counts".into(), notice.into()];
    let search = SearchState::freeze("head".into(), request).unwrap();
    search
        .reserve(&store, &work, store.operation_id().unwrap())
        .unwrap();
    drop(store);
    let reopened = Store::open(dir.path()).unwrap();
    let saved = reopened.inspect(work.id()).unwrap().unwrap();
    let doc = crate::inspect(&reopened, &saved, None, None).unwrap();
    let mut cursor = None;
    let mut pages = Vec::new();
    loop {
        let page = doc
            .page(
                cursor.as_ref(),
                knowledge_architect_methodology::DeliveryBudget {
                    bytes: 900,
                    tokens: 500,
                },
            )
            .unwrap();
        pages.push(page.text);
        cursor = page.next;
        if cursor.is_none() {
            break;
        }
    }
    assert!(pages.len() > 1);
    let delivered = pages.join("\n");
    assert_eq!(delivered.matches(notice).count(), 1);
    assert!(!delivered.contains("private counts"));
}
