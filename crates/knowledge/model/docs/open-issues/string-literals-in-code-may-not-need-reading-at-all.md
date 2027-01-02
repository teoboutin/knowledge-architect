---
kind: question
---
# Reading string literals in code as prose may cost more than it finds

The scan reads a string in Rust code as prose, unless a `let`, a `const` or a `static` binds it, per `design@model@parsers-find-the-prose-in-source-files`. Our own
checker is exempt, by a list of directories compiled into the binary. The owner doubted that anyone would cite an entry
from a string, and asked to discuss whether strings in code should be linted or scanned at all. See
`design@testing@test-files-outside-the-walk` for their words.

## What reading them finds

- **Citations of an external specification, in a project that uses our tools.** Reading no string lost 32 of them, and 17 assertion messages of one crate cite a rule
  behind a marker. Neither figure was taken again. The owner reported that a test there names the rule it exercises, which an extension checks, and that
  reading the string is sensible for that. For references to the entries of a record, they reported that it makes little sense.
- **Citations of the record, in the same project.** On 25 December 2026 a search found 77 lines with one in a string. A dozen are assertion messages that
  name a design, and there were as many in November, when this issue was opened. The others came on 24 December and name an issue. A test of a known defect passes the citation to a helper, as in `issue: "…"`, and fails when the defect changes. In a trial on a small project, `check` reported such a string once its issue was
  gone, which is how someone who closes the issue finds the test. The owner did not have these findings when they made their remark, so bring them up.
- **In this repository, nothing.** On 25 December a search of `gates`, `harnesses`, `testing` and `xtask`, outside the test files that the walk
  leaves out, found only examples in a test of xtask. The search reads single lines:

```sh
git grep -nE '`(design|grounding|issue|goal|principle|assumption|register|path|work)@[^`]+`' -- 'crates/gates/*.rs' 'crates/harnesses/*.rs' 'crates/testing/src/*.rs' 'tools/xtask/*.rs' | grep -vE ':[0-9]+:\s*//'
```

A citation in a string that nothing reads goes stale silently when its entry is renamed, against `goal@documentation-stays-consistent`.

## What it costs

- **Working code is renamed for an identifier coined later.** Two pieces of work, both on 0.11.0:
  - A test passed the display name of a backend to a function, and a new design had the same id
    (2026-12-01-ventus-protocol-slice-2-klarch-workflow, C1).
  - A test named a build directory that had the name of a plan, and two labels of a supervisor equalled the ids of two designs
    (2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow, C3).

  The finding asks to rename the entry. Both sessions renamed the code. The string was data each time.
- **Numbers are taken for rules.** In four places of that project, a test binds a size or an address to a variable only to keep the checker
  from reading it as the number of a rule. Each has a comment that says so.
- **The exemption of our own source.** `design@check@checker-source-literals-are-data` and `design@check@checker-directories-are-compiled-in`
  exist for it, and each new crate of the checker extends the list.
- **The citations in our test files are unchecked.** `klarch` does not contain `testing`, so its test files are not exempt, and the walk leaves them out,
  comments included. On 25 December we read them all, without the mock projects and other data beside them. Eleven files gave 27 findings in phase 3, which left phase 4 unjudged. We looked at them, and all were examples.
- **The special cases of the binding rule** in `path@model@src/source/rs.rs`.

## What is to be decided

Whether strings are read, and for what. The owner asked for this discussion. Ideas so far:

- Read citations in strings and leave the lints on ids out of them. The findings that made people rename code came from those lints.
- Let an extension alone read the citations of its own subject.
- Report a plain id only in a string of several words, or never in the only argument of a call.
- Let a string pass that is one segment of a path, as in `join("name")`. After a `/` it passes today.
- An opt-out in the line.
- Name the `path` form in the repair, for a word that names a file or a directory.

If the rule changes, look again at the exclusion of the test files of `testing`, and at the two designs above.
