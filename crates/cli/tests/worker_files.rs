//! Exercise worker-side and collector-side checks against one frozen search.
use knowledge_architect_agents::OutputFile;
use knowledge_architect_query::SearchSnapshot;
use std::fs;
use std::process::Command;

const QUOTE: &str = "one two three four five six seven eight";
fn report(which: &str) -> String {
    format!("- design@a@{which} | verdict: constrains | against: whole-work | action: none | owner-question: | quote: {QUOTE} | reason: check {which}\n\n## Decided\n\n## Met outside the task\n{which} outside\n")
}

#[test]
fn the_worker_and_collector_judge_the_same_draft() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let assigned = "agent-1 unit design@a@one seed\nagent-2 unit design@a@two\n";
    let work = "subject whole-work\n";
    let mut shown =
        String::from("seed design@a@one\nselected design@a@one\nselected design@a@two\n\n");
    for id in ["one", "two"] {
        shown.push_str(&format!("=== design@a@{id}\n\n```text\ndesign@a@{id}  docs/a.md:1\n\n{QUOTE}\n```\n\n```text\nno references\n```\n\n"));
    }
    for (name, data) in [
        ("agents.txt", assigned),
        ("work.txt", work),
        ("shown.md", &shown),
    ] {
        fs::write(dir.join(name), data).unwrap();
    }
    let snapshot = SearchSnapshot::parse(assigned, work, &shown).unwrap();
    let project = tempfile::tempdir().unwrap();
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_klarch"))
            .args(args)
            .current_dir(project.path())
            .output()
            .unwrap()
    };
    let init = invoke(&["init", ".", "--name", "trial"]);
    assert!(init.status.success(), "{init:?}");
    let one = report("one");
    let wrong = one.replace("three", "missing");
    let task = OutputFile {
        path: "agent-1/report.md".into(),
        template: Some(wrong.as_bytes().to_vec()),
        check: "klarch worklist --check agent-1".into(),
    };
    task.prepare(dir, None).unwrap();
    let check = || invoke(&["worklist", "--check", dir.join("agent-1").to_str().unwrap()]);
    let collect = || {
        task.collect(dir, 4096, |bytes| {
            snapshot.check("agent-1", std::str::from_utf8(bytes).unwrap())
        })
        .unwrap()
    };
    let refused = check();
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let draft = collect();
    assert!(draft.verdict.is_err());
    assert_eq!(draft.bytes, wrong.as_bytes());
    fs::write(dir.join(&task.path), &one).unwrap();
    let corrected = check();
    assert!(corrected.status.success(), "{corrected:?}");
    assert!(collect().verdict.is_ok());
    assert!(!dir.join("agent-2").exists());
    let two = report("two");
    fs::create_dir(dir.join("agent-2")).unwrap();
    fs::write(dir.join("agent-2/report.md"), &two).unwrap();
    let verified = invoke(&["worklist", "--verify", dir.to_str().unwrap()]);
    assert!(verified.status.success(), "{verified:?}");
    let all = snapshot
        .verify(&[("agent-2", &two), ("agent-1", &one)])
        .unwrap();
    assert_eq!(all.verdicts[0].agent, "agent-1");
    for (name, expected) in all.files {
        assert_eq!(fs::read_to_string(dir.join(name)).unwrap(), expected);
    }
}
