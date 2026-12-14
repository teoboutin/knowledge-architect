---
kind: question
---
# Test 2 keeps entries whose second site is a restatement no one has judged justified

## Summary

The second judging pass of this repository's design heads and `rejected` entries found 46 entries
where one judge failed every test and the other passed one: test 2 for 25 of them, test 1 for 18,
test 3 for 2 and test 4 for 1. Most of the test 2 verdicts count as a second site a text that
restates the decision: a fragment, a skill section, a `CLAUDE.md` line, an agent or a code comment.
The owner reported that many of these restatements look debatable. The restatement rule now
decides those that restate information, and every entry now passes the record gate before a
placement test; the entries are kept until each is judged again.

## Details

### What

Entry test 2 of `skill@knowledge-architect-decision-recording@what-earns-a-head` counts each text
that states the instruction as one site. `primer@where-knowledge-goes` admits no restatement of a
piece of information in a text that reaches a session in the same work as its home, and elsewhere
one sentence with its pointer, where the act needs it; it admits an instruction in each text
loaded at its act, whole only as a fragment and by hand in one sentence at most. A restatement it
does not admit becomes a pointer or is deleted. The decision then has one site, and its head fails
test 2; a fragment's copy of an instruction, or one sentence of it with its pointer, stays a site. A count of sites that includes an unjustified restatement keeps a
head the restatement alone sustains.

The 46 entries, each with its passing judge's verdict and that judge's reason, are listed under
`## Supplement`.

### Why it matters

If a head stands only on an unjustified restatement, two costs follow. The record carries a head no
test admits. The restatement can drift from its home, which `primer@where-knowledge-goes` exists to
prevent. Each later pruning pass will disagree on the same entries again.

### What would close it

Take each entry listed under `## Supplement`, and judge it first against the record gate of
`primer@record-gate`, per `design@agent-skills@record-gate`: one that fails it is removed by the session as
`design@agent-skills@session-removes-an-entry-that-fails-its-tests` says. For one that passes, read
each site its passing judge named against `primer@where-knowledge-goes`: a pointer, a restatement the
rule admits, or one it does not.

- A restatement the rule does not admit is reduced to a pointer, or deleted.
- The entry is then judged again under test 2 with the sites that remain: kept, or removed.
- The entries that passed test 1 are judged again on that test by a third reading; those that
  passed test 3 or 4 are judged on the gate alone, since those tests are now its cases.

## Supplement

### The entries and their verdicts

The pass ran over the tree of the commit "[all] The `Relies on` lists take the third judgement's
defaults on the items the two passes did not agree on". Each line below gives the entry, the passing
judge's verdict and that judge's reason, which names the sites for test 2. The other judge found every test failed.

