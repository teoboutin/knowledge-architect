# 2026-11-27-knowledge-architect-cargo-reader-slice

- **Received file**: 2026-11-27-knowledge-architect-cargo-reader-slice.md, the project file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from this repository's own source: main at `15d9ab75` (`v0.10.0-384-g15d9ab75`), branch `cargo-library`, the tree clean at the start.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `issue@cli@the-linked-libraries-are-listed-by-hand` (seed): touches, respect.
  - `design@xtask@a-local-task-is-the-maintenance-tool-s` (seed): constrains, respect.
  - `design@knowledge-architect@new-crate-placeholder` (seed): constrains, respect.
  - `design@knowledge-architect@partial-publish-rerun`: constrains, respect.
  - `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` (seed): touches, respect.
  - `design@knowledge-architect@xtask-crate`: constrains, respect.
  - `design@agent-skills@local-file-machine-facts` (seed): constrains, respect.
  - `design@agent-skills@committed-text-names-the-local-file`: constrains, respect.
  - `design@knowledge-architect@placeholder-at-the-merge-of-its-crate`: constrains, respect.
  - `goal@agents-get-a-complete-workflow`: constrains, respect.
  - `design@knowledge-architect@no-operation-loses-content` (seed): conflicts, check-reversal.
  - `design@knowledge-architect@history-edited-only-with-a-clean-tree` (seed): conflicts, check-reversal.
  - `design@agent-skills@a-message-repaired-by-amend-only-on-the-newest-commit-with-a-clean-tree` (seed): constrains, respect.
  - `design@knowledge-architect@scratch-worktree-outside-git-rules`: constrains, respect.
  - `issue@knowledge-architect@a-session-cannot-discard-its-own-draft-by-a-restore` (seed): touches, respect.

## new-crate-sites-listed-by-hand: no text lists the hand-written lists a new published crate joins

Members: 2026-11-27-knowledge-architect-cargo-reader-slice P1.

- **a. What it says.** The slice that added `cargo-reader` listed seven sites its crate joins by
  hand; its design audit found four more: the three lists of the linked libraries in
  `path@cli@src/main.rs`, the `cargo clean` line `path@testing@tests/binary.rs` asserts, the root
  README's layout table, and the verify loop and the order comment of the release workflow. No
  project skill or scoped `CLAUDE.md` lists those sites. The file proposes one list, each site with
  the command that finds it, in the text loaded when a crate is added, as a stopgap until the lists
  are derived from one source.
- **b. Whether it still applies.** At `15d9ab75`, the file's version, and on main,
  `skill@klarch-release` names a new crate only in its placeholder section and its tag step, and
  `skill@klarch-development` names none: a search of the three skills of the `klarch-` prefix, the
  root `CLAUDE.md` and every scoped `CLAUDE.md` for "new crate", "new published crate" and "crate is
  added" returns the release skill's lines alone, on the placeholder and on its tag step; the root's
  sentence on the placeholder, "A merge that adds a published crate", names no site either. It
  still applies, and it recurred after the file: the design audit of slice 1 of the
  history milestone, `7c1002ab`, item 14 of its message, "The lists a new crate joins, completed",
  found the header comment of the workspace's `Cargo.toml`, the `include` key that
  `path@testing@tests/package_include.rs` requires and `repository.workspace` missing from its spec.
- **c. Whether it is already recorded.** In part.
  `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` (light, `respect`) holds the
  release workflow's loops and comment and records four earlier sessions whose crate lists drifted;
  its closure, one source of the publish order, removes those sites only, and it rules out "a test
  comparing the lists of the four sites". `issue@cli@the-linked-libraries-are-listed-by-hand`
  (light, `respect`), opened by this slice's own review, holds the three lists of `main` and the two
  lines of `path@testing@tests/binary.rs`.
  `issue@check@no-check-holds-that-the-changelog-crates-share-one-repository`, which item 14 of
  `7c1002ab` cites, holds `repository.workspace = true` as a check no tool runs. No entry holds the
  other sites, nor the absence of one list of them.
- **d. Its kind.** A defect of the text, missing: the sites are a fact of the tree no text supplies,
  and in six pieces of work a hand-written list of the crates, or a plan's list of what a new crate
  owes, missed a site.
