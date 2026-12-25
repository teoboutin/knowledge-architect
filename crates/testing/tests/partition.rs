//! `klarch partition` in projects whose manifest enables no harness.
mod support;

use support::worklist_project;

/// The inventory leaves out the text of the entries, and `--bodies` adds it.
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

/// A register without entries is an answer, so `partition` exits 0, also for the part of it under
/// one anchor. A heading that matches nothing exits 2, since it may be misspelled. See
/// `design@cli@exit-code-ladder`.
#[test]
fn a_whole_register_without_entries_exits_0() {
    let (repo, _) = worklist_project("partition-empty");
    repo.write("docs/goals.md", "# Goals\n");
    repo.stage();
    let (text, err, status) = repo.run(&["partition", "goal"]);
    assert_eq!(status, 0, "{err}");
    assert!(text.contains("no entry"), "{text}");
    let (text, err, status) = repo.run(&["partition", "goal", "--heading", "Nowhere"]);
    assert_eq!(status, 2, "{text}{err}");
    assert!(err.contains("no entry"), "{err}");
    let (text, err, status) = repo.run(&["partition", "goal", "--anchor", "core-mock"]);
    assert_eq!(status, 0, "{text}{err}");
    assert!(text.contains("no entry under core-mock"), "{text}");
}

/// The entries follow the order in which the README links the documents, since its author chose that
/// order for readers, and not the file names.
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
