# Knowledge of architecture and methodology held outside Knowledge

## What this report covers

This is a historical investigation of the root design home, this repository's agent
configuration, its local guidance and the root issue register. It asks which of their
explanations really concern how projects organise knowledge or how methods teach,
whether those explanations are still right, and what must survive if they move or go.

Line numbers refer to the `knowledge-migration` branch at 3fb3d016a. The root documents
discussed here are unchanged since 7a160b88e, where most of the reading was done. The older
state is the tag v0.12.0. Commit identifiers on this branch may change when it is
rewritten, so the first mention of each important one also gives its subject.

Statements marked **Fact** were read in the files or history, or observed by a command.
**Judgement** marks my interpretation. **Gap** marks what I did not establish.
Nothing here has been discussed with the owner beyond the exchanges cited by question number.

## Main conclusions

| Priority | Finding | Recommendation |
| --- | --- | --- |
| 1 | A local writing rule forbids history in durable files, which contradicts the handbook and the practice in Knowledge | Correct it soon, since it steers the migration itself |
| 2 | The design of run phases sits at the root, although everything it governs is under Knowledge or uses it | Divide it between Knowledge, Model and Check |
| 3 | A subject reversed its rule and kept its identifier. Three issues still draw the old conclusion from it | Correct the issues and move the general lesson |
| 4 | About a dozen component explanations argue from criteria that no longer exist | Recover the reasons in ordinary words and retire the vocabulary |
| 5 | Two root subjects explain why knowledge is versioned and why references stay checked | Move both into Knowledge and restore an argument each lost |
| 6 | No maintained subject explains how to write for a reader who lacks this project's record | Add one, after checking the neighbouring subjects |
| 7 | Several root issues describe an installation that no longer exists, while one that looks obsolete is still live | Dispose of them individually as listed below |

## 1. The rule against history contradicts what we teach

**Fact.** `.knowledge-architect/guide.md:26-27` says “Current reality only” and allows no
history of changes outside a crate's changelog. It is older than the present record. It was
present in the workspace import of 2026-10-01 (831519e8b, “Restructure the imported checker into
the knowledge-architect workspace”), stood in the root CLAUDE.md at v0.12.0, and moved
into the guide when local procedures became handbook additions (a0cf61da7).

**Fact.** The recording method asks contributors to preserve the circumstances that shaped a
choice. Subjects in Knowledge do so. `design@knowledge@citation-purpose`,
`design@knowledge@value-of-guidance` and `design@knowledge@design-subjects` all use earlier
practice to explain a present choice.

**Judgement.** Read literally, the rule would remove much of what this migration recovers.
The sensible concern beneath it is that an obsolete statement can pass for a current one.
Replace the rule with that concern, or drop it and rely on the recording method. The owner
has already asked to reassess the prohibition, in the table at
`docs/plans/engineering-knowledge/first-contact.md:231-240`.

Four neighbouring passages in the guide raise related problems.

| Passage | Problem | Suggested outcome |
| --- | --- | --- |
| guide.md:25, prefer lists and tables | It covers a listing of different items, but a hurried reader can apply it to an argument. Splitting a causal argument can hide the cause, as `design@knowledge@presentation-and-meaning` explains. | Retire in favour of the prose reference. |
| guide.md:36-50, the third column “it leaves when” | It duplicates the table in AGENTS.md. It also asks for a retirement condition on every kind of knowledge, a form `design@knowledge@presentation-and-meaning` treats as misleading. The owner has asked to replace this column. | Keep only the rows with a genuinely local destination, notably the two Knowledge areas, adopter guidance and issues of our own configuration. |
| guide.md:52-56, no stale numbers | It sends the magnitude to the commit message, while line 48 says a measurement can remain useful for comparison. A reader of the design then lacks the value needed to judge the claim. | Move the general distinction to shared recording or prose guidance. See below. |
| guide.md:57-58, “the cold-reader standard in issues guidance” | No such standard exists in the handbook. The same broken pointer is in `tools/xtask/docs/open-issues/README.md:3` and `crates/gates/docs/open-issues/README.md:3`. | Remove all three. The checker cannot find them because they are plain prose. |

