//! Exercise the same project sources used for activation and delivery.
use super::*;
use std::collections::BTreeSet;

const SOURCE: &str = r#"
version = 1

[fragments]
location = "Check the listed register titles."
shared = """%% ignored
{{fragment:location}}
Check its dates."""

[[addition]]
id = "date-check"
activity = "ground"
role = "seed-reviewer"
when = ["input-changed", "decision-pending"]
text = """%% maintained here
{{fragment:shared}}
Check its citations."""

[[addition]]
id = "review-notes"
activity = "ground"
role = "seed-reviewer"
text = "List missing dates."
"#;

fn request(role: Role) -> GuidanceRequest {
    GuidanceRequest {
        activity: Activity::Ground,
        role,
        purpose: Some(Purpose::Design),
        revision: "head".into(),
        observed: BTreeSet::from([Condition::DecisionPending, Condition::InputChanged]),
        topics: BTreeSet::new(),
        budget: DeliveryBudget::default(),
    }
}

/// The same observation sends owner routing only to the main agent.
/// Explicit topics recover a missed trigger without bypassing role scope.
/// Mutation caught by removing the role comparison.
#[test]
fn explicit_topics_respect_role() {
    let project = Project::parse(SOURCE).unwrap();
    let main = request(Role::Main).assemble(&project).unwrap();
    assert!(main.page(None).unwrap().text.contains("to the owner"));
    let mut worker = request(Role::Searcher);
    let answer = worker.assemble(&project).unwrap();
    let page = answer.page(None).unwrap();
    assert!(!page.text.contains("to the owner"));
    assert!(!page.text.contains("listed register titles"));
    assert!(answer
        .selections
        .iter()
        .any(|s| s.topic == "repair" && s.reason == Reason::Inactive && s.unit.is_none()));
    worker.topics.insert("repair".into());
    let explicit = worker.assemble(&project).unwrap();
    assert!(explicit
        .page(None)
        .unwrap()
        .text
        .contains("diagnosed lines"));
    worker.topics.insert("routing".into());
    assert!(worker.assemble(&project).is_err());
}

/// Matched conditions converge on one addition after the built-in brief.
/// Nested fragments keep their provenance and strip maintenance comments.
/// Mutation caught by exposing comment lines.
#[test]
fn additions_keep_order_and_sources() {
    let project = Project::parse(SOURCE).unwrap();
    let mut req = request(Role::SeedReviewer);
    let answer = req.assemble(&project).unwrap();
    let page = answer.page(None).unwrap();
    assert_eq!(page.text.matches("listed register titles").count(), 1);
    assert!(!page.text.contains("%%"));
    assert!(page
        .text
        .contains("Check the listed register titles.\nCheck its dates.\nCheck its citations."));
    assert!(
        page.text.find("Grounding / selection").unwrap()
            < page.text.find("Project / date-check").unwrap()
    );
    assert!(
        page.text.find("Project / date-check").unwrap()
            < page.text.find("List missing dates").unwrap()
    );
    let source = answer
        .selections
        .iter()
        .find(|s| s.topic == "project/date-check")
        .unwrap();
    assert_eq!(
        source.fragments,
        BTreeSet::from(["shared".into(), "location".into()])
    );
    assert_eq!(source.reason, Reason::Observed(Condition::InputChanged));
    req.observed.clear();
    assert!(!req
        .assemble(&project)
        .unwrap()
        .page(None)
        .unwrap()
        .text
        .contains("listed register titles"));
    req.topics.insert("project/date-check".into());
    assert!(req
        .assemble(&project)
        .unwrap()
        .page(None)
        .unwrap()
        .text
        .contains("listed register titles"));
}

