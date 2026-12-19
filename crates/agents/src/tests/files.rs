//! Exercise scratch outputs and supplements on real directories.
use super::*;
use std::fs;
use std::path::{Path, PathBuf};

fn output(path: &str, template: Option<&[u8]>) -> OutputFile {
    OutputFile {
        path: path.into(),
        template: template.map(<[u8]>::to_vec),
        check: "cargo klarch check".into(),
    }
}

fn put(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn fails(result: Result<impl std::fmt::Debug, String>, needle: &str) -> bool {
    result.unwrap_err().contains(needle)
}

#[test]
fn absence_and_escapes_are_refused_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let s = dir.path().join("scratch");
    fs::create_dir(&s).unwrap();
    let found = Supplements::collect(&s, 100, 10);
    assert!(found.files.is_empty() && found.gaps.is_empty());
    let collected = output("a.md", None).collect(&s, 9, |_| Ok(()));
    assert!(fails(collected, "a.md"));
    for path in ["../x", "/x", "./x", "a/../..", "supplements/x", ""] {
        let prepared = output(path, Some(b"x")).prepare(&s, None);
        assert!(prepared.is_err(), "{path}");
    }
    let mut unchecked = output("a.md", None);
    unchecked.check.clear();
    assert!(unchecked.prepare(&s, Some(b"x")).is_err());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&s).unwrap().count(), 0);
}

#[test]
fn supplements_skip_hidden_targets_and_scratch_within_visible_limits() {
    let dir = tempfile::tempdir().unwrap();
    let s = dir.path();
    put(&s.join("notes.txt"), b"elsewhere");
    put(&s.join("supplements/a.txt"), b"a");
    put(&s.join("supplements/sub/b.txt"), b"bb");
    put(&s.join("supplements/.hidden"), b"h");
    put(&s.join("supplements/target/x"), b"t");
    put(&s.join("supplements/sub/TARGET/y"), b"t");
    let found = Supplements::collect(s, 100, 100);
    assert!(found.gaps.is_empty(), "{:?}", found.gaps);
    let names: Vec<_> = found.files.keys().cloned().collect();
    assert_eq!(names, [PathBuf::from("a.txt"), "sub/b.txt".into()]);
    assert_eq!(found.files[Path::new("sub/b.txt")], b"bb");
    let bytes = Supplements::collect(s, 2, 100);
    let kept: Vec<_> = bytes.files.keys().cloned().collect();
    assert_eq!(kept, [PathBuf::from("a.txt")]);
    assert!(bytes.gaps[0].contains("at most 1 bytes"));
    let entries = Supplements::collect(s, 100, 1);
    assert_eq!(entries.gaps, ["supplement entry limit reached"]);
}

#[cfg(unix)]
#[test]
fn redirected_paths_are_refused() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let (s, outside) = (dir.path().join("s"), dir.path().join("outside"));
    put(&outside.join("secret"), b"secret");
    fs::create_dir_all(s.join("supplements")).unwrap();
    symlink(outside.join("secret"), s.join("answer.md")).unwrap();
    symlink(outside.join("secret"), s.join("supplements/link")).unwrap();
    symlink(&outside, s.join("sub")).unwrap();
    let collected = output("answer.md", None).collect(&s, 100, |_| Ok(()));
    assert!(fails(collected, "redirected"));
    let prepared = output("sub/new.md", Some(b"x")).prepare(&s, None);
    assert!(fails(prepared, "redirected"));
    assert!(!outside.join("new.md").exists());
    let found = Supplements::collect(&s, 100, 10);
    assert!(found.files.is_empty());
    assert!(found.gaps[0].contains("redirected"));
}

#[test]
fn prepare_copies_template_or_draft_without_overwriting() {
    let dir = tempfile::tempdir().unwrap();
    let s = dir.path();
    let templated = output("out/a.md", Some(b"template"));
    templated.prepare(s, None).unwrap();
    let destination = s.join("out").join("a.md");
    let error = templated.prepare(s, Some(b"draft")).unwrap_err();
    assert!(
        error.contains(&destination.display().to_string()),
        "{error}"
    );
    assert_eq!(fs::read(destination).unwrap(), b"template");
    let reused = output("b.md", Some(b"template"));
    reused.prepare(s, Some(b"draft")).unwrap();
    assert_eq!(fs::read(s.join("b.md")).unwrap(), b"draft");
    let blank = output("c.md", None);
    blank.prepare(s, None).unwrap();
    assert!(!s.join("c.md").exists());
    put(&s.join("c.md"), b"kept");
    assert!(fails(blank.prepare(s, None), "already exists"));
    assert_eq!(fs::read(s.join("c.md")).unwrap(), b"kept");
    let small = templated.collect(s, 3, |_| Ok(()));
    assert!(fails(small, "at most 3 bytes"));
    let bad = |_: &[u8]| Err::<(), _>(vec!["bad".to_owned()]);
    let draft = templated.collect(s, 100, bad).unwrap();
    assert_eq!(draft.bytes, b"template");
    assert_eq!(draft.verdict, Err(vec!["bad".to_owned()]));
}
