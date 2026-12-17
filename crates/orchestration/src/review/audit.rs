//! Plan a pass over an existing corpus. Each prerequisite denotes a report
//! required for the assignment, never an assumption that its author agreed.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub use knowledge_architect_methodology::review::AuditAxis;

/// Each worker stage requires a separate independent invocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    /// Read entries or walk the corpus through one lens.
    Draft,
    /// Compare shared examples across groups.
    Calibrate,
    /// Try to refute the drafts.
    Verify,
    /// Judge proposed heads individually.
    CreatedHeads,
    /// Reconcile duplicate findings.
    Deduplicate,
    /// Group findings by cause independently.
    Cluster,
    /// Reconcile the proposed causes.
    Merge,
    /// Propose a repair for each cause.
    Repair,
    /// Check every proposed repair independently.
    Check,
    /// Examine interactions across the pass.
    CrossCheck,
    /// Pause for the main session. Never launch a worker here.
    Main,
    /// Judge a committed application separately from the proposal.
    Application,
}

/// Prerequisites always appear earlier in the list. Job ids are local to
/// one pinned axis, pass and corpus, including its declared exclusions.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditJob {
    /// Local dispatch key.
    pub id: String,
    /// Responsibility of this assignment.
    pub stage: Stage,
    /// Subjects to read, including any supplementary calibration sample.
    pub subjects: Vec<String>,
    /// Earlier job ids whose reports must be available.
    pub requires: Vec<String>,
    /// Instructions specific to this stage.
    pub brief: String,
}

fn job(
    id: impl Into<String>,
    stage: Stage,
    subjects: &[String],
    requires: Vec<String>,
    brief: impl Into<String>,
) -> AuditJob {
    AuditJob {
        id: id.into(),
        stage,
        subjects: subjects.to_vec(),
        requires,
        brief: brief.into(),
    }
}

fn validate(subjects: &[String]) -> Result<BTreeSet<&String>, String> {
    let set: BTreeSet<_> = subjects.iter().collect();
    if set.len() != subjects.len()
        || subjects
            .iter()
            .any(|id| id.trim().is_empty() || id.contains(['\n', '\r']))
    {
        return Err("audit subjects must be distinct nonempty single-line ids".into());
    }
    Ok(set)
}

/// Build one pass from the caller's complete ordered inventory. Keep
/// exclusions with the inventory and show them when reporting coverage.
///
/// # Errors
///
/// Subjects must be distinct, exclusions named with reasons, and a
/// nonempty inventory cannot be excluded in its entirety.
pub fn plan(
    axis: AuditAxis,
    subjects: &[String],
    exclusions: &BTreeMap<String, String>,
) -> Result<Vec<AuditJob>, String> {
    let set = validate(subjects)?;
    if exclusions
        .iter()
        .any(|(id, why)| !set.contains(id) || why.trim().is_empty())
    {
        return Err("every audit exclusion needs a listed subject and reason".into());
    }
    let included: Vec<_> = subjects
        .iter()
        .filter(|s| !exclusions.contains_key(*s))
        .cloned()
        .collect();
    let mut jobs = Vec::new();
    if included.is_empty() {
        if !subjects.is_empty() {
            return Err("cannot exclude the entire audit corpus".into());
        }
        jobs.push(job(
            "main",
            Stage::Main,
            &[],
            vec![],
            "Check the inventory against the project. Confirm the corpus really is empty \
            before concluding this pass.",
        ));
        return Ok(jobs);
    }
    match axis {
        AuditAxis::AgenticWorkflow => workflow(&mut jobs, &included),
        AuditAxis::DesignRecord | AuditAxis::Tripwire => records(&mut jobs, axis, &included),
    }
    let reports = jobs.iter().map(|j| j.id.clone()).collect();
    jobs.push(job(
        "cross-check",
        Stage::CrossCheck,
        &included,
        reports,
        "Reconcile every finding with its original draft, verdict and checks. \
            Identify overlapping edits, false references, stale issues and tripwires. \
            Propose a disposition per finding and list gaps. Never apply edits.",
    ));
    let reports = jobs.iter().map(|j| j.id.clone()).collect();
    jobs.push(job(
        "main",
        Stage::Main,
        &included,
        reports,
        "Read the report, exclusions, calibration and disputed drafts, owner and \
            tripwire flags, all proposals and checks, and samples of refuted and \
            conforming drafts. Correct mistaken readings and repeat affected \
            verification. Settle each disposition, refer unresolved choices and net \
            instruction growth to the owner before applying. Preserve rulings and \
            counts. Check the application separately and recheck the full axis until \
            the owner stops.",
    ));
    Ok(jobs)
}

