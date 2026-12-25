//! Planning a mutation, reversing it, and the record that survives a kill.
//!
//! The patch tests run the real `git apply`, since a hunk header that is wrong by one still looks
//! right.

mod links;
mod live;

use links::link_file;
use live::Live;
use std::fs;
use std::path::Path;
use std::process::Command;

use knowledge_architect_mutate::{
    plan_replace, record_dir, restore_verdict, single_hunk_diff, target_is_mutable, PlanError,
    Record, RestoreVerdict,
};

/// A directory of the test's own, removed when dropped.
fn temp_dir(tag: &str) -> tempfile::TempDir {
    tempfile::TempDir::with_prefix(format!("klarch-mutate-harness-{tag}-"))
        .expect("creating the temp dir")
}

// ---- plan_replace: the mutation names exactly one site ----

#[test]
fn plan_replace_substitutes_exactly_one_site() {
    let src = "alpha\nbeta\ngamma\n";
    assert_eq!(
        plan_replace(src, "beta", "BETA").expect("unique pattern"),
        "alpha\nBETA\ngamma\n"
    );
}

#[test]
fn plan_replace_refuses_an_absent_pattern() {
    // As when a formatter has wrapped the line that the caller meant.
    assert_eq!(
        plan_replace("alpha\nbeta\n", "delta", "DELTA"),
        Err(PlanError::NotFound)
    );
}

#[test]
fn plan_replace_refuses_a_repeated_pattern_and_names_the_count() {
    assert_eq!(
        plan_replace("x\nx\nx\n", "x", "y"),
        Err(PlanError::NotUnique(3))
    );
}

#[test]
fn plan_replace_counts_overlapping_placements() {
    // `str::matches` counts one here, and the mutation would then take the first of the two places
    // without a word.
    assert_eq!(
        plan_replace("AAAA", "AAA", "B"),
        Err(PlanError::NotUnique(2))
    );
    assert_eq!(plan_replace("AAA", "AAA", "B"), Ok("B".to_string()));
}

#[test]
fn plan_replace_counts_placements_across_multibyte_text() {
    // A search that goes on byte by byte would panic on a slice that starts inside the `é`.
    assert_eq!(
        plan_replace("héllo héllo", "héllo", "x"),
        Err(PlanError::NotUnique(2))
    );
    assert_eq!(
        plan_replace("héllo wörld", "héllo", "x"),
        Ok("x wörld".to_string())
    );
}

#[test]
fn plan_replace_refuses_an_identity_replacement() {
    assert_eq!(
        plan_replace("alpha\n", "alpha", "alpha"),
        Err(PlanError::NoChange)
    );
}

#[test]
fn plan_replace_refuses_an_empty_pattern() {
    assert_eq!(
        plan_replace("alpha\n", "", "x"),
        Err(PlanError::EmptyPattern)
    );
}

// ---- single_hunk_diff: the patch a killed run leaves behind actually works ----

/// Writes `pre` into a fresh git repository, applies the generated patch, and reverses it.
/// Returns (text after apply, text after reverse).
fn apply_and_reverse(pre: &str, post: &str) -> (String, String) {
    let scratch = temp_dir("patch");
    let dir = scratch.path();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            // The patch is compared byte for byte, and the machine's setting could convert it, per
            // `design@mutate@git-converts-no-line-ending`.
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(dir)
            .output()
            .expect("running git");
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q", "."]);

    let target = dir.join("f.rs");
    fs::write(&target, pre).expect("writing the pre-image");
    let patch = single_hunk_diff(pre, post, "f.rs").expect("the texts differ");
    let patch_path = dir.join("m.patch");
    fs::write(&patch_path, &patch).expect("writing the patch");

    git(&["apply", "m.patch"]);
    let after_apply = fs::read_to_string(&target).expect("reading after apply");
    git(&["apply", "-R", "m.patch"]);
    let after_reverse = fs::read_to_string(&target).expect("reading after reverse");

    (after_apply, after_reverse)
}

#[test]
fn patch_round_trips_a_change_in_the_middle() {
    let pre = "a\nb\nc\nd\ne\nf\ng\nh\n";
    let post = "a\nb\nc\nD\ne\nf\ng\nh\n";
    assert_eq!(
        apply_and_reverse(pre, post),
        (post.to_string(), pre.to_string())
    );
}

#[test]
fn patch_round_trips_a_change_on_the_first_line() {
    let pre = "a\nb\nc\nd\n";
    let post = "A\nb\nc\nd\n";
    assert_eq!(
        apply_and_reverse(pre, post),
        (post.to_string(), pre.to_string())
    );
}

#[test]
fn patch_round_trips_a_change_on_the_last_line() {
    let pre = "a\nb\nc\nd\n";
    let post = "a\nb\nc\nD\n";
    assert_eq!(
        apply_and_reverse(pre, post),
        (post.to_string(), pre.to_string())
    );
}

