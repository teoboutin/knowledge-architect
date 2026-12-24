# Issues that are not defects, before 0.13.0 (tools side)

Assignment: read all open issues of kind observation, opportunity, question and task at every anchor except
methodology, knowledge, knowledge-architect and harnesses. Sort out (1) hidden defects better solved before the
release, (2) quick improvements, (3) issues that can close. A quick pass, nothing changed.

Read: 105 issues in full, on 2cd37811d (slot 3). Trials used the release build of that commit, on projects made with
`klarch init --docs-only`. (The debug binary already in the slot came from the branch `rm-one-session`. Nothing below
rests on it, except that it printed the issue texts, which are read from the tree.)

"Seen" below means I ran it. "Read" means I read the code only. Costs are estimates.

## 1. Hidden defects better solved before the release

### issue@cli@which-code-when-nothing-is-found (needs the owner, urgent because of the release)
0.13 already changes the exit codes for empty results and tells users to check their scripts (CHANGELOG.md:397).
The README promises the codes and lists three exceptions "do not follow the rule yet". Changing them in 0.14 makes users
check twice. Seen: `issues <anchor>` 1 for a component without issues, `issues --kind nope` 1 (a typing mistake looks
like an empty answer), `history move-commits --onto main` on a branch that is up to date 1 with "--apply would refuse".
Who meets it: anyone who scripts "bring the branch up to date".
Repair: `onto_rewrite` in crates/version-control/history/src/move_commits.rs:204 (and line 89 for `--after`), `issues` in
crates/knowledge/query/src/rows.rs, `partition`, then the table in crates/cli/README.md, the changelog, and the expectations at
crates/testing/tests/binary.rs:314-317. About half a day of a person's work for all of them, `move-commits` alone is small.
The issue says the cases were not put to the owner. Ask them as one question with the leads of the issue as the proposal.
Leave `transcript list` out, as the issue says.

### issue@check@handbook-edit-before-regeneration, only its second half
Seen: an untracked note put in .knowledge-architect/handbook/ is deleted by `generate` and by `check --fix`. The only sign is
one line, "retired", after the fact. Git cannot restore it. `check` warns beforehand, `generate` does not.
Who meets it: somebody who adds a page of their own to the handbook directory instead of handbook-src. The directory is new in
0.13, so this is the version in which people learn where to write. No case is known. It is a small loss (one file).
Repair: leave a retired file alone if Git does not track it, and say so. `retired` in
crates/knowledge/check/src/check/handbook.rs:96 feeds both routes (commands/mod.rs:615 and check/generated.rs:148).
`model.untracked()` has the facts. About 20 lines, one test, and the paragraph "A stray file in one of our directories is
removed" of design@check@index-takes-no-dry-run, which records today's behaviour as a known cost. So it changes a recorded
choice. Price: untracked pages left by an interrupted upgrade must then be deleted by hand.
The first half, a direct edit of AGENTS.md or a page overwritten (seen too), is not quick. Leave it.

## 2. Quick

### issue@query@the-issue-listing-exceeds-one-tool-result
Measured here: `cargo klarch issues` prints 69,085 bytes for 201 issues, 31,508 with two spaces between columns. Each row is
padded to the longest title. It also met me in this very task, where the harness showed the first 2 kB.
Repair: `print_rows` in crates/knowledge/query/src/rows.rs (its only caller is `issues`). Either drop the padding (31.5 kB) or
put the title last (about 42 kB, still aligned). Add a last line with the count, so that a reader knows the list is whole.
One function, the order of columns in crates/cli/README.md:228 if it changes, one assertion. Low risk.

### issue@history@gathering-commits-of-two-authors-keeps-one
Seen: gathering a commit of A and one of Bob prints a plan that does not mention Bob, and says "--apply would succeed".
Who meets it: a small team that tidies a shared branch. The backup ref keeps the old commits. `git rebase` is as silent.
Repair: in `fold_lines`, crates/version-control/history/src/squash_scattered.rs:371, add a line for each folded commit whose author
differs from the target's. `CommitObject::header("author")` exists. Compare name and email, not the date. About 15 lines and
one test. A `Co-authored-by` line would be a design choice, so leave it out.