On numbers, the owner reports that agents spend effort refreshing counts or report them
as errors, and expects the concern to generalise to adopting projects
(`first-contact.md:242-258`). The proposed distinction there separates a promise or
threshold, a dated observation with its circumstances, and an inventory that a reader can
query. `issue@methodology@a-head-s-measurement-says-nothing-of-its-magnitude` holds the
remaining question. This is the best candidate in the guide for promotion to shared guidance.

## 2. Run phases belong with Knowledge and its children

**Fact.** `docs/design/run-phases.md` has three subjects. All describe how the record is read,
when an answer over it can be trusted and how the checker orders its findings. A search
found references to them in 26 files outside the root design home. They are in Check, Model,
Query, Create, History, Knowledge, Methodology and Testing. In the root design home only
`docs/design/tools-and-workflow/project-scope-and-adoption.md:221` uses the area, as an example.

**Fact.** The area was written on 2026-12-07 (b939f50f4, “Step 2 of the spec of structured
findings”). Model and Check were then separate components with no parent below the root.
Knowledge became their parent on 2026-12-21 (1a9351476, “Nest model, check, query and
methodology under their shared design”).

**Judgement.** The root was the lowest place that enclosed both. I infer this as the reason
for the placement, since I found no statement of it. That reason has gone.

A single move would carry a mixture into Knowledge. I suggest this division.

| Current material | What it explains | Suggested home |
| --- | --- | --- |
| `phases-gate-the-report`, lines 5-10 | Findings over an incomplete reading are both missing and false | Already the subject of `design@knowledge@validity-for-exploration`. Enrich that subject with the false finding, since its present examples concentrate on missing ones. |
| Same subject, phases 1 to 3 and the single producer chain | How Model builds each input from the last | Model. `crates/knowledge/model/src/phases.rs:1-6` already states the substance. |
| Same subject, phase 4, the summary and the refusal of a gate per document | How Check reports a stop without suggesting a pass | Check |
| `a-writer-refuses-over-an-incomplete-model` | Which commands refuse | The shared requirement is already in Knowledge. Keep each command's behaviour with its owner in Check, Query, Create or History. |
| `findings-ordered-where-collected` | Report order | Check |

Preserve these points through the division.

- A stopped report must name the phases it did not judge, so nobody reads the stop as a pass.
- A finding is classified by where it is produced. A label at each site would let a contributor
  add an ungated finding by mistake.
- A check whose findings another check consumes must run in an earlier phase.
- The alternative of hiding only affected findings was rejected partly on an estimate of three
  times the machinery. The text honestly says that nobody measured it.
- Generated files refuse to be written over an incomplete model because they would list
  rows nobody asked for.

Three corrections follow from the same reading.

- **The three phases do not deliver what Knowledge now requires.** Knowledge asks for structural
  and relational validity before exploration. Phases 1 to 3 leave dangling references to
  phase 4. Reusing the present gate for lookups would therefore fall short. The working plan
  confirmed this in a trial (`docs/plans/engineering-knowledge/recording.md`, under “Should
  exploration require a sound record?”). `issue@knowledge@validate-record-for-exploration`
  holds the work. Say so wherever the phases are explained.
- **One issue criticises an argument that has been withdrawn.** The opening of
  `crates/knowledge/query/docs/open-issues/unreadable-input-disappears-from-lookup.md` says the
  writer subject assumes every answer from `show` survives missing input. Commit 0ff40299d
  withdrew that at `docs/design/run-phases.md:55-59`. The defect it describes remains. Only the
  attribution needs repair.
- **Two reasons in the ordering subject are weak and the text admits it.** Putting `agents` first
  once helped because a missing installation explained unresolved references (lines 88-90).
  That reason is obsolete and only stable grouping remains. The choice to print a commit's
  message before its files has a better argument against it than for it (lines 98-104). Keep the
  admission with `issue@check@commits-stops-at-the-first-failing-commit`.

`crates/knowledge/check/docs/design/README.md` currently directs readers to the root for the
classification. It needs a new route after any move, along with the 26 files counted above.

