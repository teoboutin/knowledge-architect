# Share 2: 25 entries read before their rename

Read at ca6ecd21a, only reading. All 25 entries were read whole, with the 88 places that `git grep -F` finds for the bare identifiers outside generated files and docs/work/. `cargo klarch show --references-only` names no further place for any of them.
result.json has the entries in the order of the share. Each new name is free in the whole tree outside docs/work/. Each `old_text` occurs once in its file, as a script checked.

## Names I changed, 8 of 25

| Entry | Proposed before | Now | Why |
| --- | --- | --- | --- |
| design@model@assembled-file-not-overwritten | no-assembled-changelog-with-missing-entries | assembled-changelog-written-only-if-nothing-is-lost | The same refusal protects a file written by hand. `path@testing@tests/changelog_checks.rs` line 208 cites the entry for only that, and would read wrongly beside "missing entries". The entry says "refused as a whole if anything would be lost". |
| design@model@a-harvested-slice-is-frozen | material-is-kept-as-observed | material-is-not-checked-and-defines-nothing | "Kept as observed" says again that nobody may change material. `design@check@a-frozen-file-is-guarded-by-the-review` says an edit can be right. Most of the 7 places cite the entry for the exemption from the checks. Only the contents are exempt, since a link to a file in material/ is checked. |
| design@model@cause-words-in-the-resolver | explanation-kept-with-its-condition | model-explains-the-problems-it-detects | "Condition" in this record mostly means the circumstances of a finding. The places cite the entry because the words come from Model and not from the checker. |
| design@model@relies-on-list | relies-on-belongs-to-the-innermost-declaration | a-relies-on-bullet-belongs-to-the-innermost-entry | "Declaration" is the word for a principle or an assumption. A bullet outside one belongs to the subject. |
| design@model@a-file-register-index-is-rows | registers-keep-no-committed-list | file-registers-keep-no-committed-list | The entry itself keeps the committed collections of principles and assumptions, and AGENTS.md lists the goals. Only file registers lost their list. |
| design@methodology@search-record-kept-per-occasion | investigation-reports-kept-with-the-plan | investigation-and-review-reports-kept-with-the-plan | The Review method cites it for critiques and review reports, which the entry covers too. |
| design@mutate@hard-kill-leaves-the-command | what-a-stopped-run-leaves | what-can-leave-a-mutant-or-a-command-behind | Four of the five places cite the part on readers of the output, where no run is stopped. In src/print.rs and src/run.rs a stalled reader would hold the mutant in the file. The fifth is about the command that outlives SIGKILL. The new name covers these three. The other two cite the limit on reading the output after the command ended, which no short name shows. |
| design@gates@gates-scrub-rustc-bootstrap | gates-drop-git-and-bootstrap-variables | gates-drop-repository-and-bootstrap-variables | The entry has a section on why not everything that begins with `GIT_` is removed, such as `GIT_SSH_COMMAND`. The code calls them `REPOSITORY_VARIABLES`. `GIT_INDEX_FILE` is dropped too and is not in that constant. |

The other 17 proposals are true of their entries. Two are narrower than the entry, and I kept them because they state its main answer or the one the title asks.

- `a-verdict-shows-its-evidence`. The entry also explains why a surviving mutation exits with 0, and crates/cli/docs/design/command-line.md cites it for that. The passage still holds.
- `the-caller-writes-the-mutation`. The entry first says why there is a tool at all. `a-tool-applies-and-reverts-the-caller-s-mutation` would hold both, at the cost of length.

## Titles, 4

| Entry | New title | Why |
| --- | --- | --- |
| design@methodology@no-security-axis | Who looks for security problems? | The old one never mentions security. "Why is there no general security reviewer?" would repeat the first heading and leave out unsafe code. |
| grounding@methodology@compatibility-exceptions | Which breaking changes may a minor release of Rust make? | The entry lists classes of change. It says that no class of items is left out, so "which public items" asks something it does not answer. |
| issue@methodology@passages-that-say-the-same-thing-twice | What do Record and Design not tell their readers? | Repetitions and moves are settled. |
| design@methodology@search-record-kept-per-occasion | Keep the reports of investigations and reviews with the plan | "Keep the useful result of a search" suggests keeping the conclusion, which the entry warns against. This is the least certain of the four. |

## Edits, 5

They are in result.json with their reasons.

1. crates/knowledge/model/docs/design/working-documents.md says that harvested/ gave the subject its identifier. False after the rename, so it has to go in the same commit.
2. how-many-examples-do-the-methods-need.md says that we judge the examples in the issue on repetitions. The issue does not do that. The citation goes with the claim.
3. In the issue on repetitions, a heading says that the repetitions and moves are settled.
4. crates/transcript/Cargo.toml cites the security entry for the ban on `unsafe`. `design@knowledge-architect@doc-lints-table` states that ban. Share 4 renames that entry to `every-crate-takes-the-workspace-lints`. Apply this edit before that rename, or with the new name. The security entry then has no citation left, which its place in the design map allows.
5. crates/knowledge/query/docs/design/lookup.md says "the resolver of the checker". The resolver is in Model, and the query crate does not depend on the checker.

Nothing is in `keep`. I found no quotation, sample text or released changelog with one of these identifiers.

## Can the issue on repetitions close?

Not yet, as far as I can tell. I looked in the sources of the handbook for its four gaps.

- Retiring a component. "What if a passage goes away or moves?" in Record still names no command for the citations into a component. A search for such a command in the other pages found none.
- The form of a citation for an area of a register that the project declared. I found `design-area@` and `grounding-area@` in the delivered text, and no general form.
- The last responsibility of Design still names only choices settled with the owner.
- Design still asks for earlier answers only "before asking the owner".

The owner or the main session could repair all four in a few sentences and then close it in place of renaming it.

## Places that hold, where someone may wonder

- crates/knowledge/query/docs/open-issues/does-a-list-of-affected-places-help.md line 57 says that the issue on repetitions "still proposed what this change had settled". Beside the new name that is harder to follow. It tells what happened in December and stays true, so change only the citation.
- crates/gates/src/process.rs line 62 adds "which covers Git's variables below too". The new name says it already. It does no harm.
- planning-and-implementation.md line 572 says that a line count cannot tell which code belongs together, and cites the finding on thaum. The finding shows a limit without a recorded reason and an enum that no move brings below it. That supports the sentence only in part.

## Noticed outside this task

- rust-compatibility-policy.md says that the README of `find-msvc-tools` "grounds the clause of an internal crate's status line on its changes, in development guidance". I did not look for that clause.
- Several entries tell earlier states ("We once kept", "Now the rule returns"), such as `design@model@relies-on-list` and `design@model@cause-words-in-the-resolver`. `issue@knowledge@entries-that-tell-changes` is about that.

## Not read

- Whole files around the citing places. I read about 8 lines before and 6 after each, and more where that left a doubt.
- Generated files, docs/work/ apart from the README and the rows of names-*.md on these entries, and files that Git does not track.
- thaum's repository and the two RFCs. I did not check the findings against their sources.