#[test]
fn patch_round_trips_a_file_with_no_trailing_newline() {
    // The `\ No newline at end of file` marker. Without it `git apply` refuses the patch.
    let pre = "a\nb\nc";
    let post = "a\nB\nc";
    assert_eq!(
        apply_and_reverse(pre, post),
        (post.to_string(), pre.to_string())
    );
}

#[test]
fn patch_round_trips_a_mutation_that_removes_the_trailing_newline() {
    let pre = "a\nb\nc\n";
    let post = "a\nb\nc";
    assert_eq!(
        apply_and_reverse(pre, post),
        (post.to_string(), pre.to_string())
    );
}

#[test]
fn patch_round_trips_an_insertion() {
    let pre = "a\nb\nc\n";
    let post = "a\nb\nb2\nb3\nc\n";
    assert_eq!(
        apply_and_reverse(pre, post),
        (post.to_string(), pre.to_string())
    );
}

#[test]
fn patch_round_trips_a_deletion() {
    let pre = "a\nb\nb2\nc\n";
    let post = "a\nc\n";
    assert_eq!(
        apply_and_reverse(pre, post),
        (post.to_string(), pre.to_string())
    );
}

#[test]
fn patch_round_trips_a_multi_line_replacement_in_a_long_file() {
    let pre: String = (0..40).map(|n| format!("line {n}\n")).collect();
    let post = pre.replace("line 20\nline 21\n", "MUTANT\n");
    assert_eq!(apply_and_reverse(&pre, &post), (post.clone(), pre.clone()));
}

#[test]
fn identical_texts_yield_no_patch() {
    assert_eq!(single_hunk_diff("a\nb\n", "a\nb\n", "f.rs"), None);
}

#[test]
fn the_hunk_carries_three_context_lines_either_side() {
    // `git apply -R` refuses when one of these lines was edited. More of them would refuse edits
    // further away. With one alone, the `-C1` that a refused restore prints would gain nothing.
    let pre: String = (0..20).map(|n| format!("line {n}\n")).collect();
    let post = pre.replace("line 10", "MUTANT");
    let patch = single_hunk_diff(&pre, &post, "f.rs").expect("the texts differ");
    assert!(
        patch.contains("@@ -8,7 +8,7 @@"),
        "unexpected hunk header in:\n{patch}"
    );
    assert!(
        patch.contains(" line 7\n"),
        "leading context missing:\n{patch}"
    );
    assert!(
        patch.contains(" line 13\n"),
        "trailing context missing:\n{patch}"
    );
    assert!(
        !patch.contains(" line 6\n"),
        "too much leading context:\n{patch}"
    );
    assert!(
        !patch.contains(" line 14\n"),
        "too much trailing context:\n{patch}"
    );
}

// ---- restore_verdict: when the file may be overwritten ----

#[test]
fn restore_is_safe_only_when_the_file_is_the_recorded_mutant() {
    assert_eq!(
        restore_verdict("MUTANT", "MUTANT", "PRE"),
        RestoreVerdict::Safe
    );
}

#[test]
fn restore_reports_already_restored_when_the_file_holds_the_pre_image() {
    // As a run killed between writing the record and writing the mutant leaves it.
    assert_eq!(
        restore_verdict("PRE", "MUTANT", "PRE"),
        RestoreVerdict::AlreadyRestored
    );
}

#[test]
fn restore_refuses_when_the_file_changed_under_the_harness() {
    // Writing the pre-image here would lose the edit.
    assert_eq!(
        restore_verdict("MUTANT PLUS AN EDIT", "MUTANT", "PRE"),
        RestoreVerdict::FileChanged
    );
}

// ---- the recovery record ----

#[test]
fn the_record_round_trips() {
    let scratch = temp_dir("record");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    assert!(!record.exists());

    record.claim().expect("claiming the record");
    record
        .write("crates/x/src/y.rs", "PRE", "MUTANT", Some("PATCH"))
        .expect("writing the record");
    assert!(record.exists());

    let read = record.read().expect("reading the record");
    assert_eq!(read.target, "crates/x/src/y.rs");
    assert_eq!(read.pre_image, "PRE");
    assert_eq!(read.mutant, "MUTANT");
    assert_eq!(read.patch.as_deref(), Some("PATCH"));

    record.clear().expect("clearing the record");
    assert!(!record.exists());
}

#[test]
fn a_half_written_record_does_not_read_as_present() {
    // `restore` writes nothing back from a record that does not read as present.
    let scratch = temp_dir("partial");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    fs::create_dir_all(&record.dir).expect("creating the record dir");

    fs::write(record.dir.join("pre-image"), "PRE").expect("writing");
    assert!(
        !record.exists(),
        "pre-image alone must not read as a record"
    );

    fs::write(record.dir.join("mutant"), "MUTANT").expect("writing");
    assert!(
        !record.exists(),
        "a missing manifest must not read as a record"
    );

    fs::write(record.dir.join("manifest"), "f.rs").expect("writing");
    assert!(record.exists());

    fs::remove_file(record.dir.join("pre-image")).expect("removing");
    assert!(
        !record.exists(),
        "a record without its pre-image protects nothing"
    );
}