- **e. Its scope.** `goal@agents-work-without-drift`, which a release stopped part-way by a stale
  list strains. The owner of the fix: the root, `knowledge-architect`, whose release skill and
  maintenance tool would carry a list or its source. It reverses no head.
- **f. A better fix.** Nearest rival: the file's list in a skill. Against it: a hand-written list of
  hand-written lists is the kind of text whose drift the six instances record, and the history
  slice's audit found three sites the file's own list does not name; the fact that decides is that
  each audit found the missing sites from the tree, by the scout and the searchers, before any work
  was built, so no omission reached main. Second rival: derive each list, the two issues' closures,
  which leave the README table, the workspace's header comment and the `include` key. Third: a test
  that every workspace crate under crates/ appears in each list, which the publish-order issue
  rules out for its four sites only. No shape is settled, so the work needs a design discussion.
- **g. Its route.** An issue only: a new entry in `register@knowledge-architect@issue`, kind
  `design`, on the sites a new published crate joins, beside the three entries above.
- **h. The proposal.** Open an issue: the entry in this subject's edits file, which names every site
  the two audits found, the six instances, and the shapes.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: in six pieces of work a hand-written crate list or a plan's list of what a new crate owes missed a site; three recorded entries cover part of the sites, and choosing between a list, derivation and a test is a design question no record settles, which needs a branch of its own.

## placeholder-directory-unnamed: the owner's standing directory for new crates' placeholders is named in no text

Members: 2026-11-27-knowledge-architect-cargo-reader-slice P2,
2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow S-tool-set-up.

- **a. What it says.** The owner keeps a standing directory outside every repository for the
  placeholders of new crates, with a script that publishes each placeholder crates.io lacks and a
  README of the remaining steps. The session learnt of it only when the owner named it mid-branch,
  prepared the new crate's placeholder there with the skill's commands, and extended the script and
  the README. The project file proposes naming the directory where
  `skill@klarch-release@new-crate-placeholder` says where the owner publishes from, or in the
  machine-local instruction file if it is machine-local. The workflow file's answer on tools set up
  names the same directory and script as generic in part, and shipped by none of the installed text.
- **b. Whether it still applies.** At `15d9ab75` and on main, the section says, line 186 of the
  installed copy on main: "the owner, never the agent, publishes its placeholder with an API token,
  from a scratch directory outside every repository", and names no directory. No text names it.
- **c. Whether it is already recorded.** No entry. `design@agent-skills@local-file-machine-facts`
  (light, `respect`) admits into the machine-local file "a fact of that machine that the project's
  sessions there need and that no commit of the project can make false", and
  `design@agent-skills@committed-text-names-the-local-file` keeps its content out of committed text,
  so this section does not name the directory. `design@knowledge-architect@new-crate-placeholder`
  has the owner publish "in a directory outside every repository", and
  `design@knowledge-architect@placeholder-at-the-merge-of-its-crate` fixes the moment, after the
  merge, which naming a directory does not move.
- **d. Its kind.** Not established as a defect: the act the project's text gives a session at that
  moment is to tell the owner once the merge has landed (`instructions@git-workflow`, point 5, last
  bullet); the publish is the owner's, per the head above, and no text asks a session to prepare the
  placeholder. A directory is needed by a session only if the owner wants sessions to prepare it
  there, which is a fact only the owner holds.
- **e. Its scope.** A fact of the owner's machine, so its home, if a session needs it, is the
  machine-local instruction file, never a committed text: the owner's directory is outside every
  repository, and a commit of this project cannot make it false. No goal is strained.
- **f. A better fix.** Nearest rival: the file's first site, the release skill. It loses to
  `design@agent-skills@local-file-machine-facts`: the directory is one machine's, and a committed
  skill would deliver it to every clone. Second rival: no change. It wins unless the owner wants
  sessions to prepare placeholders, since no act of a session needs the directory today.
- **g. Its route.** Nothing in the project's committed text. If the owner wants sessions to prepare
  the placeholder in that directory, one line in the machine-local instruction file, fixed there in
  place, which no commit records.
- **h. The proposal.** For the owner, a fact only the owner holds: whether sessions on this machine
  prepare a new crate's placeholder in the owner's directory. Default: no change; on the owner's
  word that they do, the line goes to the machine-local instruction file.