- `design@agent-skills@nearest-rival-title-is-advice`: passes-2; the passing judge's reason: unsure: two fragments state it, head-shape.md and head-writing.md (line 76, "binds no one, and is not run"); the choice itself is a session ranking, no evidence.
- `design@agent-skills@new-slug-refused-by-design-or-rejected-entry`: passes-2; the passing judge's reason: unsure: stated by the fragment `skill@knowledge-architect-decision-recording@head-writing`, and the argument of `design@query@id-lookup-command` (the need for id) and of the head of absence on a thread's slug (what is built in place of the tie) stand on it, though neither lists it.
- `design@agent-skills@outcome-over-display`: passes-2; the passing judge's reason: unsure: stated in the design skill and in crates/agent-skills/CLAUDE.md, which cites it, two texts, but the design skill's line may only name tables as a display.
- `design@agent-skills@goal-holds-one-intent`: passes-2; the passing judge's reason: The goal-standard fragment (rule 5) and the goal reviewer agent, whose grading table holds the two-intents finding, are two sites.
- `design@agent-skills@goal-owner-statements-go-to-the-reviewer`: passes-2; the passing judge's reason: unsure: stated by the goal-setting skill (step 4, every relevant statement verbatim) and by the goal reviewer agent (line 41), two texts; the part on the display is an absence no text states.
- `design@agent-skills@term-defined-by-the-text-that-coins-it`: passes-2; the passing judge's reason: what-earns-a-record.md argues from it (line 193), project-configuration.md cites it in an argument, and the primer and the plan-terms fragment carry its %% lines.
- `design@agent-skills@divergence-routed-by-its-authority`: passes-2; the passing judge's reason: unsure: the primer's `primer@intent-and-claims` and the development skill both state how a divergence is treated, though only the primer states the routing to the owner at a fork; no head relies on it.
- `design@agent-skills@spec-and-milestone`: passes-2; the passing judge's reason: unsure: the planning skill and fragments/plan-terms.md state one plan document per layer, and no text states a separate detailed plan, which makes the rejected shape a practice the project does not build; whether the two texts state this decision or only the vocabulary is the doubt.
- `design@agent-skills@transcript-pushed-with-the-branch`: passes-2; the passing judge's reason: unsure: at none, a practice the installed text does not build, an approval round per transcript, which no text states (no shipped text ties a transcript to a push); test 4 fails, refuted by argument.
- `design@agent-skills@plan-reviewed-as-a-commit`: passes-2; the passing judge's reason: Sites: the planning skill and the review skill must agree on it, an instance of keeping two parts of the workflow consistent.
- `design@agent-skills@installed-skill-takes-precedence`: passes-3; the passing judge's reason: unsure: test 2 fails, only the primer's paragraph states it; test 3 holds on the harness's observed listing of a plugin's design-discussion skill beside the installed one, though the head grounds itself on the goal.
- `design@agent-skills@gates-convention`: passes-2; the passing judge's reason: unsure: the setup skill recommends the shape and the scaffold `klarch init --rust` writes it (`design@create@rust-scaffold`), two sites if the scaffold's code counts as one.
- `design@agent-skills@staged-check-before-each-commit`: passes-2; the passing judge's reason: Sites: the primer states it and this repository's `skill@klarch-release` skill states `check --staged` before its commit. That skill's step 3 now points to `primer@checker-model` for the checks before a commit, and its step 4 still names the pass of `check --staged` at step 3.
- `design@agent-skills@search-apart-from-the-standing-state-review`: passes-2; the passing judge's reason: unsure: no text cites it and no head relies on it; it passes only as a decision at no site, a reviewer mode the project does not build, if a structural choice of two agents counts as such.
- `design@agent-skills@standing-questions-uncounted`: passes-2; the passing judge's reason: unsure: a practice of absence no text states, against a stated count; whether a stated count is a rival someone would plausibly propose is the doubt.
- `design@agent-skills@code-claims-reads-documentation-completeness`: passes-2; the passing judge's reason: Stated by the code-claims reviewer (its %% line), and development.md argues from it (line 179).
- `design@agent-skills@owner-intent-earns-no-head`: passes-2; the passing judge's reason: Two texts state it, the fragments head-entry-tests.md ("The owner's intent earns no head of its own") and head-ground.md ("A preference about a mechanism, or an intent that is none of those three, is no case of its own").
- `design@cargo-reader@the-caller-finds-the-workspace-manifest`: passes-1; the passing judge's reason: unsure: a reader that finds the workspace manifest on disk would change the signature callers use and could not serve `check`'s reads of a staged or committed tree, so `check` would adapt; tests 2 to 4 fail.
- `design@check@an-extension-reads-a-snapshot-through-the-batch-reader`: passes-1; the passing judge's reason: unsure: it constrains what an extension writer may rely on, consumer interface; its rival is not argued, per the issue it names, so the head's ground is thin.
- `design@check@a-generated-file-s-currency-is-the-check-s-question`: passes-2; the passing judge's reason: unsure: as a head of absence, `index` builds no verify mode, it passes test 2 at no site; the principle it serves already holds the argument and names this head only as its instance.
- `design@check@a-fix-counts-the-installer-s-namespace-whole`: passes-1; the passing judge's reason: unsure: removing only files the install wrote would leave projects to remove the rest by hand after the check reports them, a capability lost.
- `design@check@id-lints-write-no-fix`: passes-1; the passing judge's reason: unsure: a fix that respells hand-written files would change what `--fix` writes in a project; otherwise it restates `design@check@fix-scope` and the principle on safe fixes, which hold its argument.
- `design@check@instance-options-beside-the-instance`: passes-1; the passing judge's reason: A file format projects write.
- `design@check@issue-kind-list-closed`: passes-1; the passing judge's reason: A finding projects meet.
- `rejected@check@model-generic-over-extension`: passes-2; the passing judge's reason: unsure: the count was taken over the tree at the split, not the present tree, so a session may not retake it by one command on the present tree; the type-parameter argument alone is one any reader rebuilds.
- `design@create@init-refuses-the-installer-s-prefix`: passes-2; the passing judge's reason: unsure: the reason, the installer's namespace whose files every install deletes, is respected at `init`'s name check and at the refusal of a DIR in that namespace by `new-component` and `init --component`, two sites.
- `rejected@gates@cross-clippy-in-one-list-alone`: passes-2; the passing judge's reason: unsure: the facts each project would find again (the stub, sccache refusing it) cost work to obtain, but the refutation is the argument that rediscovery is costly; the entry's own ground, an interface others consume, is no recording test.
- `design@git@operations-in-modules-by-domain`: passes-2; the passing judge's reason: Each of the eight modules of crates/git/src cites it in its module comment as the ground of its placement: one reason at eight sites.
- `design@git@trees-written-without-an-index`: passes-3; the passing judge's reason: unsure: test 3 if git's reading of GIT_INDEX_FILE counts as the external behaviour the argument turns on; tests 1, 2 and 4 fail (internal, one site, no evidence).
- `design@knowledge-architect@received-caught-slips-tallied`: passes-2; the passing judge's reason: unsure: stated by `skill@klarch-retrospective-intake`, and the agent-skills head in retrospective.md argues the recurrence count reaches this repository's intake through it; a tripwire also guards it.
- `design@knowledge-architect@scratch-worktree-outside-git-rules`: passes-2; the passing judge's reason: unsure: the root CLAUDE.md states it, and the issue on how parallel work is partitioned and the worktree pool's `design@worktree-pool@take-deletes-unignored-untracked-files` reason from it; no list names it and the second site is a reading.
- `rejected@knowledge-architect@non-exhaustive-on-growing-enums`: passes-1; the passing judge's reason: unsure: its reason rests on Rust's and Cargo's semver rules, an external specification; otherwise it is argument any reader rebuilds.
- `design@model@a-slug-is-read-anywhere-in-its-heading`: passes-1; the passing judge's reason: unsure: reversing it to a fixed position makes a project move its slugs; its rival as written is a bug any reader refutes, and no text cites it.
- `design@model@an-unresolved-reference-is-reported`: passes-2; the passing judge's reason: unsure: the six ways are reported at several sites of the resolver, and plan-documents and entities designs cite them; the wording itself is internal.
- `design@model@citation-free-glob-matches-nothing`: passes-1; the passing judge's reason: Reversed, target projects lose the finding on a dead glob, a capability of the checker.
- `design@model@citation-free-levels-overlap`: passes-1; the passing judge's reason: Reversed, target projects lose the finding on a contradicting declaration.
- `design@model@citation-free-glob-spelling`: passes-1; the passing judge's reason: unsure: reversed, a manifest's glob is silently respelt rather than refused; whether that is a capability lost or a change of surface is doubtful, and the choice for the . segment is the session's ranking.
- `design@model@item-registers-built-in`: passes-1; the passing judge's reason: unsure: reversing it to declared item registers makes each project declare them to keep its items.
- `design@model@model-facade`: passes-4; the passing judge's reason: unsure: model is internal and its facade restates the root's `design@knowledge-architect@api-facade` for this crate, but the rival it refuses, the module tree as the public API, was refuted by a survey of thaum's rules extension at a named revision, evidence the present tree does not hold.
- `design@model@contribution-is-data`: passes-1; the passing judge's reason: unsure: reversing it makes check implement a trait that model's phase 1 calls, a new kind of thing another Component relies on, though the change may stay inside the two crates' boundary.
- `design@model@the-manifest-walk-starts-from-the-absolute-form`: passes-1; the passing judge's reason: unsure: Manifest::find is reachable at the consumer's path and the rival breaks a relative start, but the head records a one-function correctness choice whose rival is a defect, which a comment at that function would also carry.
- `design@query@tripwire-guards-no-rejected-entry`: passes-1; the passing judge's reason: unsure: the guarding column and the --guarding filter are output of a command a consumer reads; reversing would list rejected entries as guarded, a change of what the filter answers.
- `design@worktree-pool@slot-naming`: passes-1; the passing judge's reason: unsure: the rival names slots by axis, which a consumer of take would then have to choose, but the slot's name is otherwise printed output.
- `design@worktree-pool@scratch-per-agent-of-a-take`: passes-1; the passing judge's reason: The refusals with exit 2 and the scratch directory per agent are part of the take a consumer runs.
- `design@worktree-pool@scratch-in-command`: passes-1; the passing judge's reason: The rival adds an option --scratch whose path every consumer would have to choose.
- `design@xtask@source-view-in-the-tool`: passes-2; the passing judge's reason: unsure: the root CLAUDE.md and the tool's README state the instruction to use cargo x skill, sites that a reversal would edit, though the head applies `design@xtask@a-local-task-is-the-maintenance-tool-s` to one command.
