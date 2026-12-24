# Instructions review of the Foundations guidance

Range examined `fac1c2216..65cb83c5e`. Line numbers refer to files at `65cb83c5e`.

Handbook pages are named relative to `.knowledge-architect/handbook/`. The
editable sources are in `crates/knowledge/methodology/src/handbook/bundle/`.

## Verdict

The new guidance is a clear improvement and I found nothing that reverses an
owner commitment. A contributor can now recognise a missing purpose during
ordinary design, offer an idea without presenting it as the owner's, and test
how far a draft reaches. The authority rules survive the rewrite.

Three gaps could still lead to a bad result. All three were present before this
range. The new text makes the first more important, because it gives readers more
ways to move or remove a commitment.

| # | Finding | Status |
| --- | --- | --- |
| 1 | A dropped or demoted goal need not be shown to the owner or noticed by the reviewer | Credible risk |
| 2 | Adding or rewording one uncontested goal does not clearly lead to Foundations | Credible risk |
| 3 | The handbook asks for goal slugs and never shows how to write one | Demonstrated gap, recoverable through the checker |
| 4 | The advice to remove qualifications rechecks only the original case | Smaller risk |
| 5 | Other reviewers can still read one goal without its shared conditions | Known issue, wider than its text says |

I would address 1 before relying on this method for a redirection. Findings 2
and 3 look like small edits.

## 1. A dropped or demoted goal can go unnoticed

### What the reader receives

- `references/foundations.md:265-266` asks the contributor to show the owner
  "the resulting text and its consequential implications". The resulting text
  cannot show what is no longer in it.
- `references/foundations.md:297-302` offers a table of earlier wording for a
  large revision. It is optional and nothing says to show it to the owner.
- `references/foundations.md:299-301` says "A former requirement could become a
  principle or an operating assumption. If the owner retires it, check what still
  relies on it." The owner appears only in the second sentence.
- `roles/foundations.md:3-7` tells the reviewer to compare the proposal with the
  discussion and with its other commitments. Lines 9-12 cover a changed shared
  condition and a goal that moves. No line covers a goal that was removed.

### Case

A project has a goal to publish documentation for independent readers. During a
redirection the owner talks only about navigation inside the editor. The
contributor drafts a new set without publication.

The reviewer follows the role. Every proposed goal matches the discussion and the
goals agree with each other. The missing goal appears in neither source. The
owner reads a coherent set and approves it.

`references/foundations.md:73` names this very hazard, "A commitment the owner
took for granted or forgot". It warns the contributor. The reviewer, who is there
to catch the contributor's omission, gets no equivalent prompt.

### The demotion case

Two readers can treat the sentence about principles differently.

| Reading | What the reader does |
| --- | --- |
| Turning a goal into a principle changes the commitment | Asks the owner first, following the table at line 92 |
| It is reclassification, and only retirement needs the owner | Moves it and shows the new goal text |

The difference matters because line 93 allows a principle to be revised "through
ordinary design authority". Under the second reading the owner loses a reserved
decision without being told.

### Evidence for and against

- The project has seen the mechanism. `docs/plans/engineering-knowledge/material/foundations-investigation/classification.md:250-263`
  records two rewrites that weakened an owner ranking and an owner reservation.
  The owner had agreed to a description that mentioned neither change. Independent
  reviewers caught both.
- The retired reviewer covered removal. In v0.12.0,
  `crates/agent-skills/content/agents/goal-reviewer.md` reported each goal a range
  "adds, rewords or removes" without a recorded ruling. The goal-setting skill said
  "A goal leaves only on the owner's word".
- A careful reviewer could still catch it. The role asks for "missing purposes",
  and "consequential implications" can be read to include a removal. A reviewer
  given a base revision may also inspect the diff.
- I have no observed run in which this happened under the current text.

### What would settle or repair it

Give a reviewer a redirection that silently omits one old goal and see whether
they report it. A possible repair asks the contributor to show the owner which
commitments disappeared or changed status, and asks the reviewer to account for
each earlier goal that has no counterpart. Limit this to a change of commitment.
A full before and after of every phrase would restore an approval burden the
owner deliberately removed.

