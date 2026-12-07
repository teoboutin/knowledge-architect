# 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow

- **Received file**: 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow.md, the workflow file of a retrospective of a project that installs the workflow.
- **Version used**: "knowledge-architect: the session began at the pin 0.10.0 and moved it to 0.11.0; every step after the install ran under 0.11.0.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`: touches, none.
  - `design@agent-skills@installed-text-is-the-crate-s-consumer-interface`: constrains, respect.
  - `design@knowledge-architect@changelog-section-fixed-at-release`: constrains, respect.
  - `goal@serves-one-kind-of-project`: constrains, respect.
  - `goal@every-target-project-can-adopt-it`: constrains, respect.
  - `goal@adoption-is-easy`: constrains, respect.
  - `principle@installed-text-works-with-what-an-installing-project-holds`: constrains, respect.
  - `principle@no-system-a-target-project-uses-is-excluded`: constrains, respect.
  - `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule`: brings-back, new-argument-needed.
  - `design@agent-skills@target-dir-sentence` (seed): conflicts, check-reversal.
  - `goal@generic-tools-and-procedures-are-shipped`: constrains, respect.
  - `design@worktree-pool@slot-persistence` (seed): constrains, respect.
  - `design@worktree-pool@pool-location`: constrains, respect.
  - `rejected@worktree-pool@worktree-made-and-removed-per-review`: constrains, respect.
  - `design@agent-skills@slot-users`: constrains, respect.
  - `design@agent-skills@tool-report-moment` (seed): constrains, respect.
  - `design@check@a-foreign-build-is-refused`: constrains, respect.
  - `design@knowledge-architect@a-build-is-tied-to-its-checkout`: constrains, respect.
  - `design@check@tripwire-horizon-unchecked` (seed): conflicts, check-reversal.
  - `design@check@unanchored-path-first-segment-here`: conflicts, check-reversal.
  - `rejected@check@every-path-shaped-span-reported`: brings-back, new-argument-needed.
  - `principle@plain-text-is-no-repair`: conflicts, check-reversal.
  - `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`: touches, respect.
  - `design@agent-skills@tripwire-horizon` (seed): constrains, respect.
  - `design@agent-skills@retrospective-asks-about-pointers-without-backticks`: constrains, respect.
  - `design@model@escape-anchor-elsewhere`: constrains, respect.
  - `design@model@every-path-names-its-anchor`: constrains, respect.
  - `goal@documentation-stays-consistent`: constrains, respect.
  - `design@knowledge-architect@changelog-per-published-crate`: constrains, respect.
  - `rejected@knowledge-architect@shared-changelog-in-every-crate`: constrains, respect.
  - `design@model@changelog-entry-categories`: constrains, respect.
  - `design@agent-skills@term-defined-at-first-load`: constrains, respect.

## migration-alias-windows-reason: the Migration entry on the alias `x` states a one-system reason

Members: 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow W2.

- **a. What it says.** The Migration entry of 0.11.0 on the alias `x` says the alias runs the
  maintenance crate in the release profile "since a gate that builds in the dev profile can replace
  the binary that runs the gates, which Windows refuses", and "A project changes that line of the
  cargo configuration file it keeps under .cargo". The adopting project builds and runs its gates on
  Linux alone, and its design home names that alias among those that keep debug assertions in the
  dev profile. The file reads the entry two ways, "every project changes the line" and "a project
  the reason applies to changes it"; the session kept the dev profile and argued it in a comment. It
  proposes that a Migration entry whose reason applies to some projects says which, with an erratum
  of this one in the next changelog; +0 instructions in the installed text.
- **b. Whether it still applies.** The entry stands in the released section 0.11.0 of
  `path@agent-skills@CHANGELOG.md`, lines 360 to 366: "A project changes that line of the cargo
  configuration file it keeps under .cargo; its own commands under the alias then run with no debug
  assertions." The decision is `design@agent-skills@release-maintenance-build`, which ships
  `x = "run -q --release -p xtask --"` to every project and accepts as a cost "no debug assertions
  in the project's own maintenance commands".
- **c. Whether it is already recorded.** No issue records it.
  `design@knowledge-architect@changelog-section-fixed-at-release` holds: "A released section's
  content never changes; its structure may."