## 3. A reversed rule kept its name and still convinces three issues

**Fact.** `docs/design/agent-configuration.md:26-34` has the identifier
`received-caught-slips-tallied`. Until 2026-12-19 it required a tally of caught mistakes and an
issue whenever two reports named the same instruction. Commit b77be99ec, “Investigate
received reports by subject”, replaced this. The text now says that recurrence across files
tells us little alone.

**Fact.** These passages still use the subject as authority for the old rule.

- `crates/knowledge/methodology/docs/open-issues/verify-before-relying-lapses-recur-beyond-the-claim-check.md:14`
  says the instruction “recurs under” it, and line 46 cites it again.
- `crates/knowledge/methodology/docs/open-issues/where-knowledge-goes-slips-recur-in-commit-messages-and-heads.md:15`
  says fourteen lines “make it recur under” it. Line 84 cites it again.
- `crates/orchestration/docs/open-issues/review-briefs-recur-against-the-review-invariants.md:36`
  uses it to decide that older lines count for nothing.

The checker passes, since every reference resolves.

**Judgement.** This is a real and compact example of the difficulty in
`design@methodology@maintaining-affected-knowledge`. A tool can keep the citations valid
while the conclusions become false. Reassess each issue on its evidence. Do not simply
delete the citation, because the premise that made the issue worth opening went with it.

The general content is methodology. It distinguishes a safeguard that worked from an
instruction that failed, and says when counts can be compared. It belongs beside
`design@methodology@evidence-scope` or the subject on targeted retrospectives. The local intake
guidance repeats it under “Explain what happened” in `.knowledge-architect/intake.md`, and can
point there. Choose a new identifier that describes the present lesson.

Of the other subjects in that file:

- `workflow-findings-stay-here` is truly local and should stay.
- `committed-findings-analysis` (lines 12-24) mixes a local archive with a general lesson. The
  lesson is that analysing each report as it arrives forced decisions before anyone knew which
  question mattered. No other text cites it. Move the lesson to Methodology and leave the
  provenance and exclusion rules with the archive.
- `supported-clients` (lines 36-65) describes product support and
  serves `goal@supported-agent-harnesses`. It is misplaced under local agent configuration.
  Harnesses or the shared product scope would fit better. This is outside Knowledge.

## 4. Component explanations argue from criteria nobody can look up

**Fact.** `docs/design/components.md` measures components “against the default Component
criteria” at lines 75, 144, 186, 253, 397, 456, 497, 525, 619, 794 and 853. Nearby passages rely on
“the domain ground”, “the use ground”, “the dependency ground” and “the signals for a split”.
`docs/design/build-and-tests.md:85` and `:324` and `docs/design/versions-and-releases.md:152` use
the same vocabulary.

**Fact.** Those terms came from the component creation skill at v0.12.0. A design rule then
required every component's explanation to argue each criterion. The skill and its design left on
2026-12-17 (caf69475b and 25ec38900, “Adopt the executable workflow in this repository”).
The present `design@methodology@component-cut-grounds` defines no such list. It also treats a
component and a crate as separate decisions, which the old form joined.

**Judgement.** The form asked for an answer to every criterion, so readers now meet
arguments that hold only by the form alongside reasons that matter. The more recently rebuilt
component subjects do without it and are easier to follow. Rework the older ones when they are
next examined. Look for the dependency a crate prevents, the consumer it serves and the change
it keeps local. For example, keeping the model apart from the checker lets a tool read the
record without linking every check. That reason stands without any criterion.

`issue@knowledge-architect@component-heads-may-argue-a-criterion-by-a-second-reason-to-change`
asks whether seven explanations satisfy the old list. The question has lost its standard. Replace
it with the wider problem described here, or close it once the subjects are reworked. One lesson
deserves a check first. The old design recorded that proposals to split a crate often rested only
on finding “a second reason to change”, and that sessions usually kept a module instead. The
issue `re-exported-interface-items-are-hard-to-see-from-the-defining-crate` in Methodology still
refers to that refusal. **Gap.** I found the lesson in no present design subject by searching
for its wording. The advice that “a module can suffice” may be its successor.