#[test]
fn the_record_holds_the_pre_image_before_it_is_complete() {
    // This sees what is there after `write`, and not in which order it was written.
    let scratch = temp_dir("order");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    record.claim().expect("claiming the record");
    record
        .write("f.rs", "PRE", "MUTANT", None)
        .expect("writing the record");

    assert!(record.dir.join("pre-image").is_file());
    assert!(record.dir.join("mutant").is_file());
    assert!(record.exists());
    // `read` says that there was no patch.
    assert_eq!(record.read().expect("reading").patch, None);
}

// ---- what may be mutated ----

#[test]
fn an_absolute_path_is_refused() {
    // `Path::join` drops the root when its argument is absolute. This file exists, so only its path is
    // a reason to refuse it.
    let outside = std::env::current_exe().expect("the test executable");
    let why = target_is_mutable(Path::new("/repo"), outside.to_str().expect("a UTF-8 path"))
        .expect_err("refused");
    assert!(why.contains("is an absolute path"), "{why}");
}

#[test]
fn a_path_climbing_out_of_the_repository_is_refused() {
    assert!(target_is_mutable(Path::new("/repo"), "../outside.rs").is_err());
    assert!(target_is_mutable(Path::new("/repo"), "a/../../outside.rs").is_err());
}

#[test]
fn a_symlinked_target_is_refused() {
    // A restore would write through the link.
    let scratch = temp_dir("symlink");
    let dir = scratch.path();
    fs::write(dir.join("real.rs"), "content\n").expect("writing");
    link_file(dir.join("real.rs"), dir.join("link.rs"));

    assert!(target_is_mutable(dir, "link.rs").is_err());
    assert!(target_is_mutable(dir, "real.rs").is_ok());
}

// ---- claiming the record ----

#[test]
fn a_second_claim_on_one_record_fails() {
    // Two runs that both got past would mix their files in one record, and a restore could then write
    // the original of one into the file of the other.
    let scratch = temp_dir("claim");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    record.claim().expect("the first claim");
    assert!(record.claim().is_err(), "the second claim must fail");

    record.clear().expect("clearing");
    record.claim().expect("claiming again after a clear");
}

#[test]
fn a_claim_is_visible_before_the_record_is_complete() {
    let scratch = temp_dir("claimed");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    record.claim().expect("claiming");
    assert!(record.claimed(), "the directory is taken");
    assert!(!record.exists(), "but no record has been written into it");
}

#[test]
fn a_record_this_process_claimed_does_not_read_as_owned_by_a_live_run() {
    // Otherwise a process could never restore from a record of its own.
    let scratch = temp_dir("owner");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    record.claim().expect("claiming");
    assert!(!record.owner_is_alive());

    fs::write(record.dir.join("owner-pid"), "not a pid").expect("writing");
    assert!(
        !record.owner_is_alive(),
        "an unreadable owner permits the restore"
    );
}

// Left out on Windows, per `design@knowledge-architect@platform-skips`: the liveness of a
// process there is `issue@mutate@a-run-s-liveness-is-read-wrongly-outside-linux`.
#[test]
#[cfg_attr(
    windows,
    ignore = "the liveness of a run is read wrongly on Windows, which is development workflow"
)]
fn a_record_a_live_process_claimed_reads_as_owned_by_a_live_run() {
    let scratch = temp_dir("live-owner");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    record.claim().expect("claiming");
    let live = Live::start();
    fs::write(record.dir.join("owner-pid"), live.pid().to_string()).expect("writing a live pid");
    assert!(record.owner_is_alive(), "the child is running");
}

// Neither `cargo clean` nor `git clean` reaches there.
#[test]
fn the_record_lives_in_the_git_directory() {
    let scratch = temp_dir("gitdir");
    let dir = scratch.path();
    let init = Command::new("git")
        .args(["init", "-q", "."])
        .current_dir(dir)
        .status()
        .expect("running git init");
    assert!(init.success());
    let record = record_dir(dir).expect("git names the path");
    // The record does not exist yet, so its parent, which does, is what is compared.
    let parent = record.parent().expect("a parent");
    assert_eq!(
        parent.canonicalize().expect("the parent exists"),
        dir.join(".git").canonicalize().expect("the git directory"),
        "found {record:?}"
    );
    assert!(record.ends_with("knowledge-architect-mutate"));
}

// Without the mutant, `restore` has nothing to compare the file with.
#[test]
fn a_record_without_its_mutant_does_not_read_as_present() {
    let scratch = temp_dir("nomutant");
    let dir = scratch.path();
    let record = Record::at(dir.join("current"));
    record.claim().expect("claiming");
    fs::write(record.dir.join("manifest"), "f.rs").expect("manifest");
    fs::write(record.dir.join("pre-image"), "pre").expect("pre-image");
    assert!(!record.exists());
}