fn component(id: &str) -> &str {
    match id.split_once('@') {
        Some((_, tail)) => tail.split_once('@').map_or("", |(name, _)| name),
        None => "",
    }
}

// Pack small components whole in first-fit order. Split oversized
// components alone into balanced contiguous ranges.
fn groups(subjects: &[String], limit: usize) -> Vec<Vec<String>> {
    let mut components: Vec<Vec<String>> = Vec::new();
    let mut positions = BTreeMap::new();
    for id in subjects {
        let i = *positions.entry(component(id)).or_insert_with(|| {
            components.push(Vec::new());
            components.len() - 1
        });
        components[i].push(id.clone());
    }
    let mut result: Vec<(bool, Vec<String>)> = Vec::new();
    for entries in components {
        let n = entries.len();
        if n > limit {
            let count = n.div_ceil(limit);
            let mut rest = entries.into_iter();
            for index in 0..count {
                let size = n / count + usize::from(index < n % count);
                result.push((false, rest.by_ref().take(size).collect()));
            }
        } else if let Some((_, group)) = result
            .iter_mut()
            .find(|(pack, g)| *pack && g.len() + n <= limit)
        {
            group.extend(entries);
        } else {
            result.push((true, entries));
        }
    }
    result.into_iter().map(|(_, g)| g).collect()
}

fn sample(subjects: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut sample: Vec<_> = subjects
        .iter()
        .filter(|id| seen.insert(component(id)))
        .take(5)
        .cloned()
        .collect();
    for id in subjects {
        if sample.len() == 5 {
            break;
        }
        if !sample.contains(id) {
            sample.push(id.clone())
        }
    }
    sample
}

const VERIFY: &str = "Check quotations and claims against original evidence, owner attributions \
            against the question answered. Read prior pass history and reports, kept \
            rulings and whole relevant issues. Mark known only with a reason to wait. \
            Give verified, refuted or plausible with grounds. Flag firing evidence and \
            challenged rulings for the main session. On recheck classify old or new \
            words, preserving moves and reflows as old.";

fn records(jobs: &mut Vec<AuditJob>, axis: AuditAxis, subjects: &[String]) {
    let design = axis == AuditAxis::DesignRecord;
    let groups = groups(subjects, if design { 60 } else { 30 });
    let shared = sample(subjects);
    let mut drafts = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        let id = format!("draft-{}", i + 1);
        drafts.push(id.clone());
        let mut assigned = group.clone();
        assigned.extend(shared.iter().filter(|id| !group.contains(id)).cloned());
        let rules = if design {
            "Judge eligibility, argument, losing alternatives, principle precedence, \
            subject split and component placement. Exclude code truth and restatements."
        } else {
            "Read each guarded entry whole and history for owner grounds. Judge each \
            watch against its standard and lifecycle, recording condition or exit, \
            proposed edit and horizon if kept."
        };
        jobs.push(job(
            id,
            Stage::Draft,
            &assigned,
            vec![],
            format!(
                "Draft one evidenced verdict per assigned entry. The first {} are yours, the \
            rest are additional calibration entries. {rules}",
                group.len()
            ),
        ));
    }
    jobs.push(job(
        "calibrate",
        Stage::Calibrate,
        &shared,
        drafts.clone(),
        "Compare every group's verdict for each sample entry. Propose readings for \
            disagreements and flag unresolved alternatives.",
    ));
    for (i, (group, draft)) in groups.iter().zip(drafts).enumerate() {
        let rules = if design {
            "Refute each proposed change and sample at least one conforming draft if \
            present. Revisit all drafts relying on a mistaken rule."
        } else {
            "Refute every draft. Repeat commands supporting counts, firing and horizons. \
            Revisit related drafts on a mistaken condition or exit."
        };
        jobs.push(job(
            format!("verify-{}", i + 1),
            Stage::Verify,
            group,
            vec![draft, "calibrate".into()],
            format!(
                "Judge only this group's own entries. Reassess drafts affected by \
            calibration. {rules} {VERIFY}"
            ),
        ));
    }
    if design {
        for (i, group) in groups.iter().enumerate() {
            jobs.push(job(
                format!("heads-{}", i + 1),
                Stage::CreatedHeads,
                group,
                vec![format!("draft-{}", i + 1), format!("verify-{}", i + 1)],
                "Judge each head created by a verified split, merge, rename, move or retitle \
            individually. List each with its independent verdict or state explicitly \
            that none were proposed.",
            ));
        }
    }
}