- **d. Its kind.** Not a defect of the text. The instruction has one reading: it is unconditional,
  and it states its cost. The failure its reason names occurs on Windows, and the shipped shape
  serves every project whatever system it builds on:
  `principle@no-system-a-target-project-uses-is-excluded` reads `goal@serves-one-kind-of-project`
  and `goal@every-target-project-can-adopt-it` so that "neither excludes a platform", and the second
  goal asks that what ships hold "nothing particular to one target project". A project that keeps
  its own dev-profile alias departs from the shipped shape on its own argument, as this one did in a
  comment at the alias.
- **f. A better fix.** The file's rival, every project follows the setup skill's release profile, is
  the decided shape. The proposal, an entry scoped to Windows projects, would ship a shape that
  depends on which systems a project uses today, which `goal@serves-one-kind-of-project` rules out
  ("that a current target project does not need a thing, or does otherwise, is no reason to narrow
  the conditions"). An erratum would correct a released section's content, which
  `design@knowledge-architect@changelog-section-fixed-at-release` refuses on the ground that a
  consumer then reads two statements of one version.
- **h. The proposal.** No change.

Default: no change, the entry reads one way under the goals and its section is released.
Outcome: decided by the session: no change, not a defect. Ground: the instruction is unconditional and states its cost, per `design@agent-skills@release-maintenance-build`; a shape scoped by system loses to `principle@no-system-a-target-project-uses-is-excluded`; a released section is never corrected, per `design@knowledge-architect@changelog-section-fixed-at-release`.

## reviewer-worktree-build-cache: every reviewer build cold in a worktree made per dispatch

Members: 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow W4,
2026-12-02-thaum-pin-move-0-11-0-klarch-workflow S-tools-set-up,
2026-12-02-thaum-split-shape-klarch-workflow W3.

- **a. What it says.** Under 0.11.0, seven of nine reviewers built the checker from nothing, each in
  a worktree made for the dispatch and removed after it. The files give two causes, measured on one
  Linux machine with sccache 0.18.0 and cargo 1.98.0: a worktree made per dispatch has a new
  absolute path each time, so the project's own crates miss a compiler cache and no build is
  incremental from one review to the next; and the review invariant's `CARGO_TARGET_DIR`, set per
  worktree, enters sccache's key, so even the registry's crates miss (0 hits of 82 with it set, 62
  of 82 with it unset). Proposals: a pool of permanent reviewer worktrees managed by the checker, at
  the owner's request (W4, and the tool reported under S-tools-set-up); and leaving
  `CARGO_TARGET_DIR` unset where no user-level `build.target-dir` sends builds elsewhere (W3).
- **b. Whether it still applies.** At v0.11.0, `skill@knowledge-architect-review@review-invariants`
  gave "`git worktree add --detach <path> <commit>`" (line 128 of the review skill's source) and "In
  a Rust project, the subagent sets `CARGO_TARGET_DIR` to a directory inside its worktree" (line
  139). On main the worktree made per dispatch is gone: 64bfa00b built the Component
  `worktree-pool`, a pool of permanent detached slots behind `take`, `release`, `list` and `prune`,
  and cd84aa2b made every installed text that gives an agent a worktree name `klarch worktree take`,
  per `design@agent-skills@slot-users`. A slot keeps its path and its target directory between
  leases, per `design@worktree-pool@slot-persistence`: "The next take of the slot, at another
  commit, detaches it there and builds over the target directory the earlier lease left". The
  `CARGO_TARGET_DIR` sentence stays, in `path@agent-skills@content/skills/review/SKILL.md`, lines
  173 to 176, now set to "the target directory `take` printed", which is the same path at every
  lease of a slot, so the value no longer differs from one review to the next of that slot.
- **c. Whether it is already recorded.** The pool's location under the project's tree, which W4
  proposes, is `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule` (verdict
  `brings-back`, no new argument in the file), and the worktree per review is
  `rejected@worktree-pool@worktree-made-and-removed-per-review`. Dropping the sentence is the rival
  `design@agent-skills@target-dir-sentence` defeats (verdict `check-reversal`): a user-level
  `CARGO_TARGET_DIR` or `build.target-dir` would then send every slot's build to one directory. W3's
  narrower form, unset unless a user-level setting exists, asks each agent to read the user's
  configuration first, where the head keeps "one `export` with nothing to decide". The fact W3 adds,
  sccache keying on the variable, now costs a cold build only at a slot's first lease and after a
  `prune`, since the slot's own target directory then makes later builds incremental: it ranks no
  shape the head weighed for the case the files measured.
- **h. The proposal.** No change. The cause of the cold builds, a new path and a new target
  directory per dispatch, is removed by the pool. The tools of S-tools-set-up: the pool was taken in
  and is on main, for the release after 0.11.0, since `git tag --contains 64bfa00b` lists no tag;
  the owner's user-level cache size is the owner's machine, which nothing of the workflow ships,
  per `goal@generic-tools-and-procedures-are-shipped`.

Default: no change, already repaired (64bfa00b, cd84aa2b).
Outcome: decided by the session: no change, already repaired. Ground: 64bfa00b and cd84aa2b replace the worktree made per dispatch by a permanent slot, whose path and target persist per `design@worktree-pool@slot-persistence`; the `CARGO_TARGET_DIR` sentence stands on `design@agent-skills@target-dir-sentence`, which the sccache fact does not defeat once the value is fixed per slot.

## horizon-plain-path-stale: plain paths in tripwire horizons made stale by a migration

Members: 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow C1,
2026-12-02-thaum-pin-move-0-11-0-klarch-workflow S-references-without-backticks,
2026-12-02-thaum-pin-move-0-11-0-klarch-workflow S-scripts.

- **a. What it says.** Twelve tripwire horizons of an adopting project counted occasions from the
  commit that deletes a plan document's file, written as a plain path beside a reference to the
  project's own issue that records the missing checked form for a file named across its deletion.
  The 0.11.0 migration of plan documents into directories moved each such file, so the deletion each
  horizon waited for had already happened in the migration commit. `check` passed; the
  standing-state reviewer found it. The session rewrote the twelve paths by a text substitution
  (S-scripts) to the plain path of each plan's directory, again beside the project's issue
  (S-references-without-backticks). The file proposes a check over every `**Watches until:**` line:
  a path-shaped span there that the tree does not hold is a finding.
- **b. Whether it still applies.** Yes. `design@check@tripwire-horizon-unchecked` stands on main:
  "no check of `check` reads it". A plain path anywhere is read by no check: the first exception of
  `design@agent-skills@plain-text-exceptions` admits it beside the issue that records the missing
  form, and "a reference-shaped token outside backticks is reported", which a plain path is not.
- **c. Whether it is already recorded.** Yes, as the class.
  `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check` already lists, among
  its instances, this project's tripwire audit of 2026-11-01, after which "17 plain paths stand
  beside an issue entry that project opened ... A bare path is read by no check", and its closing
  condition is a discussion of "whether a check reports a path-shaped or a skill-name-shaped token
  outside backticks"; the proposed check is that question scoped to one kind of line. The search's
  verdicts: `design@check@tripwire-horizon-unchecked`, `check-reversal`, whose choice is a fork's in
  the weak form, the owner's; `rejected@check@every-path-shaped-span-reported`, `brings-back`,
  needing a new argument against its census of other tools' notation;
  `principle@plain-text-is-no-repair`, `check-reversal`;
  `design@check@unanchored-path-first-segment-here`, `check-reversal`, whose accepted cost is that
  "a pointer written after its first segment left the tree is silent". The new fact the file
  brings, a migration of the workflow's own layout that made such paths stale in one commit with no
  finding, is evidence for that discussion, which the issue's "Why it matters" already names: "it
  dangles unseen when its target moves". `issue@query@no-command-counts-a-tripwire-s-horizon` is
  near: a counting command would meet a horizon whose path names no file, but the entry does not
  record that case.
- **h. The proposal.** Add the instance to
  `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`, with the migration
  as its cause, so the discussion weighs it. The released 0.11.0 Migration entry cannot gain a
  sentence, per `design@knowledge-architect@changelog-section-fixed-at-release`.

Default: open an issue: add the instance to `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`.
Outcome: decided by the session: open an issue (a new instance of `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`). Ground: the class and the proposed check's question are recorded there; the check reverses `design@check@tripwire-horizon-unchecked` and brings back `rejected@check@every-path-shaped-span-reported` in part, which the discussion that entry names decides.

## changelog-surface-tags-dropped: surface tags a pin-move procedure filtered on, gone in 0.11.0

Members: 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow I1.

- **a. What it says.** An adopting project's own pin-move procedure read "every item of each
  changelog whose surface is `checks`, `cli` or `manifest`". The changelogs of 0.11.0 carry no
  surface tag and are split by crate, so the procedure was rewritten to a list of crates; no
  Migration entry said the surface tag was gone. An interaction, with no proposal on the workflow's
  side.
- **b. Whether it still applies.** At v0.10.0 the root changelog's preamble said "Inside a
  subsection, entries are sorted by surface, in the order `checks`, `cli`, `manifest`, `library`,
  `agent-skills`, `gates`, `mutate`", and each entry opened with its surface. At v0.11.0 each
  published crate holds its own changelog,
  `design@knowledge-architect@changelog-per-published-crate`, and an entry is
  "`- <category>, <class>: <text>`", `design@model@changelog-entry-categories`. The change was
  announced: the 0.11.0 section of the package `knowledge-architect` holds the Migration entry "this
  file holds the entries of the package `knowledge-architect` alone, where it held a copy of the
  changelog of the whole project: each published crate of knowledge-architect now ships a changelog
  of its own", and names `changelog knowledge-architect --from <old pin>` as the reading. It does
  not name the surface tag.
- **d. Its kind.** An observation. The installed setup skill never asked a project to filter by
  surface: at v0.10.0 its step on changelogs reads the file whole, "Read the changelog of every
  version crossed"; the filter was the project's own procedure. The crate a changelog belongs to now
  tells which part of the project an entry touches, which is what a surface told.
- **h. The proposal.** No change. A released section is not corrected, per
  `design@knowledge-architect@changelog-section-fixed-at-release`, and restoring one shared file
  with tags would bring back `rejected@knowledge-architect@shared-changelog-in-every-crate` with no
  new argument.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: the restructuring had a Migration entry in 0.11.0, the installed text never relied on the tag, and the per-crate file replaces it per `design@knowledge-architect@changelog-per-published-crate`.

## installed-text-word-rule: the installed text's word rules, owned by a project's domain

Members: 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow I2.

- **a. What it says.** The installed primer and skills call their own directives rules, such as "the
  one-home rule" and "a rule of the decision-recording skill". An adopting project whose domain has
  its own rules, a rule set it implements, reserves the bare word, so each restatement of an
  installed directive in the project translates it, and the project's rules reviewer reported the
  session's bare uses. An interaction, with no proposal on the workflow's side.
- **d. Its kind.** An observation. Inside the installed text the word has one sense, a directive of
  the workflow; a word "used in more than one" sense within the workflow is what the primer
  separates, per `design@agent-skills@term-defined-at-first-load`, and "rule" is not one. The second
  sense lives in the project's domain, which the installed text cannot know.
- **e. Its scope.** Any rename would be chosen for one project's vocabulary, against
  `goal@every-target-project-can-adopt-it`, under which what ships "holds nothing particular to one
  target project". The translation belongs to the project's restatements, which its own reviewer
  already checks.
- **h. The proposal.** No change.

Default: no change, an observation.
Outcome: decided by the session: no change, an observation. Ground: the word has one sense in the installed text, per `design@agent-skills@term-defined-at-first-load`; a rename for one domain's vocabulary is particular to one project, against `goal@every-target-project-can-adopt-it`.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: W3. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-file-changed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## project-skill-missed-answers: the answers on a project skill's addition missed

Members in this file: S-project-skill-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-too-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-work-an-agent-could-carry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-agent-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## no-search-miss-found: answers that report no entry the record search missed

Members in this file: S-missed-entry. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## migration-touched-heads-list-moment: a Migration entry whose act is due after the pin move

Members in this file: W1. The cluster is analysed in the analysis of 2026-12-01-ventus-pin-move-0-11-klarch-workflow.

## plan-directory-migration-by-hand: the move of every plan document into a directory was carried by hand-written scripts

Members in this file: C2. The cluster is analysed in the analysis of 2026-12-01-ventus-pin-move-0-11-klarch-workflow.
