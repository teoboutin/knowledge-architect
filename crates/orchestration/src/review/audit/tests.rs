//! Mechanical coverage over invented ids only.
use super::*;

fn graph(jobs: &[AuditJob]) {
    let mut ids = BTreeSet::new();
    for job in jobs {
        assert!(job.requires.iter().all(|id| ids.contains(id)));
        assert!(ids.insert(job.id.clone()));
    }
    let last = jobs.last().unwrap();
    assert_eq!(last.stage, Stage::Main);
    assert_eq!(last.requires.len() + 1, jobs.len());
}

/// Oversized components split evenly and the calibration sample is extra
/// reading. Only the original group supplies the verified draft of record.
/// Catches a verifier starting without the calibration report.
#[test]
fn calibrated_groups() {
    let mut ids: Vec<String> = (0..61).map(|i| format!("design@large@entry-{i}")).collect();
    ids.extend(["principle@one".into(), "rejected@small@two".into()]);
    let jobs = plan(AuditAxis::DesignRecord, &ids, &BTreeMap::new()).unwrap();
    graph(&jobs);
    let at = |stage| jobs.iter().filter(|j| j.stage == stage).collect::<Vec<_>>();
    let sample = at(Stage::Calibrate)[0];
    assert_eq!(sample.requires, ["draft-1", "draft-2", "draft-3"]);
    assert_eq!(sample.subjects.len(), 5);
    for draft in at(Stage::Draft) {
        assert!(sample.subjects.iter().all(|id| draft.subjects.contains(id)));
    }
    let mut verified = vec![];
    for (job, n) in at(Stage::Verify).into_iter().zip([31, 30, 2]) {
        assert_eq!(job.subjects.len(), n);
        assert!(job.requires.contains(&sample.id));
        verified.extend(job.subjects.clone());
    }
    assert_eq!(verified, ids);
    assert_eq!(at(Stage::CreatedHeads).len(), 3);
}

/// Exclusions need both a source in the inventory and a reason. A confirmed
/// empty inventory and withholding everything have different meanings.
/// Catches admitting an unknown excluded subject.
#[test]
fn exclusions() {
    let axis = AuditAxis::Tripwire;
    let ids: Vec<_> = (0..32)
        .map(|i| format!("tripwire@core@watch-{i}"))
        .collect();
    let omit = |id: String, why: &str| BTreeMap::from([(id, why.to_owned())]);
    assert!(plan(axis, &ids, &omit("missing".into(), "why")).is_err());
    assert!(plan(axis, &ids, &omit(ids[0].clone(), " ")).is_err());
    let skip = omit(ids[0].clone(), "excluded");
    assert!(plan(axis, &ids[..1], &skip).is_err());
    assert_eq!(
        plan(axis, &[], &BTreeMap::new()).unwrap()[0].stage,
        Stage::Main
    );
    let jobs = plan(axis, &ids, &skip).unwrap();
    graph(&jobs);
    assert!(jobs
        .iter()
        .all(|j| !j.subjects.contains(&ids[0]) && j.stage != Stage::CreatedHeads));
    assert_eq!(jobs.iter().filter(|j| j.stage == Stage::Draft).count(), 2);
}

/// Each lens sees every source, every drafter has a verifier and two
/// independent groupings reach the repair decision. Catches dropping one cluster.
#[test]
fn whole_workflow() {
    let ids = ["root".into(), "project".into()];
    let jobs = plan(AuditAxis::AgenticWorkflow, &ids, &BTreeMap::new()).unwrap();
    graph(&jobs);
    assert!(jobs.iter().all(|j| j.subjects == ids));
    let drafts: Vec<_> = jobs
        .iter()
        .filter(|j| j.stage == Stage::Draft)
        .map(|j| j.id.clone())
        .collect();
    assert_eq!(drafts.len(), 22);
    assert_eq!(
        jobs.iter()
            .filter(|j| j.id.starts_with("draft-l2-"))
            .map(|j| &j.brief)
            .collect::<BTreeSet<_>>()
            .len(),
        4
    );
    let verify: Vec<_> = jobs
        .iter()
        .filter(|j| j.stage == Stage::Verify)
        .flat_map(|j| j.requires.clone())
        .collect();
    assert_eq!(drafts, verify);
    let merged = jobs.iter().find(|j| j.stage == Stage::Merge).unwrap();
    assert_eq!(merged.requires, ["deduplicate", "cluster-1", "cluster-2"]);
    assert!(jobs
        .iter()
        .any(|j| j.stage == Stage::Check && j.requires.contains(&"repair".into())));
}

/// A deleted watch remains an application obligation. Catches dropping
/// deletions from the application inventory.
#[test]
fn deletion_coverage() {
    let changed = ["current".into()];
    let deleted = ["removed".into()];
    let jobs = application(AuditAxis::Tripwire, &changed, &deleted).unwrap();
    graph(&jobs);
    assert_eq!(jobs[0].stage, Stage::Application);
    assert_eq!(jobs[0].subjects, ["current", "removed"]);
    assert!(application(AuditAxis::Tripwire, &changed, &changed).is_err());
    assert!(application(AuditAxis::AgenticWorkflow, &changed, &deleted).is_err());
}
