---
kind: design
---
# The entry tests send to the owner every entry that carries an owner's report, a report of real use included

## Summary

The second judging pass of this repository's design heads and `rejected` entries sent 74 entries to
the owner because a judge found in them a ranking, a report or a doubt attributed to the owner. The
owner reported the view that an owner's report of real use should not be read as an owner's
ranking. These entries are kept until a discussion of the standard decides how each of them is
judged.

## Details

### What

The standard has two rules that send these entries to the owner:

- `skill@knowledge-architect-decision-recording@losing-alternatives` gives the owner the removal of
  an entry "that carries a ranking or a report its text attributes to the owner", and of one "where
  the only question is whether the doubt of test 3 still holds";
- the session's removal of a head, `design@agent-skills@session-removes-an-entry-that-fails-its-tests`,
  follows the same split for heads.

Entry test 4 of `skill@knowledge-architect-decision-recording@what-earns-a-head` does not say
whether an owner's report of failures seen in real sessions is evidence that cost work. The judges
read it two ways. Some took the report as evidence that the instruction is needed, which earns no
head by itself, and then sent the entry to the owner as a report. Others read the same report as an
owner's ranking.

The two judges of the pass agreed on these verdicts:

- 34 entries are a doubt of the owner for both judges;
- 26 entries are a ranking or a report of the owner for both judges;
- the other 14 entries are a ranking, a report or a doubt for one judge only, and the other judge
  passed or failed them.

The pass ran over the tree of the commit "[all] The `Relies on` lists take the third judgement's
defaults on the items the two passes did not agree on". Each line below gives the entry, the two
verdicts, and the text a judge read as the owner's.

### Instances

