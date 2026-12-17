//! A single paid invocation. Identical operation ids reconcile the prior run.
//! No backend call takes place inside a Work transaction.
use knowledge_architect_agents::{
    Backend, Event as Fact, Target, WorkerRequest, WorkerResponse, WorkerSession,
};
use knowledge_architect_work::{
    Action, Artifact, Attempt, Authority, Effect, Event, Observation, OperationId, Question,
    Status, Store, Work,
};
use knowledge_architect_worktree_pool::{lease, parse_agent, release_take, worker_leases, Taken};
use serde::{Deserialize, Serialize};
use std::{io::Write, path::Path, sync::atomic::AtomicBool, time::Duration};

/// Complete, reproducible inputs before allocation of a checkout.
#[derive(Serialize)]
pub struct Assignment {
    /// Unique name in the pool take.
    pub name: String,
    /// Full commit of the reference checkout.
    pub commit: String,
    /// Instructions selected for this worker.
    pub instructions: String,
    /// Grammar and required coverage.
    pub contract: String,
    /// Full evidence in reading order. Labels never become path components.
    pub materials: Vec<(String, String)>,
}

/// External dependencies for a series of independent assignments.
pub struct Execution<'a> {
    /// Project checkout used for pool operations.
    pub root: &'a Path,
    /// Clone-local journal.
    pub store: &'a Store,
    /// Selected execution provider.
    pub backend: &'a mut dyn Backend,
    /// Stop request shared with the caller.
    pub cancel: &'a AtomicBool,
}

/// A durable outcome. A report here is still unchecked.
pub struct Run {
    /// Journal after the invocation.
    pub work: Work,
    /// No report while suspended, failed or awaiting reconciliation.
    pub report: Option<String>,
    /// Allocation and release diagnostics.
    pub warnings: Vec<String>,
}

/// A child operation retains the whole delivery, including unsuccessful
/// events. Check its correlation and replay the original delivery rules.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Delivery {
    target: Target,
    attempt: Attempt,
    events: Vec<Fact>,
}

impl Delivery {
    fn report(self, attempt: &Attempt, target: &Target) -> Result<String, String> {
        if &self.attempt != attempt || &self.target != target {
            return Err("worker report belongs to a different attempt".into());
        }
        let key = serde_json::to_string(attempt).map_err(|e| e.to_string())?;
        let mut session = WorkerSession::new(key.clone());
        for event in self.events {
            session.observe(&key, event)?;
        }
        match session.response() {
            Some(WorkerResponse::Report(text)) => Ok(text.clone()),
            _ => Err("invalid worker report delivery".into()),
        }
    }
}