### issue@model@parser-startup
Read: `parse` in crates/knowledge/model/src/source/rs.rs:45 returns `Parsed::default()` with no trouble if the grammar does not
load. The doc comment just above promises that "`Parsed::trouble` says so". Every citation in Rust would then vanish silently.
Nobody has met it and I know of no supported combination that does it. The repair is one expression,
`Parsed { trouble: Some(Trouble::RustSyntax), ..Parsed::default() }`. A test cannot provoke it. Take it only because it costs
nothing and makes the comment true. It fails the condition that somebody would notice.

## 3. Can close

- issue@transcript@search-cannot-be-limited-to-one-session and issue@transcript@reading-one-session-reads-the-whole-project.
  Commit 59e17b842 on the branch `rm-one-session` (also on origin) builds both and deletes both files. It is not in the
  revision I examined. Nothing to do except merge that branch.
- issue@check@texts-citing-the-relocation-goal-state-its-old-measure. The texts it wants reread no longer state the measure.
  A search for "relocat" in the design of crates/knowledge finds one passage, about something else.
  design@check@deepest-anchor-wins was rewritten and only says that a citation of a component's own directory breaks on a move.
- issue@check@the-cost-of-a-relocation-is-bounded-by-no-argued-head. Its premise is gone for the same reason. It says that
  deepest-anchor-wins and design@model@register-home-reference serve an unargued bound. Both now argue from the reader and
  the single spelling, and neither claims a bound. Closing it means editing
  issue@model@a-reference-to-an-anchor-s-own-directory-breaks-when-the-anchor-moves, which cites it twice. That one can stay
  as a plain question (design@check@deepest-anchor-wins points to it) or close too, as nobody has met it.
- issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook. design@check@staged-tree-source now opens with the
  need and says that the owner asked for the hook, "which runs at exactly this moment".
  design@git@index-file-variable-kept has the owner's later limit. Remove docs/roadmap.md:48, and reword
  docs/work/engineering-knowledge/recording-examples.md:144 and the citation in
  crates/knowledge/methodology/docs/design/project-knowledge/organizing-explanations-for-readers.md:67.
- issue@check@no-mechanical-check-reads-a-declared-path-s-figures. The rule it would check, `performance-opt-in`, belonged to the
  retired skills. A search of the handbook and its sources finds no instruction to declare such a path or record figures.
  issue@methodology@improving-performance-has-no-activity keeps the need. It mentions the old rule too.

## Read and left for later

Looked at more closely:
- check@an-agent-can-share-a-name-with-ours. Seen: `check` passes. It concerns an upgrade from 0.12, and the changelog's step 4
  names the two old agents and the consequence. A check would have to read YAML and TOML of the project.
- model@a-span-with-an-empty-head-is-malformed-against-its-head. Seen: `@types/node` in backticks fails the check, with advice
  that does not fit. A Rust project with a web front end can meet it. The condition is one line (entity.rs:928), but dropping it
  silences the retired `@` escape and a forgotten kind. That is the open question of the issue.
- check@manifest-table-exposes-the-toml-crate. The coupling is now stated in the library's documentation (crates/cli/src/lib.rs:160)
  and the design. It was published before 0.13. A change breaks thaum's extension. No reason to hurry.
- check@ignored-subject-settings. Seen: a register.toml with nonsense beside the design map passes. No one is known to have met it.
- check@nothing-warns-when-agents-md-nears-the-limit-of-codex. Ours has 29,285 bytes now, the limit is 32,768. A new project
  starts at 23,155. Room remains, but watch it for ours when adding a goal or a component.
- history@a-rewrite-killed-before-its-files-are-updated-says-nothing. Short window, nobody met it.
- model@an-empty-category-components-row-is-accepted. The user gets a finding with a fitting repair, only later than ideal.
- check@the-self-pin-is-accepted-over-a-tracked-copy-of-the-checker, git@a-commit-s-tree-and-a-range-are-read-through-replace-refs.
  Nobody meets them in ordinary use.
- history@the-plan-of-a-reword-shows-subjects-alone. Real, but what to print needs a choice.

