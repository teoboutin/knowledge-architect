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

/// The claim: the entries of a register split over documents are divided in the order its README
/// links them, which is the order its owner chose, and not by file name.
#[test]
fn partition_follows_the_order_of_the_readme() {
    let (repo, _) = worklist_project("partition-order");
    std::fs::remove_file(repo.path("docs/goals.md")).expect("the goals");
    repo.write(
        "docs/goals/README.md",
        "# Goals\n\n- [Users](users.md)\n- [Builders](builders.md)\n",
    );
    repo.write(
        "docs/goals/users.md",
        "# Users\n\n### Read `##read-notes`\n",
    );
    repo.write(
        "docs/goals/builders.md",
        "# Builders\n\n### Build `##build-alone`\n",
    );
    repo.stage();
    let (text, err, status) = repo.run(&["partition", "goal", "--partitions", "1"]);
    assert_eq!(status, 0, "{err}");
    let at = |id| text.find(id).unwrap_or_else(|| panic!("{id}\n{text}"));
    assert!(at("read-notes") < at("build-alone"), "{text}");
}
