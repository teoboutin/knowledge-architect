//! `klarch partition` divides a register with no harness enabled in the manifest.
mod support;

use support::worklist_project;

/// The claim: `partition` answers in a project whose `[agents] harness` is empty, gives an
/// inventory without the text of the entries, and adds the text under `--bodies`.
#[test]
fn partition_needs_no_harness() {
    let (repo, _) = worklist_project("partition-only");
    repo.write(
        "docs/goals.md",
        "# Goals\n\n### One goal `##top-goal`\n\none two three four five six seven eight\n",
    );
    repo.stage();
    let read = |extra: &[&str]| {
        let args = [&["partition", "goal", "--partitions", "4"][..], extra].concat();
        let (text, err, status) = repo.run(&args);
        assert_eq!(status, 0, "{err}");
        text
    };
    let inventory = read(&[]);
    assert!(
        inventory.contains("Partition 1 of 1") && inventory.contains("top-goal"),
        "{inventory}"
    );
    assert!(!inventory.contains("one two three"));
    let full = read(&["--bodies"]);
    assert!(
        full.starts_with(&inventory) && full.contains("one two three"),
        "{full}"
    );
}