A related phrase, “which no goal ranks”, appears about twenty times in the root design home
and in several components. It is a remnant of a convention for recording a choice made by
preference. Nothing now explains it. It still carries useful information, since it tells a
later contributor that no commitment stands behind the choice. Write that plainly when
editing each subject. A sweep to replace the phrase would add little.

## 5. Two root subjects are foundations of the knowledge architecture

### Why the record is versioned with the project

**Fact.** `design@knowledge-architect@the-record-lives-in-the-repository`
(`docs/design/tools-and-workflow/project-scope-and-adoption.md:351-363`) is the leading example in
`design@knowledge@preserving-understanding`. Its only other design use is in agent
configuration.

**Fact.** At v0.12.0 it was a principle in `docs/principles/the-record-and-the-workflow.md`.
It gave a reason that is now only hinted at by “check citations”. An entry in an external
tracker can be the target of no checked reference, because the checker resolves references
within one tree. The old text also named the commit message as a home for a reason recorded
beside code.

**Recommendation.** Move it into the Knowledge area on kinds of account or preserving
understanding. Restore the argument about checked references. Keep the accepted cost, a branch
and review to open an issue, and the condition for reconsidering storage. The present wording
about offline search, older revisions and an extra service should survive too, since the example
in Knowledge depends on it.

**Lead.** I found no explanation in Knowledge of when a commit message is an adequate home for a
reason. The implementation method mentions discoveries that matter “beyond the commit
message” (`.knowledge-architect/handbook/methods/implement.md:531`), which assumes the
distinction. A short explanation could help.

### Why plain text does not repair a reference

**Fact.** `design@knowledge-architect@plain-text-is-no-repair` (same file, lines 365-376) is used
by Model and Check, by a Methodology issue and by the root design of builds and releases. It concerns the relation between a writer's
intention and what a tool can check.

**Fact.** The v0.12.0 version argued that an unchecked form clears a finding for good. A habit
of using it would empty the check while every run still passed. It also said that each new
exception weakens the check and must be argued as a change of the rule. Today's version keeps
the first point briefly and has dropped the second. An open issue in Check,
`a-record-of-a-deliberation-has-no-form-for-an-entry-another-branch-removed`, still says that
the set of exceptions is closed.

**Recommendation.** Move it beside `design@knowledge@citation-purpose` or
`design@knowledge@explicit-knowledge`. Restore the reason about habit. Decide whether the set of
exceptions is still closed, then correct either the subject or the issue. Leave specific
spellings with Model and Check. Keep the distinction that ordinary prose mentioning a directory
owes no reference.

### Neighbours that should stay for now

`limits-of-an-answer` and `attention-after-automation` in the same file explain what callers
may wrongly conclude from a result and what automation can hide. They apply to every tool,
including Git operations and gates, so the root is a defensible home. Both principles
also bear directly on methods. The section “What should survive simplification?” is about
shortening instructions. Give Knowledge a clear route to it and compare it with
`design@knowledge@value-of-guidance`. The working plan already considers an area on what tools
can establish. Settle that before moving anything.

## 6. Writing for a reader who lacks the project's record

**Problem.** An author here has our record in reach. An instruction can seem complete to its author
because of a reason the recipient will never see. A checked reference that resolves here
names nothing in an adopting project, on crates.io or in a downloaded package.

**Fact.** The consequence is handled in several unconnected places.

| Place | Reader | What it says |
| --- | --- | --- |
| `docs/design/versions-and-releases.md:245-280` | Someone reading a changelog | References resolve nowhere in a consumer's copy |
| `docs/design/naming-and-packaging.md`, subject `crates-io-page-file` | Someone finding the crate | The page names nothing it cannot show |
| `crates/knowledge/check/docs/design/reference-lints.md:222-270` | Any declared file | How the checker enforces it |
| `.knowledge-architect/release.md:54-56` | An adopting agent | “Shipped instructions must cite no project entry”, with no reason or design cited |