## 2. An uncontested goal edit has no clear route to the wording tests

### What the reader receives

| Entry point | Occasion described |
| --- | --- |
| Catalogue, `AGENTS.md:324` | Starting a project, changing direction, or questioning a goal, principle or assumption |
| Foundations opening, `references/foundations.md:3-8` | Starting, changing direction, examining the whole, a missing purpose or a commitment in doubt |
| Design, `methods/design.md:85-101` | Repeated rejection, a recurring conflict with a goal, a redirection or a disputed commitment |
| Record, `methods/record.md:86-91` | How to challenge each kind of claim and when to seek a ruling |

None describes writing or rewording a goal that nobody disputes.

### Case

The owner says "make it a goal that the whole presentation stays in one readable
text file". Nobody questions it and the direction of the project is unchanged.
The contributor copies the format of a neighbouring goal and commits the sentence.

This is almost word for word the example at `references/foundations.md:142-154`.
The page explains why the wording would exclude a separate photograph. The
contributor who most needs that explanation had no reason to open it.

A second case is moving a goal to another group for readability. The warning that
this can change its conditions is at `references/foundations.md:206-209`. An
editor who sees only a tidying task is unlikely to look there.

### Evidence for and against

- `docs/plans/engineering-knowledge/material/foundations-investigation/adopters.md:47-69`
  reports that four of nine corrections to one adopter's goals concerned wording
  that reached too far. The owner had approved the draft because the conversation
  went well. An easy agreement is therefore a poor sign that the tests can be skipped.
- The retired skill named the occasion directly. It applied "before writing or
  editing any goals home".
- Design and Record are required reading before any change and both link here.
  A thoughtful reader may follow the link. The gap is a missing cue.

### What would settle or repair it

Ask a fresh contributor to add the goal above and see which pages they open. A
likely repair adds writing or editing a goal to the catalogue description and to
the opening of the page. The description is in `methodology.toml:49`. It would
then reach AGENTS.md and every role.

## 3. The handbook never shows how to write a goal slug

`references/foundations.md:219-220` asks for "level-three goal headings ending in
stable slugs". `references/setup.md:155` says to write goals in docs/goals.md.
Neither gives the syntax.

I searched AGENTS.md and every published handbook page for the form used in this
project's own goals, two hash signs and an identifier in backticks. It does not
appear in any example. `methods/plan.md:115-119` describes it in words for plan
items only.

### Case

A contributor starts a new project. The scaffold writes a goals file with no
entry to copy (`crates/create/src/command.rs:572-578`). The nearest worked example
is `subject:compare-loading-runs` in `methods/record.md:279`, so they reasonably
try `goal:keep-offline`.

### Consequence and limits

- From the source, that heading counts as having no slug. The checker reports it
  and explains the form as "two hashes and the id in backticks"
  (`crates/knowledge/model/src/entity/finding.rs:406-419`). The contributor can
  recover once they run it.
- The cost falls on someone whose build is broken or whose checker is not yet
  installed. The handbook promises to work in that state (`references/setup.md:3-4`).
- Existing projects have goals to copy, so this mainly affects a first goal.
- The retired skill carried a template for the entry.

One short example heading in Foundations or Setup would close the gap.

I tried to reproduce the checker's report in a disposable directory. The checker
takes its file list from Git and saw no files there. Creating a repository was
outside my permissions, so this conclusion rests on the source and on the unit
test at `crates/knowledge/model/src/entity/tests.rs:446-458`.

## 4. Removing qualifications can discard an owner's ruling

`references/foundations.md:255-259` helps a contributor escape a cycle of repairs.
It suggests "Try removing the added qualifications and checking the original case
again."

The advice works when the qualifications came from a reviewer's wish for precision.
It can mislead when one of them records an answer from the owner. Suppose a goal
says the program must work offline. The first review leads to a clarification. In
the second, the owner says licence activation may use the network. Removing both
additions passes the original case and loses the exception.