impl Execution<'_> {
    /// Dispatch one assignment or recover its previous result.
    ///
    /// # Errors
    ///
    /// Conflicting input, unavailable slot, lost journal update or backend error.
    /// Inspect the operation before deciding whether a new launch is safe.
    pub fn run(
        &mut self,
        work: &Work,
        id: OperationId,
        scope: String,
        job: &Assignment,
    ) -> Result<Run, String> {
        self.run_with_scratch(work, id, scope, job, &[])
    }

    /// Append scratch-only evidence after the assignment's regular materials.
    /// Work binds each supplement by its label, SHA-256 and length. Use
    /// non-sensitive labels. Scratch files survive release and any text a
    /// worker quotes in its reply remains in the delivery.
    ///
    /// # Errors
    ///
    /// The same failures as [`Self::run`], including changed supplements
    /// when replaying an existing operation.
    pub fn run_with_scratch(
        &mut self,
        work: &Work,
        id: OperationId,
        scope: String,
        job: &Assignment,
        transient: &[(String, String)],
    ) -> Result<Run, String> {
        let target = self.backend.target(&job.name);
        let encoded = if transient.is_empty() {
            // Preserve the original wire bytes of existing launch requests.
            serde_json::to_vec(&(&target, job))
        } else {
            let supplements = transient
                .iter()
                .map(|(label, text)| (label, Artifact::of(text.as_bytes())))
                .collect::<Vec<_>>();
            serde_json::to_vec(&(&target, job, supplements))
        }
        .map_err(|e| e.to_string())?;
        let input = self.store.put(&encoded)?;
        let work = self.store.reserve(
            work,
            id.clone(),
            scope,
            vec![Action {
                effect: Effect::Launch,
                input: input.clone(),
            }],
        )?;
        let op = work
            .operations()
            .iter()
            .find(|op| op.id() == &id)
            .ok_or("missing launch")?;
        let (_, ticket, status) = op.actions().next().ok_or("missing action")?;
        if op.cancelled() || !matches!(status, Status::Queued | Status::Absent) {
            let report = match status {
                Status::Reported(a) if !op.cancelled() => {
                    let delivery: Delivery =
                        serde_json::from_slice(&self.store.read(a)?).map_err(|e| e.to_string())?;
                    Some(delivery.report(ticket.ok_or("missing launch attempt")?, &target)?)
                }
                _ => None,
            };
            return Ok(Run {
                work,
                report,
                warnings: vec![],
            });
        }
        self.backend.preflight(&job.name)?;
        // A crash between allocation and Started must still leave a searchable
        // correlation in the pool listing.
        let key = serde_json::to_value(&id).map_err(|e| e.to_string())?;
        let key = key.as_str().ok_or("missing operation key")?;
        let agent = parse_agent(&format!("worker-{key}"))?;
        let held = worker_leases(self.root, &agent.name)?;
        if !held.is_empty() {
            return Err(format!("{} still holds take and slot pairs {held:?}. Inspect every checkout and scratch directory and establish whether a process is active before releasing or retrying.",agent.name));
        }
        let outcome = lease(self.root, vec![agent], Some(job.commit.clone()));
        let mut warnings = outcome.warnings;
        let taken = outcome.result.map_err(|e| format!("{e} {warnings:?}"))?;
        let mut safe = true;
        let result = self.invoke(
            &work,
            &id,
            (job, transient),
            (&input, target),
            &taken,
            &mut safe,
        );
        let location = format!(
            "take {} slot {} scratch {}",
            taken.take,
            taken.slots[0].slot,
            taken.slots[0].scratch.display()
        );
        if safe {
            if let Err(e) = release_take(self.root, &taken.take, &[]) {
                warnings.push(format!("inspect {location} after release error: {e}"));
            }
        } else {
            warnings.push(format!("retained {location} pending reconciliation"));
        }
        let (work, report) = result.map_err(|e| format!("{e} ({location}) {warnings:?}"))?;
        Ok(Run {
            work,
            report,
            warnings,
        })
    }

    fn invoke(
        &mut self,
        work: &Work,
        id: &OperationId,
        (job, transient): (&Assignment, &[(String, String)]),
        (input, target): (&Artifact, Target),
        taken: &Taken,
        safe: &mut bool,
    ) -> Result<(Work, Option<String>), String> {
        let slot = &taken.slots[0];
        if job.commit != taken.commit || (job.materials.is_empty() && transient.is_empty()) {
            return Err("missing materials or unpinned checkout".into());
        }
        let mut scope = format!(
            "Read each listed numbered file in full in this directory. The reference checkout is {}. Use its tracked files only for requested supplements. Limit all searches and listings to these files and that checkout. Do not follow references outside them, including command paths, parent directories or sibling checkouts. Request missing evidence from the main session.",
            slot.path.display()
        );
        for (i, (label, text)) in job.materials.iter().chain(transient).enumerate() {
            let name = format!("material-{}.md", i + 1);
            let mut file =
                std::fs::File::create_new(slot.scratch.join(&name)).map_err(|e| e.to_string())?;
            file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
            scope.push_str(&format!("\n{name}: {label:?}"));
        }
        let (_, dispatch) = self.store.claim(work, id, 0)?;
        let ticket = dispatch.attempt;
        let key = serde_json::to_string(&ticket).map_err(|e| e.to_string())?;
        let request = WorkerRequest {
            attempt: key.clone(),
            role: job.name.clone(),
            instructions: job.instructions.clone(),
            contract: job.contract.clone(),
            revision: input.digest().into(),
            scope,
            directory: slot.scratch.clone(),
            timeout: Duration::from_secs(900),
        };
        let mut session = WorkerSession::new(key.clone());
        *safe = false;
        self.backend.run(&request, self.cancel, &mut |event| {
            if let Fact::Started(identity) = &event {
                let identity = format!(
                    "{} take={} slot={} {identity}",
                    target.harness, taken.take, slot.slot
                );
                observe(
                    self.store,
                    &ticket,
                    "started",
                    Observation::Started(identity),
                )?;
            }
            session.observe(&key, event)
        })?;
        let delivery = Delivery {
            target,
            attempt: ticket.clone(),
            events: session.events().to_vec(),
        };
        let source = self
            .store
            .put(&serde_json::to_vec(&delivery).map_err(|e| e.to_string())?)?;
        let (observation, report) = match session.response() {
            Some(WorkerResponse::Report(text)) => (Observation::Report(source), Some(text.clone())),
            Some(response) => {
                let (text, alternatives) = match response {
                    WorkerResponse::Question {
                        question,
                        alternatives,
                        ..
                    } => (question.clone(), alternatives.clone()),
                    _ => (
                        "Incomplete assignment. Review the worker response before continuing."
                            .into(),
                        vec![],
                    ),
                };
                (
                    Observation::Question(Question {
                        text,
                        alternatives,
                        source,
                        required: Authority::Main,
                    }),
                    None,
                )
            }
            None => {
                let fact = if matches!(session.events(), [Fact::NotStarted(_)]) {
                    Observation::NotStarted(source)
                } else {
                    Observation::Failure(source)
                };
                (fact, None)
            }
        };
        let settled = !matches!(observation, Observation::Failure(_));
        let current = observe(self.store, &ticket, "result", observation)?;
        *safe = settled;
        Ok((current, report))
    }
}

