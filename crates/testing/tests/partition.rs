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

/// A register without entries is a whole collection with nothing in it, so `partition` exits 0, as
/// `show` of it does, and so is the part of it under one anchor. See `design@cli@exit-code-ladder`.
/// A heading that leaves nothing exits 2, since it may be misspelled.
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

/// A register that could not be read is not an empty one. `partition` then exits 2 and names the
/// place, so nobody concludes that there is no goal to examine. See `design@cli@exit-code-ladder`.
#[test]
fn a_register_nobody_could_read_is_not_called_empty() {
    let (repo, _) = worklist_project("partition-unread");
    let refused = |place: &str| {
        let (text, err, status) = repo.run(&["partition", "goal"]);
        assert_eq!(status, 2, "{text}{err}");
        assert!(text.is_empty(), "{text}");
        assert!(err.contains(place), "{err}");
    };
    repo.write("docs/goals.md", "# Goals\n\n### A goal without a slug\n");
    repo.stage();
    refused("docs/goals.md:3 has no usable identifier");
    std::fs::write(repo.path("docs/goals.md"), b"# Goals \xff\n").expect("invalid UTF-8");
    refused("docs/goals.md cannot be read");
    std::fs::remove_file(repo.path("docs/goals.md")).expect("a tracked file");
    refused("docs/goals.md cannot be read");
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