/// Invalid definitions fail before selection even if the target role is
/// never requested. No replacement can displace an existing requirement.
/// Mutation caught by accepting an obsolete target version.
#[test]
fn validate_before_activation() {
    for invalid in [
        SOURCE.replace("version = 1", "version = 0"),
        SOURCE.replace("seed-reviewer", "stale-role"),
        SOURCE.replace("ground", "stale-target"),
        SOURCE.replace("input-changed", "stale-condition"),
        SOURCE.replace("date-check", "knowledge-architect-reserved"),
        SOURCE.replace("date-check", "review-notes"),
        SOURCE.replace("{{fragment:location}}", "{{fragment:absent}}"),
        SOURCE.replace("{{fragment:location}}", "{{fragment:shared}}"),
        SOURCE.replace("{{fragment:shared}}", "prefix {{fragment:shared}}"),
        format!("{SOURCE}\nreplace=true"),
        "version=1\n[fragments]\na='{{fragment:b}}'\nb='{{fragment:a}}'".into(),
    ] {
        let error = Project::parse(&invalid).err().expect("bad source");
        assert!(error.contains(".knowledge-architect/methodology.toml"));
    }
}

/// A changed project source expires a cursor even when the changed
/// condition was inactive. Changing transport limits preserves it.
/// Mutation caught by omitting the project source from the revision.
#[test]
fn cursor_tracks_inactive_sources() {
    let mut req = request(Role::Main);
    let project = Project::parse(SOURCE).unwrap();
    let first = req.assemble(&project).unwrap().page(None).unwrap();
    req.budget.bytes -= 1;
    assert!(req
        .assemble(&project)
        .unwrap()
        .page(Some(&first.start))
        .is_ok());
    let changed = Project::parse(&SOURCE.replace("its dates", "its status")).unwrap();
    assert!(req
        .assemble(&changed)
        .unwrap()
        .page(Some(&first.start))
        .is_err());
}

/// Both cached and uncached chains must respect the same nesting limit.
/// Mutation caught by trusting a cached expansion irrespective of depth.
#[test]
fn depth_is_independent_of_sort_order() {
    for reverse in [false, true] {
        let name = |i: usize| format!("f{:03}", if reverse { 100 - i } else { i });
        let mut source = format!("version=1\n[fragments]\n{}='leaf'\n", name(0));
        for n in 1..=64 {
            source.push_str(&format!("{}='{{{{fragment:{}}}}}'\n", name(n), name(n - 1)));
            if n == 63 {
                assert!(Project::parse(&source).is_ok());
            }
        }
        assert!(Project::parse(&source).is_err());
    }
}

/// A misplaced comment cannot leak into a prompt or remove an example.
/// Mutation caught by discarding comments inside fences.
#[test]
fn ambiguous_comment_fails() {
    for bad in [
        "  %% leaked",
        "~~~\n%% literal\n~~~",
        "```text\n%% literal\n```",
    ] {
        assert!(Project::parse(&SOURCE.replace("%% maintained here", bad)).is_err());
    }
    assert!(
        Project::parse(&SOURCE.replace("%% maintained here", "~~~\nsample\n~~~\n%% after")).is_ok()
    );
}

/// Every advertised activity delivers its own criteria and only matching
/// project additions. Mutation sends the planning text to bounded work.
#[test]
fn activity_scope() {
    let source = r#"
version = 1
[[addition]]
id = "pending"
activity = "bounded"
role = "main"
when = ["decision-pending"]
text = "project-marker"
"#;
    let project = Project::parse(source).unwrap();
    assert!(Project::parse(&source.replace("main", "searcher")).is_err());
    let mut req = request(Role::Main);
    req.purpose = None;
    let mut documents = BTreeSet::new();
    for &activity in Activity::MAIN {
        req.activity = activity;
        let answer = req.assemble(&project).unwrap();
        let body = answer.document.units.join("\n");
        assert!(body.contains("project-marker") == (activity == Activity::Bounded));
        assert!(answer.document.units.len() >= 2);
        let text = body
            .lines()
            .filter(|s| !s.contains(" / ") && !s.contains("project-marker"))
            .collect::<String>();
        assert!(documents.insert(text), "{activity:?}");
        if activity == Activity::Bounded {
            assert!(body.contains("reopening design"));
        }
    }
    assert_eq!(documents.len(), 16);
    req.activity = Activity::Bounded;
    req.observed.clear();
    assert!(!req
        .assemble(&project)
        .unwrap()
        .document
        .units
        .join("")
        .contains("project-marker"));
    req.topics.insert("project/pending".into());
    assert!(req
        .assemble(&project)
        .unwrap()
        .document
        .units
        .join("")
        .contains("project-marker"));
    req.role = Role::Searcher;
    assert!(req.assemble(&project).is_err());
}

