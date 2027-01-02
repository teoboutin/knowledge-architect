# Share 1: 22 entries, read at ca6ecd21af6a

`result.json` has one object for each entry. I read 92 citing places with about 15 lines around each, and propose 7 edits, 1 new title and 5 identifiers that differ from the list.
Searches with `git grep -F` found none of the 22 identifiers in use outside docs/work. I found no old identifier in a quotation or a released changelog section, so every `keep` is empty.

## Identifiers I changed

| Entry | Listed | Mine | Why |
| --- | --- | --- | --- |
| `design@check@shared-entry` | handbook-pages-match-the-running-edition | handbook-must-match-its-sources-and-the-running-tool | The record never says "running edition". The entry compares with the project's sources and the methods bundled in the binary, and this says so. |
| `design@check@message-references-resolve-in-either-tree` | messages-resolve-in-own-parent-or-newest-tree | a-message-may-cite-what-its-commit-removes-or-a-later-one-adds | Without commas, "own-parent-or-newest" reads as two trees, which is the error of the present name. Mine gives the consequence for an author. It leaves out that only the newest commit judged counts. |
| `design@check@local-file-ignored` | machine-files-must-be-git-ignored | files-of-one-machine-stay-out-of-commits | "Machine files" can be read as files a machine wrote, and the checker has many of those. Three of the six citing places (commit-messages.md:192, history.rs:471, commits_trees.rs:726) are about a file that was committed and removed again, which ignoring does not cover. |
| `principle@migration-by-hand` | compatibility-support-needs-a-reason | compatibility-and-converters-need-a-reason | One of its three parts is about converters, and conversion.md:14, foundations.md:56 and design-discussion-with-the-owner.md:487 cite it for that. |
| `design@model@foundations-read-typed` | declarations-read-once-for-every-reader | principles-and-assumptions-read-once-for-every-reader | In the same component "declaration" also means one in the manifest, as in `design@model@a-wrong-declaration-is-a-finding`. `DeclarationKind` in foundations.rs has exactly these two kinds. |

The other 17 proposals are true of their entries today. Limits that I left to the text

- `relative-links-only-in-readmes-and-working-documents` leaves out index.md.
- `retired-and-malformed-reliances-are-reported` has the exception of `issue@check@a-near-miss-of-a-reliance-passes`, which the entry names.
- `regeneration-discards-hand-edits` leaves out stray files.

## Title

`design@model@foundations-read-typed`, "How can readers agree on the scope of a declaration?". The scope list is retired, and the entry treats identity, source, extent and uses. Proposed: "How do all readers get the same principles, assumptions and uses of them?" This is the least certain proposal, since the list of names called the title only weak.

## Edits

The reasons are in result.json. Four correct a passage that is wrong today, whatever the name

- references.rs:134 and the header of commits_messages.rs count two trees where the code judges references against three.
- entities.rs:202 says that only a README is offered the relative link. `DocumentLink::from` offers it to every authored file of the working document.
- testing general.md:81 says that the principle "tells what followed". It holds only the lesson.

Three would mislead beside the new name, or repeat the old one: reference-lints.md:112, cli README.md:409 and shaping-the-methods.md:179.

## Outside the task, not in result.json

- **A message of the checker is outdated.** finding.rs:379 in crates/knowledge/check/src/check/references/ prints "a relative link is an index row and lives in a README.md or an index.md". Links in running text are allowed, and so are links in working documents (`is_navigation` in resolver.rs). The old identifier probably comes from the same idea. Users see this text, and I did not look for tests that compare it.
- git-and-the-walk.md:72 declares its reliance on `design@check@shared-entry` under "Say which tree was judged". The argument that uses it is under "The same rules as on a fresh checkout". The claim is right and only its place is odd.
- generated-files-and-fixes.md:123 cites `design@check@index-staged-write` beside the statement that staged entries have exact bytes. That entry does not say so. The pointer still explains the command, so I left it.

## What I did not do

- I did not run the tests or `check`, and did not apply the edits. I checked by script that each `old_text` occurs once in its file.
- I read code only where a citing passage made a claim that I doubted: history.rs, references.rs, cause.rs, resolver.rs and foundations.rs. Other statements of passages about code are compared with the entry alone.
- I did not read generated files, docs/work apart from the plan and rows of the list, or old commit messages.
- Places that describe an entry without citing it are not covered. One example is the message in finding.rs, which I met by chance.
- `issue@model@declarations-can-lose-shared-qualifications` has no citations. Its file is named after the identifier, so it moves with the rename.