**Fact.** v0.12.0 explained the general case twice. The principle
`installed-text-works-with-what-an-installing-project-holds` described the author whose
context completes the text. The subject `shipped-text-cites-no-entry` listed which references
are true in every project. Neither identifier exists now.

**Judgement.** The release rule is still sound but has lost its explanation. The missing subject
fits Knowledge, close to context and presentation. Its question might be “Can this reader
follow the reference or supply the missing reason?” It should cover both failures. Removing
citations alone would satisfy the release rule while leaving an instruction that depends on
an unstated local reason. `principle@start-from-adopter-needs` covers what to offer and does
not address this. Methodology could apply it when writing guidance, with Check enforcing the
mechanical part.

**Gap.** I searched the design of Knowledge and its children by wording and read the headings of
the Methodology area on writing methods. A subject phrased very differently could have
escaped me.

## 7. Root issues

Many root issues carry a notice asking for a recheck against current guidance. Here is what the
recheck suggests.

| Issue | Finding | Suggested outcome |
| --- | --- | --- |
| `heads-stand-on-heads-they-do-not-cite` | Still live. Of its thirteen candidates, eight pairs name two subjects that both exist, and none of those eight declares the reliance today. Four others name removed subjects on at least one side or a retired standard. One, on installation prefixes, names two subjects whose rule was reversed. | Keep. Reduce to the eight pairs and move it to Knowledge under `design@knowledge@direct-reliance`. |
| `which-relations-should-guide-knowledge-selection` | Entirely a Knowledge question. It retells the history now in `design@knowledge@citation-purpose`. | Move to Knowledge and shorten the shared history. Update `docs/roadmap.md:34` and the other citing issues. |
| `the-target-project-and-its-asks-are-stated-to-no-adopter` | Its premise is gone. `development-scope` no longer gives five conditions, the setup skill no longer exists, and the seven READMEs it names now point to the scope subject. | Close. Preserve separately, if still true, the lead that creating a project without version control conflicts with the Git assumption. |
| `four-leads-for-new-decisions-from-the-principle-judges` | Its standard for a principle and its judges are retired. Lead 2, why a test must detect a mistake, now has an answer in `design@methodology@testing-sensitivity`. | Close after moving lead 4 to the related Git issue it already names. |
| `component-heads-may-argue-a-criterion-by-a-second-reason-to-change` | See section 4. | Reframe or close. |
| `the-workflow-has-no-skill-for-branch-work-or-releasing` | Overlaps an open Methodology issue on branch and merge procedures. It still speaks of the “conditions” of `development-scope`. | Merge the branch part into Methodology. Compare the release part with `no-release-procedure-is-shipped-to-a-consuming-project`. |
| `this-repository-s-own-tools-are-not-checked-for-a-generic-part` | The local skills it lists are gone. The question remains useful for local guidance and xtask commands. | Rewrite around those, or let this migration answer it. |
| `the-skill-bundling-passes-are-tied-to-this-project-s-skills` | The owner now expects command help to suffice. | Close unless a concrete consumer appears. |
| `when-should-a-refactor-share-one-branch` | A methodology question with useful experience, also used as evidence by the plans. | Move to Methodology with its evidence. |
| `sharing-tentative-observations` | Concerns the Journal and what separates an observation from maintained knowledge. Contains the owner's experience of stale automatic memory. | Move to Journal and let Knowledge cite the experience. |

The eight pairs are easy to recheck. Each arrow goes from the dependent subject to its premise.

- `design@model@anchor-collisions-refused` → `design@check@deepest-anchor-wins`
- `design@check@deepest-anchor-wins` → `design@model@every-path-names-its-anchor`
- `design@git@per-user-ignore-file-pinned` → `design@model@git-supplies-the-walk`
- `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` → `design@knowledge-architect@main-is-guarded-by-a-ruleset`
- `design@knowledge-architect@no-branch-sha-is-cited` → `design@knowledge-architect@rebase-merge-alone`
- `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file` → `design@knowledge-architect@rebase-merge-alone`
- `design@knowledge-architect@post-merge-platform-read` → `design@knowledge-architect@other-systems-on-each-pull-request`
- `design@knowledge-architect@owner-confirms-the-trusted-publisher` → `design@knowledge-architect@publish-credential`