fn main_guidance(activity: Activity) -> String {
    let mut req = request(Role::Main);
    req.activity = activity;
    req.purpose = None;
    req.observed.clear();
    req.assemble(&Project::default())
        .unwrap()
        .document
        .units
        .join("\n")
}

/// The writer gets the quotation exception and its limits at issue creation.
/// Mutation removes the request condition from the issue instructions.
#[test]
fn issue_quotation_requires_owner_request() {
    let issues = main_guidance(Activity::Issues);
    assert!(issues.contains("Attribute owner statements in your own words"));
    assert!(issues.contains("Quote the owner verbatim only at their request"));
    assert!(issues.contains("Mark the quotation in Details as requested by the owner"));
    assert!(issues.contains("for later discussion, never as grounds for a ruling"));
}

/// The first occasion is discoverable before selecting retrospective.
/// Mutation drops plan departure from the session instructions.
#[test]
fn session_routes_retrospective() {
    let session = main_guidance(Activity::Session);
    assert!(session.contains("offer a retrospective once"));
    assert!(session.contains("merge of a branch you worked on"));
    assert!(session.contains("a plan document leaving"));
    assert!(session.contains("the owner saying the session is ending"));
    assert!(session.contains("Defer the offer until the current task ends"));
    assert!(session.contains("Use retrospective only if the owner accepts"));
}

/// A session may reach a decision home during another task. Dropping
/// the harvest or repair prompt leaves the general session rule intact.
#[test]
fn recording_at_the_write() {
    for activity in [
        Activity::Session,
        Activity::Bounded,
        Activity::Execution,
        Activity::Review,
    ] {
        let body = main_guidance(activity);
        assert!(
            body.contains("guidance --activity recording"),
            "{activity:?}"
        );
    }
}

/// A linked upgrade cannot move principal machine files. Treating every
/// adoption as initial setup would also put tracked edits on main.
#[test]
fn upgrade_checkout() {
    let session = main_guidance(Activity::Session);
    assert!(session.contains("initial setup without a usable feature command"));
    let setup = main_guidance(Activity::Setup);
    assert!(setup.contains("on a setup branch"));
    assert!(setup.contains("create the feature worktree with the existing pin"));
    assert!(setup.contains("A linked migration leaves CLAUDE.local.md in place"));
    assert!(setup.contains("preview setup --migrate again at the principal root"));
}

/// Each reader of a worker's lifetime gets its own step: main review and
/// grounding reconcile before release, setup names what the host must
/// contain, and the session discard rule rests on release alone.
/// Mutation drops the termination step from the review instructions.
#[test]
fn worker_lifetime_reaches_each_reader() {
    let review = main_guidance(Activity::Review);
    assert!(review.contains("establish that it has stopped, then run worktree release TAKE"));
    assert!(review.contains("Never replay a paid launch"));
    assert!(!review.contains("The current workers read only"));
    let ground = request(Role::Main)
        .assemble(&Project::default())
        .unwrap()
        .document
        .units
        .join("\n");
    assert!(ground.contains("establish that its activity stopped, then release the take"));
    let setup = main_guidance(Activity::Setup);
    assert!(setup.contains("Harness flags give no containment"));
    assert!(setup.contains("A detached process can outlive it"));
    assert!(setup.contains("move valuable slot work to a branch"));
    let session = main_guidance(Activity::Session);
    assert!(session.contains("Only verified pool ownership and release authorise"));
    assert!(session.contains("Age or location alone establishes neither"));
}
