//! Which messages and files still quote the old subject of a commit that a rewrite changes? See
//! `design@history@old-subjects-still-quoted`.

use crate::rewrite;
use knowledge_architect_git::{self as git, ObjectId, Source};
use std::path::Path;

/// The lines of the plan that name each place where an old subject is still quoted.
///
/// `replaced` holds the old message of each commit that changes, with the message that takes its
/// place. For a commit folded into another, that is the message of the other. `kept` holds every
/// commit of the range that remains, under its present id but with the message it will have. A
/// mention that the same run repairs is then no longer reported. The files are those of `head`,
/// which must have the files of the new tip.
///
/// # Errors
///
/// Git cannot read the files.
pub(crate) fn lines(
    top: &Path,
    head: &ObjectId,
    replaced: &[(&[u8], &[u8])],
    kept: &[(&ObjectId, &[u8])],
) -> Result<Vec<String>, String> {
    let failed = |e| format!("cannot search the files of HEAD for an old subject: {e}");
    let mut subjects: Vec<String> = Vec::new();
    for (old, new) in replaced {
        subjects.extend(lost_subject(old, new).filter(|s| !subjects.contains(s)));
    }
    let mut lines = Vec::new();
    for subject in subjects {
        let mut places: Vec<String> = kept
            .iter()
            .filter(|(_, message)| {
                on_one_line(&String::from_utf8_lossy(message)).contains(&subject)
            })
            .map(|(id, message)| format!("    commit {id} {}", rewrite::subject(message)))
            .collect();
        // Git looks at one line at a time and would miss a wrapped quotation. So it only finds the
        // files that can hold one.
        let words: Vec<&str> = subject.split(' ').collect();
        let files = git::files_with_words(top, head, &words).map_err(failed)?;
        let texts = git::blobs(top, Source::Commit(head.as_str()), &files).map_err(failed)?;
        places.extend(
            texts
                .iter()
                .filter(|(_, text)| on_one_line(text).contains(&subject))
                .map(|(path, _)| format!("    {}", path.display())),
        );
        if !places.is_empty() {
            lines.push(format!("old subject still quoted: {subject}"));
            lines.extend(places);
        }
    }
    Ok(lines)
}

/// What to look for once `new` replaces the message `old`, or `None` if a quotation of the old
/// subject still leads to a commit or could not be told from ordinary text.
///
/// Many quotations leave out the `[component]` in front, so the subject is looked for without it,
/// unless only that part changed.
fn lost_subject(old: &[u8], new: &[u8]) -> Option<String> {
    let whole = on_one_line(&rewrite::subject(old));
    let new = on_one_line(&String::from_utf8_lossy(new));
    let bare = whole
        .strip_prefix('[')
        .and_then(|rest| rest.split_once("] "))
        .map_or(whole.as_str(), |(_, bare)| bare);
    // One or two words, such as `Fix typos`, would be found all over the files.
    let lost = [bare, &whole]
        .into_iter()
        .find(|s| s.split(' ').count() > 2 && !new.contains(s));
    lost.map(str::to_string)
}

/// `text` with a single space for each run of white space, since most quotations of a subject in a
/// message are wrapped.
fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plan that looks for too little hides a stale mention, and one that looks for too much is
    /// not read.
    #[test]
    fn a_subject_is_looked_for_only_where_its_quotation_leads_nowhere() {
        for (old, new, wanted) in [
            (
                "Add the parser\n\nb\n",
                "Read dates\n\nb\n",
                Some("Add the parser"),
            ),
            (
                "[a] Add the parser\n",
                "[a] Read dates\n",
                Some("Add the parser"),
            ),
            (
                "[a] Add the parser\n",
                "[a, b] Add the parser\n",
                Some("[a] Add the parser"),
            ),
            ("[a] Fix typos\n", "[a] Read dates\n", Some("[a] Fix typos")),
            ("Fix typos\n", "Read dates\n", None),
            // Searching the log for the old text still finds these commits.
            ("Add the parser\n", "Add the parser for dates\n", None),
            ("Add the parser\n", "Read dates\n\nAdd the\nparser\n", None),
            ("Add the parser\n\nold\n", "Add the parser\n\nnew\n", None),
        ] {
            assert_eq!(
                lost_subject(old.as_bytes(), new.as_bytes()).as_deref(),
                wanted,
                "{old:?} {new:?}"
            );
        }
    }
}