fn observe(
    store: &Store,
    ticket: &Attempt,
    label: &str,
    observation: Observation,
) -> Result<Work, String> {
    store
        .receive(Event {
            id: format!("{label}-{}", ticket.revision),
            attempt: ticket.clone(),
            observation,
        })
        .map(|(w, _)| w)
}

/// Matching provider session strings confer no authority on a report.
/// Catches dropping the target comparison from delivery replay or
/// extending the original launch input with an empty supplemental list.
#[test]
fn same_native_session() {
    use knowledge_architect_agents::Scripted;
    let (dir, store, work) = crate::ground::tests::repository();
    let events = vec![
        Fact::Started("local".into()),
        Fact::Session("identical".into()),
        Fact::Reply(WorkerResponse::Report("report".into())),
        Fact::Exited(Some(0)),
    ];
    let job = Assignment {
        name: "review".into(),
        commit: knowledge_architect_git::rev_parse(dir.path(), "HEAD").unwrap(),
        instructions: "read".into(),
        contract: "report".into(),
        materials: vec![("matter".into(), "data".into())],
    };
    let result = Execution {
        root: dir.path(),
        store: &store,
        backend: &mut Scripted(events.clone()),
        cancel: &AtomicBool::new(false),
    }
    .run(&work, store.operation_id().unwrap(), "check".into(), &job)
    .unwrap();
    let (action, ticket, _) = result.work.operations()[0].actions().next().unwrap();
    let original = Scripted(vec![]).target(&job.name);
    assert_eq!(
        store.read(&action.input).unwrap(),
        serde_json::to_vec(&(original, &job)).unwrap()
    );
    let attempt = ticket.unwrap();
    let target = |name: &str| Target {
        harness: name.into(),
        model: None,
    };
    for harness in ["claude", "codex"] {
        let delivery = Delivery {
            attempt: attempt.clone(),
            target: target(harness),
            events: events.clone(),
        };
        assert_eq!(
            delivery.report(attempt, &target("claude")).is_ok(),
            harness == "claude"
        );
    }
}