// L2's four walkers have distinct activity groups. The other repeated
// lenses intentionally seek independent readings of the same material.
const LENSES: [(&str, usize); 11] = [
    ("Find incompatible instructions or terms.", 3),
    (
        "Walk every handoff, check and exit in this activity group",
        4,
    ),
    (
        "Find instructions admitting two readings with different acts.",
        2,
    ),
    (
        "Find required inputs missing from every text. Separate predictions from \
            demonstrated gaps.",
        2,
    ),
    ("Test pointers and restatements against their homes.", 1),
    (
        "Compare project additions and local instructions against bundled guidance.",
        2,
    ),
    (
        "Compare instructions with the checker's documentation and command help.",
        2,
    ),
    (
        "Compare verdict standards for overlapping checks on the same text.",
        1,
    ),
    ("Test whether each statement changes a necessary act.", 2),
    (
        "Trace each subject across its homes and moments of delivery.",
        1,
    ),
    (
        "Judge arrangement, order and split groups within each text.",
        2,
    ),
];
const ACTIVITIES: [&str; 4] = [
    "design, component creation, planning, execution, decisions and issues",
    "development, review and merge",
    "audit and retrospective",
    "setup, pin changes, goals and agent configuration",
];

fn workflow(jobs: &mut Vec<AuditJob>, subjects: &[String]) {
    let mut verify = Vec::new();
    for (i, (lens, count)) in LENSES.iter().enumerate() {
        for n in 0..*count {
            let key = format!("l{}-{}", i + 1, n + 1);
            let draft = format!("draft-{key}");
            let instruction = if i == 1 {
                format!(
                    "{lens} — {}.",
                    ACTIVITIES.get(n).expect("one activity per L2 walker")
                )
            } else {
                lens.to_string()
            };
            jobs.push(job(
                draft.clone(),
                Stage::Draft,
                subjects,
                vec![],
                format!(
                    "Read the entire instruction corpus before drafting. {instruction} Give \
            evidence per finding, including interactions across files. Exclude scoped \
            instructions, registers, checker implementation and owner behaviour. Keep \
            machine-local content private."
                ),
            ));
            verify.push((format!("verify-{key}"), draft));
        }
    }
    let mut verified = Vec::new();
    for (id, draft) in verify {
        verified.push(id.clone());
        jobs.push(job(
            id,
            Stage::Verify,
            subjects,
            vec![draft],
            format!(
                "Read the entire corpus and try to refute every finding. Separate project \
            and bundled sides. {VERIFY}"
            ),
        ));
    }
    jobs.push(job(
        "deduplicate",
        Stage::Deduplicate,
        subjects,
        verified,
        "Merge duplicate findings, retaining original identities, evidence and \
            dissent. On recheck inspect blame and compare normalized defect words \
            across the prior corpus. A two-text defect takes the newer classification.",
    ));
    for n in 1..=2 {
        jobs.push(job(
            format!("cluster-{n}"),
            Stage::Cluster,
            subjects,
            vec!["deduplicate".into()],
            "Independently group findings by cause. Account for each finding or \
            explicitly report none.",
        ));
    }
    jobs.push(job(
        "merge",
        Stage::Merge,
        subjects,
        vec!["deduplicate".into(), "cluster-1".into(), "cluster-2".into()],
        "Reconcile both groupings by cause. List finding ids for every cause. \
            Account for every finding or explicitly report none.",
    ));
    jobs.push(job(
        "repair",
        Stage::Repair,
        subjects,
        vec!["deduplicate".into(), "merge".into()],
        "Propose one repair for each cause, or explicitly justify no edit. Name the \
            nearest rival and decisive fact. Count added and removed instructions. \
            Separate upstream and local work, leaving predicted gaps for issues.",
    ));
    jobs.push(job(
        "check",
        Stage::Check,
        subjects,
        vec!["merge".into(), "repair".into()],
        "Independently read every proposed repair in the full corpus for \
            contradictions and ambiguous readings. Check the affected goals, decisions \
            and rejected alternatives. Give a verdict per proposal or state explicitly \
            why none apply.",
    ));
}