Their existence and the absence of a reliance line are facts. Whether each argument truly
depends on the other still needs a reader. The first would also have a Model
subject relying on a Check subject, which runs against the direction of their code dependency.

## 8. Lessons from the old principles that may have been lost

The root principles of v0.12.0 were replaced during the move to the present foundations. Most
have a deliberate successor. Searches of current text found no
clear successor for the first part below, and only partial ones for the other two.

- **Tests through the public interface.** The old principle said that when an integration test
  cannot observe an effect a dependent could see, the interface hides it from dependents as
  well. The awkward test is evidence about the design. This is a transferable lesson and a good
  candidate for the implementation method or `design@methodology@testing-sensitivity`.
- **What remains owed outside the operating conditions.** The old principle still kept a guard that costs one
  check where the operation already happens, and still required reporting a failure the
  code observes. `design@methodology@adverse-conditions` and the implementation method cover the
  choice of response. Check whether this inexpensive middle ground is clear there.
- **Repeated special cases.** The same principle treated a case handled at many sites as a
  reason to look for one place to handle it. General architecture guidance may cover this.

The old rule that reviewers use the writer's criteria survives in
`design@methodology@independent-judgement`. The old rule of one command per question was
deliberately relaxed in `principle@one-computation-per-answer`. Neither needs recovery.

## 9. Smaller corrections in local guidance

- `.knowledge-architect/release.md:98-100` asks for `standards` and `basis.additional.changelog`
  fields. I found neither spelling elsewhere in tracked Rust, Markdown or JSON files outside
  the plans and changelogs. The procedure is probably obsolete. Compare with the current review operation
  before the next release.
- `.knowledge-architect/release.md:58-59` names the same help command twice.
- `.knowledge-architect/changelog.md` speaks of “axes”, “design heads” and “rejected entries”. The
  last kind no longer has a register.
- `.knowledge-architect/guide.md:66-71` tells contributors to consult the retrospective reports before each
  diagnosis. That directory holds only its README. The owner has questioned the instruction.
- `.knowledge-architect/guide.md:3` has a sentence with two conflicting constructions.
- The guide's Git section repeats design subjects and has its own open issue. The owner favours
  substantial removal, so I propose nothing further.

## Choices already settled

The owner has discussed the homes of several root principles and assumptions. I found no new
evidence for moving them. See `docs/plans/engineering-knowledge/recording-foundations.md:460-586`,
covering Q1266 to Q1289.

- Adopter needs, migration cost, portability, declared inputs, one computation per answer,
  protection of project work and resource lifetimes stay in the root design.
- The Git, linear history, routine access and main session assumptions stay with development scope
  and work coordination.

The migration cost subject also explains how a converter can produce a valid record while
losing a distinction. Add a route from Knowledge and leave the subject where it is.

The root also remains right for which components exist, how crates are packaged and versioned,
how changes reach main, and rules on printed paths and Git operations.

## Suggested order of work

1. Correct the guide's rule on history, its broken pointers and the three issues in section 3.
   These are small and can mislead people working on the migration now.
2. Move the two foundations in section 5 and write the subject proposed in section 6.
3. Divide the run phases together with the work on Model, Check and Query, since the boundaries
   between them are being examined anyway.
4. Rework component explanations as each component is visited.
5. Dispose of the root issues once their destinations exist.

Questions that need the owner are whether the exceptions to checked references are still
closed, whether the number guidance becomes a shared recommendation, and where the planned
area on tool results should live.

## Limits of this investigation

- History was read selectively through file history, text searches and v0.12.0. Session
  transcripts were not read, so motives are inferred except where a source states them.
- Only the checker and the `show` command were run, with a binary already present in the
  build directory. I did not confirm that it matches the current sources. It passed the tree
  without findings. No tests or gates were run and no reported defect was reproduced.
- Absence of a lesson means that searches for its likely wording found nothing. Before
  writing a replacement, look for the idea under another name.
- The root issues outside section 7 were read only enough to judge that their subject was
  packaging, platforms, tests or commands.