Two passages reduce the risk. Line 263 says a round without findings cannot settle
a known conflict, and line 267 asks for substantive changes to be rechecked. The
word "try" also leaves room for judgement. Asking which additions the owner
supplied, before removing them, would remove most of the remaining doubt.

## 5. Other reviewers can miss the conditions shared by a group of goals

This is recorded as `issue@knowledge@goal-context`, which is scheduled before
release. I confirm the behaviour and add who is affected.

I ran the existing release binary in this checkout. `klarch show goal@targeted-mutation-testing`
returned the entry and its references. It omitted the group introduction in
docs/goals.md, which promises use without the documentation model or methodology.
`klarch show register@goal` omitted that introduction and the opening priorities.
I did not establish which revision produced the binary.

The Foundations role now tells its reader to use the source files. The other roles
do not. Every role instead receives the shared advice to pass an entry's citation
to `show`, with a note about introductions that mentions subjects only
(`AGENTS.md:65-68`). The fitness role asks its reader to judge conflicts with a
goal (`roles/fitness.md:32`) and carries no warning.

Main sessions are better protected, because `methods/investigate.md:89-94` tells
them to read the goal files in full. A sentence about goals beside the shared
advice would help every reader until the lookup changes.

## Cases the guidance handled well

| Case | Result |
| --- | --- |
| The owner knows the difficulty and cannot state a goal | The page starts from the difficulty and offers four independent comparisons. It does not demand a statement. |
| The agent has an idea the owner never mentioned | The reader must say how they arrived at it and keep it distinct from the owner's words. |
| The owner reacts to a deliberately broad draft | Lines 55-63 separate a trial from text offered for approval. |
| An answer about one case starts to become a requirement | Lines 56-63 and 156-158 let the answer guide design and leave the goal alone. |
| A count of chapters stands in for usefulness | The test in both directions exposes it. The instrument deadline shows when a measurable property belongs in the goal. |
| A goal seems harmful or impossible | It stays in force until the owner rules, and work that leaves the choice open can continue. |
| A new project has few answers | The opening asks only for enough to support the choices ahead. |
| A goal is split in two | The website example follows each use separately, which prevents replacing every citation with the same pair. |
| Someone enters from Design | The cue describes something observable and keeps the exploration inside the open discussion. |

### What the rewrite preserved

I compared both editions of the page. The earlier rules on keeping goals in force,
owner rulings, faithful editorial changes, independent work, incoming references,
visible gaps and the history of a reconsideration all remain. The website example
moved to the last section and still protects publication.

Design no longer says "authority tests" for a disputed commitment. It now says to
apply "the same tests" and to bring a change of meaning to the owner. The authority
rule is still explicit.

The published page matches its source apart from maintenance comments, links and the
command name. At 16,680 bytes it is well below the size at which the authoring
method suggests looking for a split.

## Smaller observation

The section on existing projects opens "For a substantial change of direction"
(`references/foundations.md:67`). A team documenting a mature project for the first
time is not changing direction, yet it needs the same comparison between what the
owner says and what the software reveals. `references/setup.md:159-163` partly
covers this by asking the adopter to investigate behaviour and ask about gaps.
I consider this an opportunity to widen the occasion.

## Coverage and limits

- I read in full the published Foundations page and role, Design, Record,
  Investigation, Authoring, Review, Setup and Audit. I also read the goals, the
  repository guide, the design subjects on setting goals, the related issue and the
  Foundations plan.
- I read the adopter investigation in full and parts of the history and
  classification investigations. I did not check their accounts of other projects.
- I formed the main cases from the delivered text before reading the design
  rationale. I had already seen the commit titles, which mention shared
  qualifications and remaining uncertainty.
- I did not have the owner discussion itself. I cannot judge whether every new
  passage reflects what the owner agreed to. A transcript reader should.
- I examined published roles. I did not see the prompt a managed Foundations
  reviewer receives, so I cannot say whether it includes the discussion or the
  earlier goals. That could reduce finding 1.
- I observed no contributor using the new text. The findings describe what the
  instructions allow. They do not show how often a failure would occur.
- I ran no build, gate or test and changed no tracked file or Git state.
