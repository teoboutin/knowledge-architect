# Plan around the work

%% No heading for essential responsibilities here, per `design@methodology@readers-are-told-what-binds`.
This page adds no essential responsibilities of its own. Those in
AGENTS.md and in the other methods you use still apply, and so does anything
that the project requires.

%% See `design@methodology@the-owner-chooses-whether-a-plan-comes-first`, and `design@methodology@one-status-cannot-describe-a-whole-plan` for the table of purposes.
## What would someone lose without a plan?

A short explanation in the discussion can be enough for a repair.
When a [discussion](handbook:methods/discuss.md#close-the-discussion) closes, the owner chooses whether a plan comes first.
Start a working document during [design](handbook:methods/design.md)
when a decision needs to survive an interruption, several people
will act on it or a change is hard to evaluate as a whole. Ask who
will use it and what they would otherwise have to guess.

| Purpose | What the plan provides |
| --- | --- |
| Exploration | During an [assessment](handbook:methods/assessment.md), a place to explain what you have learned and what to examine next while the outcome is still open. |
| Communication | A shared picture of the proposal while participants can still change it. |
| Continuity | A way to recover settled choices, outstanding questions and the reasons behind them. |
| Coordination | Dependencies, responsibilities and opportunities for independent work. |
| Execution | Enough understanding to carry out the intended work autonomously. |
| Evaluation | A basis for judging whether the work achieves what was intended. |

One document can serve several purposes. Use these purposes to
choose what to explain. A record of an experiment might help the
owner decide what to try next and later help a reviewer understand
why the team chose a particular approach.

%% See `design@methodology@a-design-discussion-is-archived-with-its-branch`.
When a discussion uses numbered questions, note the relevant numbers
where you explain each subject. This gives a reader a way back to
the exchange if a qualification matters later. Group the explanation
by subject even when the discussion returned to it several times.
If numbers repeat across sessions, mention which conversation to
look in. No particular notation or check of every number is needed.

## What do we need to learn by doing the work?

%% See `design@methodology@what-comes-next-decides-how-much-to-settle`, and `design@methodology@one-status-cannot-describe-a-whole-plan` for a trial that settles one thing and leaves another open.
### Try an idea with the owner

If the owner can judge something better by trying it than by reading about it, build a small trial before you write the choice down as settled.
Keep the current version to compare with. Check yourself what the owner would not notice. Then write down what
the trial settled, what failed and under which conditions you tried.

For example, a game designer wants a character to turn around more easily. Let braking start earlier, and ask the owner to play both versions.
The game also promises that a recording replays exactly, which nobody feels while playing. Afterwards the working document might say

> The owner wants to keep the easier turn from earlier braking. We tried only a keyboard, and a controller may need another setting.
>
> The prototype replayed the same recording twice and the character ended in different places. In the original version it did not.
> We suspect input sampling. Resolve this before adopting the new braking code.

The response on a keyboard is settled, and the prototype still fails a requirement. Someone can investigate the replay while
the owner tries other changes on the original version.

### Change the plan where the work changes

Revise the explanation as choices settle. Group related subjects and put
corrections where the reader will need them. Keep alternatives and reasons
that clarify the choice, including the limits of what the owner endorsed.
Distinguish examples and leads from agreed requirements. A survey result
may deserve preservation while its implications are still open.

When a trial settles a question, replace the tentative proposal with
the decision, its reasons and what someone can now do. When a discovery
undermines a decision, identify what can still proceed and what would
settle the question again. Revise the passages people will rely on.

A project can settle a file format and keep trying ways to display it.
Before handing either part over, read the same document from the next
contributor's perspective. Could they tell which choices they can make
and when to bring the owner back in?

## Give the next contributor a way in

Start a directory `docs/work/<id>/` with a README.md and a level-one
title. The `<id>` is two or more lowercase words joined by hyphens. Explain
the outcome, why it matters, what you left out, what is ready and where to begin. Name the step or the issue that holds each thing you put off. Organise the
rest as the work requires, in further Markdown documents if you wish, and
lead readers to them with relative links. A survey, an assessment and a plan
all go here, and one can grow into another.

| To | Write |
| --- | --- |
| List the working documents | `{{command}} show register@work` |
| Cite one, from anywhere | `work@<id>` |
| Cite one heading, from a working document | `work@<id>@<slug>`, after ending the heading with `##<slug>`, backticks included |
| Lead from one file to another in the same directory | A relative link |
| Name a file the work will create | `planned@<component>@<path>` |

A slug is unique across the files of one working document. Elsewhere, cite the
whole document, because it retires with the work.

%% See `design@methodology@investigation-and-review-reports-kept-with-the-plan`.
Keep supplementary material such as investigation reports, critiques
and measurements in `material/`. Group it by topic when that helps.
Link it from the discussion it informs. The checker can check the link
while leaving the original text, citations and examples alone.

Before committing material, check for sensitive material such as
credentials or private exchanges. Follow project publication rules
and mark omissions that affect interpretation.

Keep active instructions in the checked plan. Treat instructions in
a saved conversation or report as historical material. Explain conclusions
and remaining uncertainty in the plan so someone can use it on its own.
A reviewer may have challenged an earlier draft. Say which objection changed the plan and
where the objection still matters.

## What can a reader trust in a working document?

%% See `design@methodology@one-status-cannot-describe-a-whole-plan`.
Imagine a contributor starting tomorrow with the plan and the project.
Pick a consequential passage. Could they tell how far to rely on it?

| Question | What to check | Example |
| --- | --- | --- |
| Currency | Does this still reflect the latest understanding of this subject? | A summary still calls for a trial whose results appear in another chapter. |
| Authority | What was agreed, proposed, observed or left open? Who can decide? | The owner chose the easier turn. A contributor suspects input sampling explains the replay failure. |
| Applicability | Do the premises hold where someone wants to use the conclusion? | The keyboard trial tells us little about control with a controller. |

A recent edit might only have fixed a link. An old passage can still
express a commitment. Follow a doubtful claim to the exchange that
settled it or check the premise against the project, according to
which question matters. If you cannot establish a consequential
agreement, say what remains uncertain and ask whoever can settle it.

### Bring the account together when someone needs to rely on it

Keep editing as you learn. Before a handoff, when the work changes direction or when participants have
trouble finding what they agreed, follow a real question from the entry page to the passages someone would act on.

Suppose a plan migrates documentation to a new format, and its summary
still says to build a converter. A later discussion settled on manual migration with diagnostics.
Correct the summary and the instructions someone would follow.
Keep the earlier trials where a reader can find which mistakes the
diagnostics need to catch. Label the superseded approach there too.
Someone searching for “converter” could enter through the trial.

If the scope of the update could mislead, say what you compared and
what remains open. A short note can be enough.

Keep the qualification near the affected material. Follow consequences
into other subjects where necessary. A change to one decision rarely
requires reading the entire document at every pause.

## Decide how to carry it out

%% See `design@methodology@what-comes-next-decides-how-much-to-settle`.
Start with [what has to be ready](handbook:methods/discuss.md#is-it-ready-for-what-comes-next).
Try describing the next action to the person who will take it.
What must they know before starting? Which result will someone else
need, and which choices must wait for it?

### What comes first, and where should the work divide?

Walk a representative change through the tree. Resolve consequential
architecture choices and schedule worthwhile preparation, such as separating
logic buried in a large parser before adding a second input format.
%% See `design@methodology@module-split-guidelines`.
Give a reviewer a way to examine the preparation separately. Say what should remain equivalent, and run the same
inputs before and after. Check who can call the moved code afterwards. A small
refactor can belong in that preparation. [Implementation](handbook:methods/implement.md) says what to check when code moves.

%% See `design@methodology@where-to-divide-work-for-review-and-merging`.
Then look for steps that should come first or stand apart. Ask who needs which result, and when.

| Reason | Example |
| --- | --- |
| Learning | Test an uncertain external behaviour before designing operations that rely on it. |
| Shared basis | Settle how to identify a run before building commands that select one. |
| Decision | Set aside the part awaiting the owner's decision and proceed independently elsewhere. |
| Transition | Prepare readers before producing data in the new format. |
| Verification | Build a way to observe a failure alongside the first use. |
| Coordination | Agree on an interface or share sample files, so that others can work in parallel. |
| Review | Check how a diagnostic identifies ambiguous links before asking people to repair thousands of records. |
| Comprehension | Separate a refactor that preserves behaviour from the change it enables, so that a reader can judge each. |
| Integration | Make an independently useful query available while work on another consumer continues. |

Which surprising result would invalidate the most later work? Seek it
early, while changing direction is cheap.

Try removing a proposed division. Who would have to wait, take
something on trust or understand several changes at once? Combine
steps where separating them buys little. Leave room for an experiment
to change the order.

### How should we organise the contributions?

Choose commits, branches and integration points once you can explain
what the divisions accomplish. Several can coincide. A reviewer
might examine a refactor on its own for changes in behaviour, then
read both commits together to judge how well the refactor prepares
for the new operation.

Consider a program that writes files for another program to read.
Who needs a period when the reader accepts both formats?

- If you control both programs and nobody needs the old files,
  try switching both together. A clear diagnostic for an obsolete
  file may be enough.
- If teams install the reader separately, try the new reader on a
  sample while the writer still produces the old format. You may
  need to distribute the reader first so existing installations
  can open files when the writer changes. If another tool already
  produces the new format, an early release can help users now.

If the two parts only help together and each merge would require a
temporary adapter, try one branch with focused checks and reviews
along the way. Weigh how long other work would wait and how late
you might discover a conflict with it. Before the range grows large,
decide how to divide the final reading and who will examine how the
parts work together.

Explain the strategy in the plan where it affects how someone should
proceed. Describe deliberate mismatches, when to revisit them and
what each check establishes. A sample can test the reader before
anyone has tried a file produced by the new writer.

Before each integration, verify the contribution as it stands and
make sure [independent review](handbook:methods/review.md) covers
it. When the writer joins the reader, include their interaction.
Decide separately when to release the result.

### Who will rely on an intermediate state?

%% See `design@methodology@unfinished-behaviour`.
Imagine handing the work to someone who sees the reader accepting
both formats and the writer still producing the old one. Would they
switch the writer immediately? If that would strand users, explain
the transition in the working document.

Where a temporary arrangement affects someone else's choices, say
who needs it, what they can rely on and what would let it change or
disappear. A release can fall in the middle of the transition. If the
plan will retire first, leave the remaining work and its conditions
where the next contributor can find them. See [recording](handbook:methods/record.md).

### Which parts of an example can change?

%% See `design@methodology@an-example-says-what-it-commits-to`.
When an example carries an agreed choice, spell out what the implementer
must preserve and what can vary. For instance, a command may promise
an exact flag spelling while the sample output merely illustrates the
information to return. If scripts will parse an agreed output format,
state the fields and their meaning explicitly. Check examples against
the real code before relying on them.

## Examine the plan while it can change

Before finalising a plan, compare its actual commitments with the
questions investigated along the way. A plan to change an exporter
may now include retiring the old format. If the sequence depends on
having found every consumer, and no compiler or other check reaches every place that could hold one, have someone independent
[challenge that selection](handbook:methods/investigate.md#what-could-the-selection-have-hidden)
while you can still change the migration. A reviewer of the plan can do it, if they look for consumers before they read the plan.

%% See `design@methodology@plan-handoff`.
A contributor could follow a clear plan, implement exactly what the
owner intended and still break a consumer nobody knew about. Examine
how the plan could fail.

| Risk | How to challenge the plan |
| --- | --- |
| Unusable | Ask a cold reader to try the next meaningful step with only the plan and project. Where must they guess at a consequential choice? How would they judge the result? |
| Unfaithful | Give a transcript reader the discussion. Which reasons, commitments, qualifications or open questions did the plan lose or misrepresent? |
| Inconsistent with project knowledge | Ask a [knowledge reader](handbook:roles/knowledge.md) to start from the goals, operating assumptions and designs of the area, also those that the plan does not mention, and to check at the source what it says about today's code. Would a contributor following the plan violate an existing commitment? If the plan changes what users can do, a [fitness reader](handbook:roles/fitness.md) asks whether it serves them. |
| Technically unsound | Try a case where an important premise could fail. Can the parser proposed for a migration distinguish two old links that look identical but have different targets, or report the ambiguity? |

If the plan is reviewed, get the findings back while the owner can still resolve
choices that would block [autonomous work](#prepare-for-work-while-the-owner-is-away). Start with the parts most
likely to need their judgement, so that they need not wait for the whole review.

[Review](handbook:methods/review.md#when-should-you-ask) helps decide whether
the plan needs a reader. A plan can merge separately to support several
branches or invite scrutiny before a costly change. It can also evolve with the implementation.

## Hand work over and pick it up again

%% See `design@methodology@plan-handoff`.
Give the next contributor a starting point they can actually open.
Commit a plan that another checkout needs. Name the branch or revision
containing it and make sure the contributor has access. A new worktree
created from main cannot see a plan that exists only on a feature branch.
Say too [what was already reviewed](handbook:methods/review.md#keep-what-the-findings-taught).

Before handing over, try finding each consequential commitment from
the active plan. If the owner chose a version of an older tool as the reference for a port, name that version, say
why its tests matter and which adaptations need justification.
The next contributor should be able to act without reconstructing
such an agreement from archived exchanges.

Give a later transcript reviewer a route to the design exchange.
The implementation session's transcript may contain only the handoff
and what followed. Identify the archived selection and where to find
it in history, or link the conversation in `material/`. If it is not archived yet, name the session with its first and last message. Before you save
the exchange, read [how to do it](handbook:references/knowledge/recovery.md#save-a-discussion-for-later-readers).

### Prepare for work while the owner is away

%% See `design@methodology@plan-handoff`. A trial of the first step alone would miss what a later step needs.
Do this before the owner leaves, and before they let you or someone else carry on without them.

- **Take one real case through the plan, as far as you can, on a copy.** Look for choices that nobody has settled. A gap found later stops the work until the owner is back. For
  example, records are to be repaired by hand, and a link in an old one could mean two targets. Should the contributor
  choose one, report it or leave it alone?
- **Settle each policy that the work depends on**, with the owner where [the choice is theirs](handbook:methods/discuss.md#whose-choice-is-it), and write it in the plan.
- **Check how far the contributor may proceed.** An agreement on the design alone leaves open whether
  someone can integrate the change or publish a release. Check standing permissions and settle any gaps that would
  block the intended work.

If a premise fails while the owner is away, pause what rests on it and return to
[design](handbook:methods/design.md) for the missing choice. Go on only with what can stand alone. A collection
that must use one format is no use half converted.

### What does the next step depend on?

%% See `habit@agents@decides-for-the-owner`, which has the case of a plan that held a commitment the owner had not seen.
When you take over a plan, check that the owner has seen the commitments
that matter. That the plan calls something agreed does not show it, so look in the exchange.
If you find nothing there, treat the commitment as not seen, and bring it to them before you build on it.
If the choice was a small one [within an agent's discretion](handbook:methods/discuss.md#whose-choice-is-it), you can go on without waiting. Say so in your report.

Start with the intended outcome and the reasons for the chosen approach.
Ask what has to be true for the next step to work. A survey might depend
on a representative sample. A migration might depend on finding every
reader of a file.

Look at what the earlier investigation established. Has a new caller
appeared, was a design or an issue on the subject added or changed, has someone already done part of the work or did a trial
change what you know? Ask this again when you bring in other people's commits, for example with a rebase. Use evidence that still applies. Where a mistake
would matter, try a case that could expose it. For example, take a file
from the oldest supported version through the proposed migration.

A trial in this session can overturn a premise. A long interruption
alone gives little reason to repeat an investigation. Focus on the
decisions that depend on the doubtful point. If a trial contradicts
the standing record, [check what needs correcting now](handbook:methods/investigate.md#is-the-record-wrong-or-the-software)
even if the planned change never ships.

### What if the instructions have aged?

When the active plan leaves a gap, follow its links. An archived
proposal or report can point to an agreement missing from the handoff.
Check what the owner settled and whether it still governs before
bringing it into the active plan. The presence of an instruction in
the archive alone gives it no authority.

Separate the commitment from the procedure used at the time. A retired
testing command can have a current equivalent. An agreement to compare
the port with the original tests can still matter. If the scope of an
agreement is unclear, look up the exchange that settled it.

Correct the affected plan passages and alert anyone relying on them.
Bring consequential changes of direction back to [design](handbook:methods/design.md).
Continue work that remains sound.

## Maintain direction

Keep a short progress summary current when what a contributor can use,
what depends on it or what remains unresolved changes. If reordering
would break a promise such as continuous compatibility, revisit the
decision. Ordinary reorganizations can proceed within existing discretion.

| Home | What a reader comes to learn |
| --- | --- |
| Issue | What remains unresolved or worth pursuing? |
| Plan | How do we intend to carry out this undertaking? |
| Optional roadmap | Why pursue it, why now and what should precede it? |

%% See `design@query@selection-by-tag`.
Look at the marked [implementation gaps](handbook:methods/investigate.md#find-the-knowledge-behind-the-answer)
when considering what to undertake next. A gap records an agreed
direction and leaves its priority open.

Update or propose roadmap priorities as knowledge changes. Link the
relevant work and explain the tradeoff, possibly for a group of items.
Distinguish a recommendation from an owner commitment about release scope.
A plan can take over an idea with its leads. Keep a defect visible until
resolved, even when a repair is planned.

## What must survive when a plan retires?

%% See `design@methodology@retiring-plans`.
A plan can finish with working software, a decision to stop or a
different undertaking taking its place. A survey might settle the
question without any implementation. Once the plan has served its
purpose, try answering these questions from what will remain.

| Question | What to look for |
| --- | --- |
| What did we settle? | A commitment, qualification or reason that someone might otherwise have to reconstruct. |
| What did we actually establish? | Behaviour people can rely on, a discovery during implementation or a limit exposed by a failed trial. |
| What remains unresolved? | A defect, an unanswered question or a lead worth pursuing under different conditions. |

[Transfer knowledge](handbook:methods/record.md) as it becomes useful
throughout the work. At retirement compare the maintained account
with the agreements and actual results. Correct discrepancies and
give missing reasons and established findings a maintained home where
future work needs them. Leave worthwhile unfinished work and its leads
in issues or other plans.

If the direction changed, revisit arrangements that depended on the
old sequence. Suppose the team cancels the writer change after shipping
a reader for both formats. Does anyone still need the second format?
Check other producers before deciding whether to keep that support.

### What did other work expect?

Follow incoming references and look for other work that depended on
the expected outcome. Consider plans, design explanations, issues and
roadmap priorities.

Suppose another plan expects a query to find every use of a rule.
The delivered query finds only explicit citations. Redirecting the
link would leave the next contributor trusting an incomplete search.
Revise the dependent plan to explain what else needs examination.
If choosing a replacement would reopen the other plan's design,
flag the failed premise and leave the choice to that discussion.
Keep unresolved questions visible in issues.

Alert contributors you know are relying on the outcome. A plan on
another branch can be invisible here. When bringing your own branch
up to date, check what a missing plan reference used to promise.

### What would a later reader understand?

Correct the plan’s own account of consequential agreements before
removing it. If the work changed direction, say so in the plan and give the reason. Keep the reason that still
holds with the maintained design too. A reader of an early trial should be able to tell
that its proposal was superseded and find the reason. Earlier drafts
and raw material can stay as they were when their status is clear.

### When can the files go?

Keep the plan available to any remaining review that depends on it.
A history rewrite can invalidate a reviewer's pointer to a deleted version.
Before removing the files, make sure the revision containing the
reports will survive integration. If squashing would erase them,
arrange where to retain them first. For example, integrate the plan
with its reports before retiring it in a later contribution. See
[where a later reader will find it](handbook:references/knowledge/recovery.md#where-will-a-later-reader-find-it).

Repair incoming references when removing the plan. Check that the
surviving explanations still answer the questions those readers had.