/// Only labels and content addresses enter the assignment receipt.
/// Equal-length edits prevent replay. Catches dropping the supplemental
/// digest, embedding the raw content or skipping the scratch write.
/// A second writer advances Work before both receipts. Replay retains
/// both records and the report. Mutation omits saving the terminal fact.
#[test]
fn scratch_evidence() {
    const SECRET: &str = "private evidence α";
    struct Reader<'a>(&'a Path, &'a Work);
    impl Backend for Reader<'_> {
        fn target(&self, _: &str) -> Target {
            Target {
                harness: "reader".into(),
                model: None,
            }
        }

        fn run(
            &mut self,
            req: &WorkerRequest,
            _: &AtomicBool,
            emit: &mut dyn FnMut(Fact) -> Result<(), String>,
        ) -> Result<(), String> {
            let read = |name: &str| std::fs::read_to_string(req.directory.join(name)).unwrap();
            assert_eq!(read("material-1.md"), "public");
            assert_eq!(read("material-2.md"), SECRET);
            assert!(req.scope.contains("material-2.md: \"tools\""));
            assert!(!req.prompt().contains(SECRET));
            let sibling = Store::open(self.0)?;
            let record = |reason: &str| {
                let current = sibling.inspect(self.1.id())?.unwrap();
                sibling.record(
                    &current,
                    knowledge_architect_work::Record::Raise {
                        reason: reason.into(),
                        source: sibling.put(b"independent finding")?,
                    },
                )
            };
            record("before start")?;
            emit(Fact::Started("local".into()))?;
            record("before report")?;
            emit(Fact::Reply(WorkerResponse::Report("read".into())))?;
            emit(Fact::Exited(Some(0)))
        }
    }
    let (dir, store, work) = crate::ground::tests::repository();
    let job = Assignment {
        name: "review".into(),
        commit: knowledge_architect_git::commit_of(dir.path(), "HEAD").unwrap(),
        instructions: "read".into(),
        contract: "report".into(),
        materials: vec![("source".into(), "public".into())],
    };
    let id = store.operation_id().unwrap();
    let run = |label: &str, text: &str| {
        Execution {
            root: dir.path(),
            store: &store,
            backend: &mut Reader(dir.path(), &work),
            cancel: &AtomicBool::new(false),
        }
        .run_with_scratch(
            &work,
            id.clone(),
            "test".into(),
            &job,
            &[(label.into(), text.into())],
        )
    };
    let first = run("tools", SECRET).unwrap();
    assert_eq!(first.report.as_deref(), Some("read"));
    assert_eq!(first.work.records().count(), work.records().count() + 2);
    let replay = run("tools", SECRET).unwrap();
    assert_eq!(replay.report, first.report);
    assert_eq!(replay.work, first.work);
    assert!(run("tools", "private evidence β").is_err());
    assert!(run("other", SECRET).is_err());
    let (action, _, _) = first.work.operations()[0].actions().next().unwrap();
    let stored = String::from_utf8(store.read(&action.input).unwrap()).unwrap();
    assert!(!stored.contains(SECRET));
    let input: serde_json::Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(
        input[2],
        serde_json::json!([["tools", Artifact::of(SECRET.as_bytes())]])
    );
}

/// An interruption after taking a slot leaves no process receipt. A retry
/// identifies every matching lease and preserves even unexpected files.
/// Mutation skips reconciliation when two takes have the same worker name.
#[test]
fn interrupted_take() {
    use knowledge_architect_agents::Scripted;
    let (dir, store, work) = crate::ground::tests::repository();
    let root = dir.path();
    let job = Assignment {
        name: "review".into(),
        commit: knowledge_architect_git::rev_parse(root, "HEAD").unwrap(),
        instructions: "read".into(),
        contract: "report".into(),
        materials: vec![("item".into(), "data".into())],
    };
    let mut backend = Scripted(vec![]);
    let input = store
        .put(&serde_json::to_vec(&(backend.target(&job.name), &job)).unwrap())
        .unwrap();
    let id = store.operation_id().unwrap();
    let work = store
        .reserve(
            &work,
            id.clone(),
            "check".into(),
            vec![Action {
                effect: Effect::Launch,
                input,
            }],
        )
        .unwrap();
    let name = format!(
        "worker-{}",
        serde_json::to_value(&id).unwrap().as_str().unwrap()
    );
    let take = || {
        lease(
            root,
            vec![parse_agent(&name).unwrap()],
            Some(job.commit.clone()),
        )
        .result
        .unwrap()
    };
    let a = take();
    let b = take();
    let path = a.slots[0].scratch.join("unexpected");
    std::fs::write(&path, "keep").unwrap();
    let error = Execution {
        root,
        store: &store,
        backend: &mut backend,
        cancel: &AtomicBool::new(false),
    }
    .run(&work, id, "check".into(), &job)
    .err()
    .unwrap();
    assert!(
        error.contains(&a.take) && error.contains(&b.take),
        "{error}"
    );
    assert_eq!(worker_leases(root, &name).unwrap().len(), 2);
    assert_eq!(std::fs::read_to_string(path).unwrap(), "keep");
}
