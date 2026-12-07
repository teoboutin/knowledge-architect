---
kind: design
---
# A review repair that changes code is read by no code axis again

## Summary

`skill@knowledge-architect-review@what-review-leaves` sends the decision-record axis again on a
repair that adds, removes or reverses a design head, and states that any other repair is reviewed by
no axis again. A repair commit that changes what the code does falls under "any other repair", so no
adversarial, spec-first or code-shape reviewer reads it before the merge. Three sessions met it;
where the code axes were sent again anyway, they found new failures and surviving mutations in the
repairs.

## Details

### What

The texts, in `path@agent-skills@content/skills/review/SKILL.md` and
`path@agent-skills@content/skills/development/SKILL.md`:

- the review skill: "Any other repair, a rewording or an argument, a mention or a reference added
  inside an existing head included, and a title brought to what its head's body already argues, is
  reviewed by no axis again; one made before the last transcript review is still read by it.";
- the development skill's step 6 sends the review "at any checkpoint where a coherent piece works",
  then "A repair the review asks for lands as `skill@knowledge-architect-review@what-review-leaves`
  says", so a code repair takes the review skill's rule.

The instances, from the retrospective workflow files of the intake of seventy-nine files:

- the changelog-checks slice of this repository, 2026-11-27, W1 of
  2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow: the first round's repairs
  added behaviour, a rewrite of about 700 lines of a pattern matcher, a new workspace search, new
  refusals of three writing commands and new public API items. A fresh adversarial reviewer, sent
  only because the session had lost the first one, found a writer silently dropping a crate's entries
  and ten mutations no test caught, all in repaired or moved code;
- the changelog-command slice of this repository, 2026-11-27, W1 of
  2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow and P1 of its project file:
  on the owner's direction, given in the session's first message, each behaviour-changing repair
  commit got two adversarial reviewers by subsystem. The first repair commit, answering eleven
  findings, held five new failures from accepted inputs and eight surviving mutations, a regression
  the repair introduced among them; the second's round found two failures and four survivors; the
  third's an equivalent survivor and three test gaps. The session first applied the direction to the
  first repair commit alone, and the transcript reviewer caught the narrowing;
- a project that uses the workflow, 2026-11-27, W4 of 2026-11-27-thaum-cost-parts-klarch-workflow,
  checker 0.10.0: a review of 14 axes found four behaviour defects every gate had passed; six repair
  commits fixed them and added tests, read by no code reviewer. After the transcript review, the
  owner's ruling at the merge question led to five commits changing a hot path for speed, merged
  with no reviewer reading them. No defect is known in them.

Not established: whether the code axes sent again would have found a defect in the third instance.

The suspected mechanism, in one sentence: the re-review rule names its trigger by the record, a
whole head, and its exemption "any other repair" reads as covering code, which the development
skill's checkpoint would otherwise send to the code axes.

The shape the files propose: a repair commit that changes what the code does, or a test of it, is
reviewed again by the code axes the development skill names, the adversarial axis at least, scoped
to the repair commits; one instruction added and one narrowed. A trigger read from the diff, a
repair commit that changes a source file of the code, keeps outside the argument of
`design@agent-skills@only-a-head-changing-repair-is-reviewed-again` against a judged trigger, and
outside its argument against every axis at every repair, since it sends the code axes alone; it
contradicts the head's title, that no other repair is reviewed again. Rivals: a sentence in each
project's own instructions, as the changelog-command slice's project file proposes, which leaves
every other project with the rule; the gates alone, which passed every defect the re-reviews found;
the transcript axis, which reads no code. A change made after the review at the owner's ruling, the
third instance's second half, is also the subject of
`issue@agent-skills@a-repair-of-the-last-transcript-review-can-make-another-axis-owed`, whose shapes
a discussion weighs with this one.

Re-entry point: the next review before a merge whose repair commits change code, or the owner's
word, for a design discussion under `skill@knowledge-architect-design`.

### Why it matters

Behaviour no code reviewer read reaches the main branch, against
`goal@the-workflow-leads-to-better-code`; in two of the three instances a re-review found defects
the first round's repairs had introduced. It strains
`design@agent-skills@only-a-head-changing-repair-is-reviewed-again`, and the sentence of
`design@agent-skills@transcript-review-last-before-merge` that a repair commit adding, removing or
reversing no head is reviewed by no axis again. The fix costs a review round
per repair commit that changes code, which the discussion weighs.

### What would close it

A discussion under `skill@knowledge-architect-design` that keeps the rule with a stated answer to
the three instances, or rewrites the trigger of
`design@agent-skills@only-a-head-changing-repair-is-reviewed-again` to send the code axes on a
repair that changes code, records it in that head, and words the review skill so that a code repair
has one reading, with `design@agent-skills@transcript-review-last-before-merge` brought to the
same rule.
