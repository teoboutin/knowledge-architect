**Generated — do not edit.** `cargo klarch index`

28 entries

| kind | title |
| --- | --- |
| defect | [A pointer or a manifest row holding a backslash or a drive prefix is read by the system's rules, so it passes on Windows and fails on Linux](a-backslash-or-a-drive-prefix-in-a-pointer-is-read-by-the-system.md) |
| defect | [The refusal of a `\[project\] components` row naming the project's root shows the anchor's name as an empty span, not the row as written](a-components-row-naming-the-root-shows-an-empty-name.md) |
| defect | [A heading-shaped line that markdown reads as no heading still defines an entry](a-heading-line-markdown-renders-as-no-heading-defines-an-entry.md) |
| defect | [A path reference that git reads as a pathspec it refuses stops the whole run, and one it reads as the repository's top is misjudged](a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads.md) |
| defect | [A backticked span whose head shortens a kind's name, as `arg@<plan>@<id>` for `argument`, passes the check silent](a-span-whose-head-shortens-a-kind-passes-the-check-silent.md) |
| defect | [A backticked span with an empty head and a slash is reported as malformed, which the candidate rule says is silent](a-span-with-an-empty-head-is-malformed-against-its-head.md) |
| defect | [A `\[changelog\] assembled-url` holding a line break is accepted, and writes a line of its own into every crate's preamble](an-assembled-url-with-a-line-break-injects-a-line-into-every-preamble.md) |
| defect | [An ignored directory cited with no trailing slash gets a verdict that depends on what is on disk](an-ignored-path-with-no-slash-passes-by-build-state.md) |
| defect | [The writers' refusal of an entry whose category is restricted to another crate says the category is not declared](the-index-refusal-of-a-restricted-category-names-it-undeclared.md) |
| design | [A Rust item named in prose has no checked form](a-rust-item-named-in-prose-has-no-checked-form.md) |
| design | [A slug in the definition form inside a quotation is reported as a misplaced definition](a-slug-in-a-quotation-is-reported-as-a-misplaced-definition.md) |
| design | [`entity.rs` is past one read](entity-rs-is-past-one-read.md) |
| design | [`manifest.rs` is past one read](manifest-rs-is-past-one-read.md) |
| design | [`resolver.rs` is past one read](resolver-rs-is-past-one-read.md) |
| design | [`scan.rs` is past one read](scan-rs-is-past-one-read.md) |
| design | [Reading string literals in code as prose may cost more than it finds](string-literals-in-code-may-not-need-reading-at-all.md) |
| design | [The plans layout is read in three units, which no test compares](the-plans-layout-is-read-in-three-units.md) |
| design | [`tree.rs` is past one read](tree-rs-is-past-one-read.md) |
| observation | [Plain `check` under a sparse checkout reports every file outside the cone as an unstaged deletion](check-under-a-sparse-checkout-reports-every-file-outside-the-cone.md) |
| question | [A reference to an anchor's own directory breaks when the anchor moves, where every other reference survives the move](a-reference-to-an-anchor-s-own-directory-breaks-when-the-anchor-moves.md) |
| question | [Would the model's structural findings be better checked at scan time?](the-structural-findings-might-be-checked-at-scan-time.md) |
| todo | [No test builds a package that sets its own `version` and inherits only `publish`, so a mutation of that inheritance survives](a-package-inheriting-only-publish-is-untested.md) |
| todo | [The drop of an empty segment of a `\[walk\]` path is tested by nothing, and its head names only the `.` drop](an-empty-segment-of-a-walk-path-is-dropped-untested.md) |
| todo | [References are read in Markdown and Rust files only](references-are-read-in-markdown-and-rust-only.md) |
| todo | [The questions the walk and the path check ask git about ignored paths, fixed on one branch](the-ignore-questions-of-the-walk-on-one-branch.md) |
| todo | [The scanner's reading of a span or a heading that differs from what the text means, fixed on one branch](the-scanner-s-reading-of-spans-and-headings-on-one-branch.md) |
| todo | [The walk does not report the untracked files git's per-clone exclude file removes from it](the-walk-does-not-report-what-the-per-clone-exclude-file-removes.md) |
| todo | [A row of `\[walk\]` may keep out a file the model requires, and only one such case is reported](the-walk-may-exclude-a-file-the-model-requires.md) |