- `design@agent-skills@owner-words-kept-in-an-issue-on-request`: fails-all and owner-ranking; the text the judge read as the owner's: "The exception is chosen over an issue entry that never quotes the owner"
- `design@agent-skills@no-untested-snippet-is-authority`: owner-ranking and owner-ranking; the text the judge read as the owner's: "The owner reported, from detailed plans seen in use"
- `design@agent-skills@harvest-timing`: passes-2 and owner-ranking; the text the judge read as the owner's: "the owner ranked a decision written once"
- `design@agent-skills@verification-in-primer`: passes-2 and owner-ranking; the text the judge read as the owner's: "the owner reports that these rules, built over work with agents in several projects"
- `design@agent-skills@answer-keeps-its-authority`: passes-2 and owner-ranking; the text the judge read as the owner's: "the owner reported that questioning such answers is discouraged"
- `design@agent-skills@a-goal-reading-is-reported`: owner-ranking and owner-ranking; the text the judge read as the owner's: "The owner asked for the report, from which a reading can be contested"
- `design@agent-skills@workspace-opt-recheck`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner reported planning to keep releasing versions"
- `design@agent-skills@standing-entries-read-at-the-slice-audit`: owner-ranking and owner-ranking; the text the judge read as the owner's: "The owner's account is that the reviewer too often finds, after the work, issues"
- `design@agent-skills@received-file-marked`: owner-ranking and owner-ranking; the text the judge read as the owner's: "as the owner reported keeping them"
- `design@agent-skills@host-lists-are-the-session-s`: passes-2 and owner-ranking; the text the judge read as the owner's: "the owner ranked a question to the owner at every change of a list"
- `design@agent-skills@losing-shape-test`: owner-ranking and passes-2; the text the judge read as the owner's: "the owner reported judging such a head the right solution"
- `rejected@agent-skills@owed-audit-offered-with-a-default`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner reported that adopting projects hold it in an issue run at their discretion"
- `rejected@agent-skills@every-losing-thread-recorded`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains"
- `rejected@agent-skills@every-decision-through-design-skill`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains: sessions have added to a head members"
- `rejected@agent-skills@member-routed-by-approval-scope`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains"
- `rejected@agent-skills@conformance-in-the-harvest`: owner-doubt and owner-doubt; the text the judge read as the owner's: "on the owner's report. It is kept here because a doubt remains"
- `rejected@agent-skills@head-repaired-only-when-touched`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains on that cost to the owner's reading time"
- `rejected@agent-skills@workflow-corpus-shared-out`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains: the corpus grows"
- `rejected@agent-skills@repair-check-left-to-session`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains"
- `rejected@agent-skills@session-settles-calibration`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains"
- `rejected@agent-skills@workflow-repair-steps-reused`: owner-doubt and owner-doubt; the text the judge read as the owner's: "An edit of a head adds no instruction"
- `rejected@agent-skills@wrong-component-outcome-removed`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It leaves a misfiled head unread until a change touches it"
- `rejected@agent-skills@conformance-reader-at-the-checkpoint`: owner-doubt and owner-doubt; the text the judge read as the owner's: "so a reader at the checkpoint would read the same shapes against the same record a third time"
- `rejected@agent-skills@design-listing-cut-in-groups-of-sixty`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner reported that a grouping by quantity alone would most likely make an agent read unrelated entries"
- `rejected@agent-skills@subject-groups-bounded-at-sixty`: owner-doubt and owner-doubt; the text the judge read as the owner's: "A doubt remains whether one agent reads a large subject reliably"
- `rejected@agent-skills@recurrence-of-slips-fires`: owner-doubt and owner-doubt; the text the judge read as the owner's: "Kept on a doubt: it admitted the firing of the tripwire on a member beyond a head's argument"
- `rejected@agent-skills@retrospective-asks-for-unrecognised-lines`: owner-doubt and owner-doubt; the text the judge read as the owner's: "the owner ranked a question loaded and answered by every retrospective"
- `rejected@agent-skills@search-work-is-the-question`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains"
- `rejected@agent-skills@owner-rules-each-criterion`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains: a criterion that costs real work enters a plan"
- `rejected@agent-skills@fork-choice-reversed-only-by-the-owner`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains"
- `rejected@agent-skills@owner-intent-entry-test`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains that an intent of the owner"
- `rejected@agent-skills@goal-measured-by-evidence-from-use`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains that goals"
- `rejected@agent-skills@goal-measure-in-what-the-project-builds`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains that goals with no measure hold the work to them"
- `rejected@agent-skills@goal-set-review-as-an-audit-axis`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner reported, unsure, that a project's root goals stay in the tens"
- `rejected@agent-skills@growth-held-in-every-activity`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains that the bound holds without the hold"
- `rejected@agent-skills@caught-slips-left-uncounted`: owner-doubt and owner-doubt; the text the judge read as the owner's: "Kept on a doubt: should the answer on caught slips"
- `rejected@agent-skills@consumer-scope-check-in-whole-set-goal-review`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains that the design kept serves"
- `rejected@agent-skills@slice-spec-alone-as-audit-work`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept here because a doubt remains that the kept design keeps the audit's work small"
- `rejected@agent-skills@reviewer-not-told-the-operating-conditions`: owner-doubt and owner-doubt; the text the judge read as the owner's: "A doubt remains on the design kept"
- `design@check@fix-with-staged`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner reported judging that argument not definitive"
- `design@check@fix-leaves-its-deletion-unstaged`: owner-ranking and owner-ranking; the text the judge read as the owner's: "on the owner's report that deleting or renaming a skill is rare"
- `rejected@check@fixture-marker-macro`: fails-all and owner-doubt; the text the judge read as the owner's: "It is the recorded fallback should a literal outside the tool"
- `rejected@check@literals-as-data-in-every-crate`: owner-ranking and owner-ranking; the text the judge read as the owner's: "which no goal ranks: the owner's ranking"
- `rejected@check@sentinels-accepted-everywhere`: owner-doubt and owner-doubt; the text the judge read as the owner's: "Recorded because doubt remains on `design@check@checked-sentinel-values`"
- `rejected@check@claude-md-in-every-component`: owner-doubt and owner-doubt; the text the judge read as the owner's: "Doubt remains on the second half of the argument"
- `rejected@check@session-start-hook-primer`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains"
- `rejected@check@kind-named-rejected-alternative`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner reported finding a register of alternatives alone a bit odd"
- `rejected@check@entry-reachable-by-citing-a-goal`: owner-doubt and owner-ranking; the text the judge read as the owner's: "It is the candidate if heads of absence prove to be written"
- `design@cli@a-refusal-by-arguments-is-tested-by-one-undeclared-argument`: owner-ranking and passes-2; the text the judge read as the owner's: "the owner ranking the effort such a test costs above what it would detect"
- `rejected@create@init-extension-hook`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner reported that a project with an extension would not need to run `init`"
- `rejected@create@init-refused-outside-a-repository-root`: passes-2 and owner-doubt; the text the judge read as the owner's: "The kept rule does not spare every mistaken run a messy cleanup"
- `rejected@git@index-named-by-the-caller`: owner-doubt and passes-2; the text the judge read as the owner's: "It is kept for a later command that needs an index of its own"
- `design@history@history-output-shape`: owner-ranking and owner-ranking; the text the judge read as the owner's: "The triocfd tool's coloured, longer report served mostly a human reader, as the owner reported"
- `design@knowledge-architect@worktree-pool-and-klarch-worktree-names`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner ranked a crate's name that sets the pool apart"
- `design@knowledge-architect@skill-change-is-a-patch`: owner-ranking and owner-ranking; the text the judge read as the owner's: "which no goal ranks: the owner's ranking"
- `rejected@knowledge-architect@shared-changelog-in-every-crate`: owner-doubt and owner-doubt; the text the judge read as the owner's: "kept as a starting point because a doubt remains"
- `rejected@knowledge-architect@harness-kept-in-check`: owner-ranking and owner-ranking; the text the judge read as the owner's: "It loses on a ranking"
- `rejected@knowledge-architect@each-project-writes-its-runner`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains"
- `rejected@knowledge-architect@changelog-read-by-every-check`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept as a starting point because a doubt remains"
- `rejected@knowledge-architect@machine-readable-checker-output`: owner-ranking and owner-ranking; the text the judge read as the owner's: "The owner reported, as a judgement of expected use"
- `rejected@knowledge-architect@exclusion-put-to-the-owner`: owner-doubt and owner-doubt; the text the judge read as the owner's: "A doubt remains that the session's exclusions serve every goal"
- `design@model@milestone-entries-are-directories`: passes-1 and owner-ranking; the text the judge read as the owner's: "a choice no goal ranks, and the owner's ranking"
- `rejected@model@star-names-every-carrier-of-a-register`: owner-ranking and owner-ranking; the text the judge read as the owner's: "It loses at the owner's fork, which no goal ranks"
- `rejected@model@reserved-word-for-the-root`: owner-ranking and owner-ranking; the text the judge read as the owner's: "It loses at the owner's fork, which no goal ranks, and on a measured cost besides"
- `rejected@model@plan-register-references-have-no-anchor`: owner-ranking and owner-ranking; the text the judge read as the owner's: "which no goal ranks: the owner's ranking"
- `rejected@model@section-kind`: owner-ranking and owner-ranking; the text the judge read as the owner's: "which the owner reported as important"
- `rejected@model@cross-plan-item-citation`: owner-ranking and owner-ranking; the text the judge read as the owner's: "a moment the owner reported might not be the best for it"
- `rejected@model@component-placeholder-anchor`: owner-doubt and owner-doubt; the text the judge read as the owner's: "which is the doubt this entry keeps, against goal@adoption-is-easy"
- `rejected@model@home-kind-word`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner ranked how home reads"
- `design@mutate@one-file-per-run`: passes-1 and owner-ranking; the text the judge read as the owner's: "which no goal ranks: the owner's ranking"
- `design@query@search-unit-above-half-the-bound-alone`: owner-ranking and owner-ranking; the text the judge read as the owner's: "the owner ranked an agent's attention kept undivided over a large Component"
- `rejected@query@small-units-in-large-units-room`: owner-doubt and owner-doubt; the text the judge read as the owner's: "It is kept because a doubt remains"
- `design@testing@test-files-outside-the-walk`: owner-ranking and passes-2; the text the judge read as the owner's: "the owner ranked the cost of building a shape above its other costs"
- `rejected@worktree-pool@feature-hook-mode`: owner-ranking and owner-ranking; the text the judge read as the owner's: "It was not kept because the owner reported that"

### Suspected mechanism

The standard puts an owner's report of a failure seen in real use in the same class as an owner's
ranking of costs no goal ranks. A ranking binds as the owner's word. A report is a premise open to a
measurement, per `primer@owner-word-premise`. One rule sends both to the owner, so the entry is
never judged on the report as evidence.

### Why it matters

These 74 entries stay in the record unjudged. Each later pruning pass sends them to the owner again
under the same rule, and the owner rules on each one by hand. The standard is
`design@agent-skills@entry-test-1-reads-function-and-contract` and its siblings. It strains
`goal@the-owner-decides` both ways: questions the record could answer reach the owner, and the
owner's report gets no weight as evidence.

### Re-entry point

A discussion of the entry tests and the recording tests under `skill@knowledge-architect-design`.
It decides two things:

- whether an owner's report of real use is evidence under entry test 4 and recording test 2, or a
  premise of another kind;
- whether such a report, and a doubt under recording test 3, still send an entry's removal to the
  owner.

### What would close it

The discussion decides, and the standard is changed or kept, with the reason. Each listed entry is
then judged again under the standard as it reads after that decision: kept, or removed by whoever
the standard then gives the removal to.