/// Dispatch a separate judgement on a committed application. The caller
/// supplies the changed entries beyond pure reference repoints and the
/// removed entries, together with the prior evidence in the assignment.
///
/// # Errors
///
/// The two lists must be distinct and disjoint. Workflow repairs are
/// checked as proposals and by full recheck, without an application run.
pub fn application(
    axis: AuditAxis,
    changed: &[String],
    deleted: &[String],
) -> Result<Vec<AuditJob>, String> {
    let mut all = changed.to_vec();
    all.extend_from_slice(deleted);
    validate(&all)?;
    let limit = match axis {
        AuditAxis::DesignRecord => 60,
        AuditAxis::Tripwire => 30,
        AuditAxis::AgenticWorkflow => return Err("workflow repairs require a full recheck".into()),
    };
    let mut jobs = Vec::new();
    for (i, group) in groups(&all, limit).into_iter().enumerate() {
        let brief = match axis {
            AuditAxis::DesignRecord => {
                "Judge each changed entry against all rules and rulings, including dependent \
            issues and watches. Check removals against the authorized outcome."
            }
            _ => {
                "Judge each changed watch with its guarded entry and rulings. Check each \
            deletion against the outcome and the replacement it requires."
            }
        };
        jobs.push(job(
            format!("application-{}", i + 1),
            Stage::Application,
            &group,
            vec![],
            brief,
        ));
    }
    let reports = jobs.iter().map(|j| j.id.clone()).collect();
    jobs.push(job(
        "main",
        Stage::Main,
        &all,
        reports,
        "Verify coverage of the application against its diff. Repair confirmed \
            failures before the full recheck.",
    ));
    Ok(jobs)
}

/// Shipped audit standards and worker briefs. Run the planners with a
/// single placeholder so no live corpus or earlier reports enter the text.
/// The common standard accompanies every worker brief of its axis.
///
/// # Errors
///
/// A planner rejects the inventory example.
pub fn audit_briefs() -> Result<String, String> {
    let subjects = ["<subject>".to_string()];
    let mut text = vec![
        "Examples use one subject. The counts and groups vary by inventory.".to_string(),
        super::report::CONTRACT.into(),
    ];
    for axis in [
        AuditAxis::Tripwire,
        AuditAxis::DesignRecord,
        AuditAxis::AgenticWorkflow,
    ] {
        text.push(format!("## {axis:?}\n{}", axis.standard()));
        let mut jobs = plan(axis, &subjects, &BTreeMap::new())?;
        if axis != AuditAxis::AgenticWorkflow {
            jobs.extend(application(axis, &subjects, &[])?);
        }
        let mut seen = BTreeSet::new();
        for job in jobs {
            if seen.insert(job.brief.clone()) {
                text.push(format!("{}\n{}", job.id, job.brief));
            }
        }
    }
    Ok(text.join("\n\n"))
}

#[cfg(test)]
mod tests;