The others:
- check: a-message-with-no-blank-line-after-its-subject-passes, the-lints-on-ids-may-cost-as-much-as-their-bound, a-manifest-key-could-declare-a-component-internal-and-refuse-its-changelog-entries, a-quotation-beside-a-reference-is-not-checked-against-its-entry, a-refusal-of-check-fix-is-text, a-submodule-is-a-project-of-its-own, an-extension-cannot-see-which-register-a-document-belongs-to, citation-regime-over-any-pinned-text, cross-project-references, no-check-holds-that-the-changelog-crates-share-one-repository, no-checked-form-cites-a-point-inside-a-section, no-suggestion-is-carried-beside-a-fix, tooling-for-project-skills, a-bare-id-repair-retargets-a-span-that-names-a-removed-entry, a-changelog-crate-outside-the-citation-free-glob-may-cite, a-generated-index-at-a-rebase-stop-cannot-always-be-regenerated, a-plain-hash-item-name-is-read-by-nothing, a-record-of-a-deliberation-has-no-form-for-an-entry-another-branch-removed, checker-source-citations, commits-stops-at-the-first-failing-commit, index-staged-leaves-the-working-tree-s-generated-file-stale, no-command-applies-the-repair-a-message-finding-names, pointers-written-bare-to-clear-a-finding-reach-no-check, which-historical-checks-justify-their-cost
- cli: init-rust-into-an-existing-cargo-workspace, discover-and-read-project-knowledge
- gates: a-run-that-fills-a-build-cache-runs-every-test, run-the-gates-on-each-commit-of-a-branch, rework-how-the-gates-are-started
- git: a-commit-is-a-string-in-some-functions, tools-run-git-past-the-wrapper
- history: list-large-paths-lacks-lfs-pointers-and-a-manifest-default, reword-names-no-citation-of-a-subject-it-rewrites, the-dropped-options-of-reword-wait-for-triage
- model: check-under-a-sparse-checkout-reports-every-file-outside-the-cone, the-walk-may-exclude-a-file-the-model-requires, a-rust-item-named-in-prose-has-no-checked-form, references-are-read-in-markdown-and-rust-only, the-ignore-questions-of-the-walk-on-one-branch, the-refusal-of-a-plan-file-by-its-path-names-no-relative-link, the-scanner-s-reading-of-spans-and-headings-on-one-branch, the-walk-does-not-report-what-the-per-clone-exclude-file-removes, a-reference-to-an-anchor-s-own-directory-breaks-when-the-anchor-moves, a-slug-in-a-quotation-is-reported-as-a-misplaced-definition, declarations-can-lose-shared-qualifications, markdown-structure-in-the-model, resolver-rs-is-past-one-read, string-literals-in-code-may-not-need-reading-at-all, the-structural-findings-might-be-checked-at-scan-time, tree-rs-holds-the-plans-layout-beside-the-declared-paths, what-still-reads-the-layout-of-0-12
- mutate: two-limits-found-while-reading-the-last-repairs, a-list-of-mutations-runs-as-a-loop-of-the-session, a-mutation-of-several-files, a-repeated-text-cannot-be-replaced-at-one-of-its-occurrences
- query: no-command-lists-the-entries-two-commits-differ-by, no-command-lists-the-numbers-in-use-in-a-plan-across-its-history, no-command-lists-the-standing-entries-citing-a-set-of-entries, no-command-searches-a-phrase-across-line-breaks, no-command-searches-the-entries-or-lists-an-audit-s-work, premise-limit-summary, the-selection-could-follow-the-relies-on-lists-alone, warning-outline-for-review, record-queries-through-mcp
- testing: a-directory-a-test-holds-may-stay-on-windows, the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes, nothing-lists-the-tests-left-out-on-a-system, a-test-of-what-klarch-does-runs-the-built-binary, binary-rs-is-past-one-read
- transcript: a-message-can-imitate-the-heading-of-an-entry, an-owner-line-may-not-be-the-owner-s-final-words, cuts-by-codex-are-not-counted, owner-words-in-a-refused-tool-call, a-project-level-redaction-file-beside-the-user-level-one, transcript-outside-a-project-of-ours, worker-activity-beside-reports, an-unreadable-store-leaves-a-success-exit
- worktree-pool: a-session-whose-agents-work-in-slots-lists-every-skill-again, the-guard-on-redirected-directories-was-never-run-on-windows, a-full-build-may-get-a-slot-with-a-small-one, agents-that-must-commit-have-no-place-in-the-pool
- xtask: a-release-s-checks-of-the-tree-are-run-by-hand, a-string-literal-that-lost-its-line-continuation-passes-every-gate, the-merge-predicate-has-no-command

That is 84 issues here, 21 above, 105 in all.
