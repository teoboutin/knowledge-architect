# Share 3: 23 entries, read at ca6ecd21a

result.json has the verdict per entry. I read all 23 entries whole and the passage around each of the 91 citations (git grep, compared with `cargo klarch show --references-only`, which named the same places). Nothing was changed in the checkout.

21 proposed names are true of their entries and stand. Two are replaced, two titles change, six edits in five files, and two places keep the old words.

## Names I changed

- `grounding@methodology@record-search-coverage`: **what-record-searches-by-many-agents-missed-and-cost** instead of `record-searches-by-teams-of-agents`. The entry teaches what those searches missed and what they cost, and three of the four citers come for that ("the limits of the earlier searches", "what we learned about its coverage", what a title scan found). The proposal names the object only, and drops the one word, coverage, that told it. The fourth citer uses the report form incidents, which neither name mentions.
- `grounding@version-control@writing-refs`: **writing-a-symbolic-ref-writes-its-target** instead of `writing-a-symbolic-ref-changes-its-target`. "Changes its target" can be read as "makes the link point elsewhere", which is what `git symbolic-ref` does and the opposite of the finding. The entry's own heading is "The target is written unless `--no-deref` is given".

## Titles I changed

- `grounding@methodology@workflow-consistency`: "Misattributed words of the owner, and copied rules that disagreed". The old title mentions no owner, and all four citers come for that.
- `issue@testing@a-test-can-run-a-file-that-is-still-held-open`: "A test of `worktree-pool` failed once at random, and we do not know which or why". The old title states one of two suspected causes as the subject.

No link or phrase elsewhere uses either old title.

## Edits

1. and 2. methodology/src/handbook/bundle/design.md: the `%%` citation of `record-searched-before-the-work` stands above the paragraph on surveys, which the entry does not support. Commit f453cc545 wrote it above that paragraph and the next one, "When an alternative gains a new feature", which has since moved to line 453. The two edits move the comment there. Apply both or neither. The delivered text does not change.
3. docs/agents/README.md: "names others" becomes "names other habits". Only the old name said others of what.
4. investigation-and-review.md, line 385: the old name read as the advice to work directly, which the entry does not give. The passage now says what the entry offers there, the costs the owner suspected.
5. reference-lints.md, line 50: would say the same thing twice with the new name.
6. docs/design/build-and-tests.md, line 5: the same.

## Places that keep the old words

- Line 88 of the issue on the claim check: a path inside `git show a5c70ed24:...`. The file exists there under the old name. Move the issue file, and leave this line.
- crates/knowledge/check/docs/design/README.md, line 25: `design-area@check@commit-messages` is another entry. A replacement of the bare word `commit-messages` would break it.

## Judgement calls that could go the other way

- `investigate-again-when-the-work-changes` is true of the title and the first section. The entry also says to read an entry as if the change had shipped, and to have a selection challenged by a second reader. Three of ten citations come for those (shaping-the-methods.md:169, independent-scrutiny.md:332, investigate.md:389), and investigate.md:226 comes for the first of them too. The passages hold, and give their own reason. If the entry is ever split, those four go with the other parts.
- `a-working-document-owes-only-a-readme` is cited at model/src/tree.rs:175 for the refusal of stray files outside material/. The entry supports it, and the comment gives the reason itself. Someone who sees only the name may find it odd there.
- `no-cue-to-check-the-claims-of-a-commit-message`: I searched the sources of project, record, contribute, implement and review for such a cue and found none, so the name holds today. It sounds like a defect, while the issue is an open question and the owner declined one form of a cue.

## Seen outside the task, left alone

- kinds-of-account.md:234 says "callers still needed the whole definition". The cited entry tells of a sole caller, and says that its citation only "suggests" this.
- In `grounding@methodology@workflow-consistency` the section "Path classification" (bounded work classed on a false condition) fits neither the old title nor the new one.
- `design@model@planned-path-form` declares that it relies on `plan-register`. Its text needs that working documents are followed to their end, which that entry hardly argues. I did not look further.

## Not read

- The transcripts and rejected.md revisions that the grounding entries rest on. I took their figures as the entries give them.
- Generated files and docs/work/, as the brief says.
- I did not run the checker with the edits applied. Each `old_text` was tested to occur exactly once in its file, and each new name to be absent from the tree outside docs/work/.