Default: no change; a line in the machine-local instruction file only if the owner wants sessions to prepare placeholders there.
Outcome: for the owner (a fact only the owner holds): no change; a line in the machine-local instruction file only if the owner wants sessions to prepare placeholders there. The owner: "Agreed on the others."

## git-point-2-bars-own-content: the rule on uncommitted work bars operations on the session's own content alone

Members: 2026-11-27-knowledge-architect-cargo-reader-slice P3,
2026-11-30-knowledge-architect-transcript-redact P1.

- **a. What it says.** Two operations on content the session wrote and meant to commit or drop are
  barred by `instructions@git-workflow` point 2, "While uncommitted changes exist in the tree, run
  no operation that touches history, restores files, or removes a file that holds uncommitted
  content", which lists `commit --amend` and `restore`. In the slice that added `cargo-reader`, a
  one-line repair of the newest commit was staged and nothing else was uncommitted, so an amend
  would have lost nothing; the session committed it with `--fixup` and folded it by an autosquash
  rebase on a clean tree. In the branch that built `transcript show --redact`, a repair agent
  restored a file to discard its own draft, the only content the file held beyond its last commit,
  and reported the breach. The proposals narrow the amend bullet to a tree holding uncommitted
  content other than the amend's own staged change, and admit the restore under a check.
- **b. Whether it still applies.** At `15d9ab75`, the root `CLAUDE.md` held the bullet at its lines
  230 to 233, its one exception "the finish of a stopped rebase"; on main it stands at line 261,
  with a second exception, `cargo klarch history reword`, which changes no tree and so repairs a
  message, never a staged content repair, and restores nothing. Both cases still apply.
- **c. Whether it is already recorded.** The restore case is
  `issue@knowledge-architect@a-session-cannot-discard-its-own-draft-by-a-restore` (light, `touches`,
  `respect`), opened on the transcript-redact branch with its proposed precondition. The amend case
  has no entry. Both proposals would change heads (`check-reversal`): the restore case
  `design@knowledge-architect@no-operation-loses-content`, and the amend case
  `design@knowledge-architect@history-edited-only-with-a-clean-tree`, whose two reasons are that a
  history edit that checks out trees writes over working-tree content, and that with a clean tree
  `git diff <old-head> HEAD` verifies that a rewrite lost nothing. The transcript-redact file's own
  outcome was already the issue: "carried by its issue's design pass; no change here".
- **d. Its kind.** A defect of the text, needless for these two cases: in each, the content the rule
  exists to keep was not at stake, and the rule cost a reverse edit, or a fixup and a rebase, per
  case.
- **e. Its scope.** The root, `knowledge-architect`: the root `CLAUDE.md`, point 2, and the two
  heads above, which a narrowing would rewrite, so the fix is a reversal in part and goes through
  `skill@knowledge-architect-design`.
- **f. A better fix.** Nearest rival: one narrowing per case, each in its own change. Against it,
  one fix for the cluster: both cases are an operation whose whole effect on uncommitted content is
  on content the session itself wrote, and one design discussion can state that condition and its
  check once, for the restore and for the amend, in the two heads together. A second rival, keeping
  the rule with its cost stated, is a closing shape the issue already names. No shape is settled,
  and the amend's exception must answer the second reason of
  `design@knowledge-architect@history-edited-only-with-a-clean-tree`, an assumption the discussion
  checks: that `git diff HEAD@{1} HEAD` equal to the staged diff verifies the amend as an empty diff
  verifies a rewrite.
- **g. Its route.** An issue only: the existing entry widened to the amend case, so one discussion
  takes both.
- **h. The proposal.** Open an issue: the amend case added to
  `issue@knowledge-architect@a-session-cannot-discard-its-own-draft-by-a-restore`, by the text in
  this subject's edits file.

Default: open an issue: the amend case added to the existing entry.
Outcome: decided by the session: open an issue: the amend case added to the existing entry. Ground: both cases narrow recorded heads, `design@knowledge-architect@no-operation-loses-content` and `design@knowledge-architect@history-edited-only-with-a-clean-tree`, which needs a design discussion on a branch of its own; one entry carries both so that one discussion states the condition once.

## no-interaction-found: interaction sections that report none

Members in this file: I-interaction. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.
