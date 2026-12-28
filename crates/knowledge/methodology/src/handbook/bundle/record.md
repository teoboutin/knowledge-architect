# Preserve knowledge as it emerges

%% See `design@methodology@recognise-valuable-knowledge`, `design@methodology@grounds-for-a-choice`,
%% `design@knowledge@design-ahead-of-implementation` and `design@methodology@maintaining-affected-knowledge`.
%% Asking which side is right matters, since either can be, per `habit@agents@trusts-an-outdated-instruction`.
%% Each line links to what says how to do it, per `design@methodology@methods-gathered-by-subject`.
## Essential responsibilities

%% See `design@methodology@configured-workflow`.
{{fragment:mandatory}}

1. **Preserve [what future contributors will need](#what-deserves-a-place-in-the-record).** As you work, look
   for problems, constraints and reasoning someone could miss or have
   to establish again. Keep the explanation [where a reader facing that
   question can find it](#where-does-it-belong).
2. **Represent what you know faithfully.** Distinguish [observations
   from inferences](#preserve-an-investigation-someone-else-can-build-on) and state the limits of each claim. Preserve the
   [reasons that actually informed a choice](#what-did-the-owner-contribute-to-this-choice). If you [cannot establish
   them](handbook:references/knowledge/recovery.md#decide-what-to-do-with-each-argument), say what remains uncertain.
3. **Keep the current account accurate, and [explain why it is this way now](#explain-why-it-is-this-way-now).** Tell what
   changed in the commit message. Separate intended changes from
   what the project does today. When the record and the implementation
   [disagree](#what-changed-when-you-made-the-discovery), investigate which needs correction. Make unresolved
   discrepancies visible.
4. **Mark a design that knowingly [runs ahead of the software](#when-the-design-runs-ahead-of-the-software).** Say what
   a caller can rely on today and what remains, even when nothing is built
   yet. End that section's heading with `tag:implementation-gap`.
5. **Check [what depends on an edit](#what-depends-on-the-passage-you-are-editing).** Before changing or removing an
   account, identify what readers and implementations rely on it for.
   Revisit affected conclusions and repair misleading uses, even when
   every citation still resolves. A tool that updates links can leave
   the arguments around them unchanged.

If you change documentation, a changelog included, see also [what to check](#when-the-change-is-documentation).

## What deserves a place in the record?

Imagine the next person changing this part of the project. What
could they break or have to rediscover if they had only the result?
Would they even suspect that they needed to check? Use
[investigation](handbook:methods/investigate.md) to distinguish what
you noticed from what you established. Use [design](handbook:methods/design.md)
to explore what would still matter if the solution changed.

The answer depends on the use. A routine search command might add little. Unusual
flags needed to reproduce a measurement can be essential.

A test may explain the behaviour it protects while leaving the reason obscure.
A short explanation beside it may be enough. If the reason itself answers
a question callers will need to revisit, give them an account they can
find and challenge. Consider where an explanation might drift, hide something
important or make an incidental choice look binding.

%% See `design@knowledge@preserving-understanding` and `habit@agents@updates-a-useless-statement`. Keep the warning about
%% reading the code. Without it the question turns into the old test of
%% what a reader could derive.
### What will a reader learn from this statement?

Ask this when you write a statement and again when you find one that is out
of date or tells how things used to be, whether it stands in the record, in a
method or in a comment in the code. What could someone reading the project
today miss, misunderstand or have to work out again without it?

It is easy to correct the facts of an old sentence and never ask. The sentence
is then true again and may still teach nothing. Ask as if you were writing it
now. You may keep it, say what matters instead, or remove it.

| Statement | What a reader learns |
| --- | --- |
| "This function used to read the whole file." | Nothing yet. Find out why it changed. If the reason is worth knowing, write "Reading the whole file runs out of memory on long histories, as it did here with 40,000 commits." Otherwise remove the sentence. |
| "The previous parser is in v0.12, if you need the old format." | Where to find something they may need. Keep it while someone could. |
| "The second check reads what the first one wrote, so keep them in this order." | Something the code shows to whoever traces it. Keep it. The next editor may swap them without tracing anything. |
| "The suite has 1,858 tests." | A number that changes every week. If the length of a run is what matters, write "The whole suite takes minutes, so run the test you need first." |

That a reader could work something out from the code is no reason to leave it
out or to remove it. They may draw another conclusion from the same lines, or
never think to ask, and working it out again costs effort. You have just done
the work, so everything in it looks obvious to you.

For a sentence or a comment, the commit that wrote it usually shows what it was
for. That is enough of a search. If you still cannot tell, keep what could help someone
and say what is uncertain. Before you remove or rewrite a whole explanation that you
cannot account for, read [how to recover its reason](handbook:references/knowledge/recovery.md).

%% See `design@knowledge@explain-the-present-state` and `habit@agents@tells-the-change`. Agents tell the change without noticing. So keep the order to
%% reread, the pairs in the table and the words to look for, even if they look obvious.
## Explain why it is this way now

Someone opens the record to learn why the project is as it is, and what would go wrong if they changed it. They never saw how it was before.
You have just changed it, so your first draft will probably tell the change. "We moved the size check from the reader to the importer" says why today differs
from last week, and nobody will ask that. Such accounts also pile up, and the reason that holds today gets harder to find among them.

**Ask of each passage: would it still be worth writing if the project had reached the same state by another route?** If not, leave it out, and tell it in the commit
message, whose reader has the diff. This holds for designs, guides, instructions and comments. Findings, issues and plans may [tell more of the past](#when-you-change-an-explanation-that-exists).

1. Put the diff aside. Name the question that a newcomer would ask about the present state, and answer it.
2. Add what you learned on the way and they would otherwise learn again, such as a failure, a measurement or an attractive alternative. Say what it means for
   the present choice.
3. Before you commit, read each passage that you wrote or changed as someone who never saw the earlier version. Rewrite what makes sense only with it.

| A draft that tells the change | What the next reader needs |
| --- | --- |
| "We moved the size check from the reader to the importer, because the archive needs larger files." | "The importer checks the size. The reader accepts any size, because the archive holds larger files." |
| "We used to refuse an unfinished import. Nobody could then use that directory again, so we now clear it." | "An unfinished import is cleared and not refused. Refusing it looks safer, but nobody could then use that directory again." |
| "The option to skip the checksum was removed." | "No option skips the checksum. A damaged file would be imported without a sign." Write this if someone is likely to propose the option, and otherwise nothing. |
| "Three examples were removed from this page, and a fourth was shortened." | Nothing. The diff shows it. |
| "Since March the exporter also writes the unit." | "The exporter writes the unit." If files without one are still around, add how to recognise them and what to do. |

### Keep what you learned on the way

Leave out the change, and keep the experience. A mistake that someone could repeat is worth as much after the code that made it is gone.

- **Write the lesson in the present, and say if it really happened.** "Reading the whole file runs out of memory on long histories, as it did here with 40,000 commits." You saw it, so you will
  not notice that the first half alone reads like a guess. Keep the condition too. "Nobody called, while the page only suggested it" teaches something else than "Nobody called".
- **Tell the event where its circumstances decide how far to trust it**, such as a trial on four files or a measurement on one machine. Give the date and the conditions.
- **How firmly a choice stands belongs to the present.** Keep what nobody compared, what is still a guess and what [the owner picked or required](#what-did-the-owner-contribute-to-this-choice).
- **Something you removed is an alternative.** Say why it is not there if someone is likely to bring it back.
- **An older state that a reader can still meet belongs to the present**, such as files written by an earlier version.

Avoid the past tense. It is not forbidden, but it is rarely a good sign. When you find it in your draft, or words such as "used to", "now", "no longer" and "since then", ask the
question again. A dated measurement passes. Changing the tense of a sentence that tells a change does not help it.

### When you change an explanation that exists

Rewrite it so that it reads as if written today. Do not append what changed, since the reader would have to work out what still holds.
If the entry whose explanation you change already tells earlier changes, repair that too, and [keep its lessons and conditions](#what-depends-on-the-passage-you-are-editing). You need
not look for others. If a repair would outgrow your task, [open an issue](#track-unfinished-work).

| Text | What it may tell of the past |
| --- | --- |
| Design, goals, principles, assumptions, guides, instructions and comments in any source | What still teaches something about the present state |
| Grounding | What was observed, when and under which conditions. If a finding was wrong, correct it, and do not add the correction below. |
| Issue | What has been tried, as far as it helps whoever takes it up |
| Commit message, changelog, working document, saved discussion | What changed, and why |

%% See `design@knowledge@kinds-of-account`.
## Where does it belong?

Ask what kind of claim the reader will encounter, what the existing material already explains
and what would lead a newcomer to it. One finding can serve several purposes.

| What you have | Where it goes |
| --- | --- |
| A guess, an open question or an explanation you are still working on | A [working document](handbook:methods/plan.md), which can also coordinate a trial. Mark what is settled before someone acts on it. |
| A proposal still under discussion | The plan |
| A tentative lead | The working document, or an observation issue if nobody will follow it up now. Say where it came from, such as an experiment and its revision. |
| A problem, a question or a possible improvement that nobody takes up now | An [issue](#track-unfinished-work) |
| Something the owner told you | See [the table for it](#what-did-the-owner-tell-you-that-the-next-agent-would-have-to-ask) |
| Something the owner requires of the whole project | A goal, in words [they confirm](#record-what-the-owner-told-you). It binds because the owner requires it. |
| Reasoning that transfers to other choices | A principle. If it is settled and already guides work, explain its basis, scope, application and limits now. |
| A condition we rely on | An assumption, explained in the same way |
| Something observed, reported or inferred that others may need | [Grounding](#preserve-an-investigation-someone-else-can-build-on), with its sources and conditions. If an investigation establishes more than you needed, preserve what is costly and reusable there too. |
| A problem and the choices behind our answer to it | A [design subject](#explain-an-engineering-problem-and-its-resolution) |
| A change that the project agreed on and the software does not follow yet | The design, now. [Mark the difference](#when-the-design-runs-ahead-of-the-software). |
| A record that conflicts with reality, while you cannot tell which side needs correction | An [issue](#track-unfinished-work) that exposes the discrepancy. If you can tell, [correct it](#what-changed-when-you-made-the-discovery). |
| An implementation detail that matters only at its use | A comment there for a surprising mechanism, or the API documentation for a caller's obligation |
| An exchange in which a choice arose, if it is worth keeping | [Historical material](#keep-the-circumstances-of-a-decision), with enough context to interpret it |
| Knowledge that people would read and maintain without the software, such as the equations of a method or the rules of a game | Perhaps a [collection of its own](handbook:references/handbook.md#would-readers-use-this-knowledge-as-a-collection-of-its-own) |

These are examples. Before you propose a goal, a principle or an operating assumption, or change what one requires, read
[what kind of knowledge it is](handbook:references/foundations.md#what-kind-of-knowledge-emerged) and [how far its wording reaches](handbook:references/foundations.md#how-far-does-the-wording-reach), and for a change
[what the earlier wording protected](handbook:references/foundations.md#what-did-the-earlier-wording-protect). They say how
to challenge each kind of claim and when to ask the owner.

Maintain what guides future work with the project, and state the grounds and
qualifications a reader needs today. That includes standing instructions and
contracts. Autonomous harness memory can keep directing work toward an
API long after it disappeared.

A reproducible observation can go straight into the maintained record
even if there is no plan. If a detail is lost during a long session, `{{command}} transcript search`
can find where it came up. Return to the original observation before
relying on it.

When moving an explanation into the record, keep its attribution
and uncertainty intact. If the owner reported a failure and you
suspect a cause, distinguish their account from your explanation.
If the original reason for a choice is unknown, say so. Explain
separately any grounds for keeping it today.

### Which area and component should hold this explanation?

%% See `design@methodology@recognising-design-areas`.
Imagine someone revisiting the problem without knowing which code
implements the solution. What would they look for? Compare the nearby
subjects. If those readers need a distinct starting point, for several
related questions or for one that fits no existing area, introduce a design area in its own document
and describe its purpose in the [design map](#organise-subjects-for-readers). Split an area into subareas when
readers need several distinct routes into it.

%% See `habit@agents@extends-the-file-at-hand` and `design@methodology@what-a-method-keeps`. Keep this beside the choice of an area, and keep the recipe here so that a new area stays easy.
Before you add to a file, compare what you add with its title and opening. Do they announce it?
Agents tend to extend the file they have open, even with something that hardly belongs there, and
someone who looks for it later will not open that file. Look for an area that does announce it.
If there is none, start one. A new area can begin with a single subject and takes two small steps.
For comparisons between runs, write docs/design/comparing.md in the component, with a title, an
introduction and the subject. Then add a line to the list in docs/design/README.md.

```markdown
- `design-area@<component>@comparing` covers comparisons between runs.
```

Choose the register by asking who remains responsible for the problem
if the implementation moves. A concern specific to one component can
live there. A shared concern may belong with a common parent or the
project as a whole. For example, keep a project's interpretation of
measurement uncertainty together. Explain the consequence for rounding
beside the display design and point back to the interpretation.

## Record what the owner told you

%% See `design@methodology@autonomy-builds-on-recorded-answers`.
### What did the owner tell you that the next agent would have to ask?

Agents can take more decisions by themselves as a project gets older. That
does not happen on its own. It depends on whether the answers the owner
already gave can be found. Suppose an owner mentions, while discussing a file
format, that laboratories often work without a network. The next agent
considers a feature that needs one. It can decide alone only if that sentence
left the conversation.

Look back at what the owner said, including remarks made in passing. Ask which
of them would help with a question that has not come up yet. Keep each of those where an
agent will look before making that kind of choice. Leave out what would teach a reader
nothing, since a recorded remark looks important to whoever reads it later.

| What the owner told you | Example | Where it helps |
| --- | --- | --- |
| What they want | "A reading must never disappear silently." | A goal, in words the owner confirms |
| What they do not support | "We don't serve hospitals." | The account of the project's scope, or an assumption if designs rely on it. Say whether they refuse it or only promise nothing. |
| Who uses the project, how, and what can be taken for granted | "Laboratories often work without a network." | An assumption, in the design that relies on it |
| How to weigh one thing against another | "I'd rather lose speed than a reading." | A principle, or a goal if it binds |
| What happens in the world outside | "The instrument was recalibrated in May." | Grounding, with who said it and when |
| What to do in this one case | "Keep the old name here." | The design of that case |

%% See `habit@agents@magnifies-the-incidental`. Keep both halves. Remarks in passing are worth recording, and generalising them is the fault.
- Keep the question with the answer, and any condition the owner attached. Give it
  the reach the owner gave it. "Laboratories often work without a network" holds beyond the file format
  you were discussing. An answer about one export says little
  about the others.
- Quote the owner where the exact words matter. If they gave no reason, do
  not supply one.
- If you cannot tell how far an answer reaches, ask while the owner is there.
  "Is that true of every laboratory?" costs little now.

%% See `design@methodology@grounds-for-a-choice`.
### What did the owner contribute to this choice?

%% See `habit@agents@drops-the-owners-hedges`.
Check what you attribute to them against the question and the reply
together. Stay as unsure as they were. "I think" and "likely" belong in the account, unless something
has settled the matter since. "I think we should release first" can also be a polite request. If you cannot tell,
and it matters, ask. Keep any condition they attached to their agreement, as a condition on the
design. It can still matter when a different solution would also satisfy it.

%% See `design@methodology@designs-rest-on-argument` and `habit@agents@overweights-the-owner`.
Record what the owner [told you](#what-did-the-owner-tell-you-that-the-next-agent-would-have-to-ask).
Leave out that they agreed, whatever words they used. It
belongs in the commit message or the plan. In a design it looks like a
reason, and a later contributor may think they need permission to improve the solution.

%% Keep the row on what the owner refuses or allows. A session once removed about a dozen such sentences as agreements, per `design@knowledge@preserving-understanding`.
Take the owner out of the sentence and read what is left.

| Sentence | What is left | What to write |
| --- | --- | --- |
| "We skip empty files, which the importer writes when it is interrupted. The owner agreed." | A reason | The same without the last sentence. |
| "The owner agreed that nothing else needs checking." | Nothing | Look for the reason. If you find none, "We check nothing else, and do not know why." Write that nobody weighed it only if you know that. Never make one up. |
| "The owner reports that laboratories work offline." | A fact only they could supply | Keep it as their report. It can turn out wrong or change. |
| "The owner preferred the shorter name. Both would do." | Two ways that would do | Keep it as their pick, with what was weighed. It stands until something new separates the ways. |
| "The owner requires that no reading is lost." | A requirement, and it binds | Propose a goal, and cite it. If it is too narrow for one, or they decline, keep it here as theirs, with its scope. |
| "The owner does not want old exports deleted." | A refusal or a prohibition. A permission that still holds, such as to merge without asking, is of the same kind. | Keep it as theirs, with what it covers. It is no agreement, and it holds until they lift it. If every contributor has to know, put it in the project's instructions. |
| "The owner decides when we publish." | Who decides | Keep it, with what it covers. If every contributor has to know, put it in the project's instructions. |

An argument the owner brought is written like any other. Name them for it only
if a reader would need to know where it came from.

%% See `design@knowledge@design-subjects` and `design@methodology@explaining-design`.
## Explain an engineering problem and its resolution

A **design subject** is an explanation a reader can find and cite
as a whole. Someone encountering a difficulty may have no idea which
solution to look for. Help them recognise the subject from its title
and opening.

Aim for a reader who can explain the problem or opportunity, how
the solution addresses it, why it fits and what could change that
judgement. Leave genuine gaps in the evidence visible.

### What would help a reader understand the design?

Try explaining the design to someone about to change it. Where would
they have to guess? Use whichever questions help fill those gaps.

| Concept | Question it answers |
| --- | --- |
| Engineering problem | What difficulty, need or opportunity calls for a solution? |
| Context | Under which circumstances does it matter, and to whom? |
| Manifestation | How might someone encounter or recognise it? |
| Mechanism | What explains how it arises? |
| Consequences | Why does it matter enough to address? |
| Resolution | How does the design address it? |
| Reasoning | Why favour this response over others? Which costs or compromises did we accept? |
| Limits | What remains unresolved or uncertain? Which conditions could change the answer? |

A symptom can have several causes. Follow the mechanisms far enough
to explain the choices a reader might question. Distinguish what you
observed from what you suspect. A useful explanation can leave the
root cause open.

### Where should the explanation begin?

Choose an opening that gives the reader a reason to follow the rest.
The questions above supply material. They prescribe neither fields
nor a reading order.

| Starting point | When it helps | Possible opening |
| --- | --- | --- |
| Concrete failure | The difficulty is surprising. | Retrying a failed checkout can hide the original error. |
| Desired capability | Readers need to imagine a new use. | An experimenter wants to compare two runs on one time axis. |
| Conflict | Two desirable properties compete. | Keeping failed imports helps diagnosis but can expose incomplete results to readers. |
| Distinction | Similar cases call for different treatment. | A checkout that nobody has used and a checkout someone has released can both look idle. |
| Common question | Several choices make sense together. | Which tree should a pre-commit check examine? |
| Principle or observation | The reasoning transfers to several situations. | A successful build tells us little about which inputs it used unless we can identify them. |

Give every design subject at least one internal heading. Start sections
at level three. Choose the wording and order to suit the explanation.

Read the title and internal headings alone. Can a reader anticipate
the answer well enough to choose what to read? If a title suggests
a broader promise than the text supports, narrow it. “Failure can
follow registration” gives more of a lead than “Cause”. A simple
“Limits” can work well when the title already tells the reader whose
limits to expect.

If a new solution could hide an old failure or several choices
seem inconsistent, see [two worked design explanations](handbook:references/knowledge/design-examples.md).
They show how to recover the problem behind a precaution and how
one example can explain why similar operations need different rules.

%% See `design@methodology@explaining-design`. Without this, writers could invent a defect to justify a new capability.
A new capability needs no failure to justify it. Try walking through an ordinary use. Give the
reader a case that distinguishes two plausible interpretations of
success.

If the project has no design subject yet, read
[a first design subject](handbook:references/knowledge/design-examples.md#a-first-design-subject) before you write one. It shows
the area, the headings and the identifier.

%% See `design@methodology@what-a-method-keeps`. The second half guards against a bad precedent, per `design@methodology@instruction-admission`.
In a project that has entries already, open two before you write your first of a kind in this session. Those you have read for the work count. Take one from another file if you can. `{{command}} list` finds them, for example
`{{command}} list grounding`. Take their form, and judge their reasoning by this method, since older entries can have faults.

### Keep the reasoning with the choice

Explain an attractive alternative likely to come up again alongside
the choice it helps explain. Use an ordinary heading. Someone reconsidering
the choice will open its subject. Make its status clear to someone arriving
through search. If several choices draw on that comparison, point
to where it is argued and explain its consequence for each. Give the
comparison its own subject when it answers an independently useful
question.

A deliberate absence can deserve its own subject. If a silent
failure would undermine an important premise, explain the observation
that should prompt reconsideration there. Build a check or open an issue
if specific follow-up is worthwhile.

%% See `design@knowledge@design-ahead-of-implementation`.
### When the design runs ahead of the software

Suppose the team agrees that every import must reject a file with
a missing calibration. The command does. The older batch import still
accepts one and uses a default. Someone writing a third importer needs
the agreement. Someone reading batch results needs to know about the default.

```markdown
### Refuse a file without its calibration

A default would give plausible values with the wrong scale.

#### Batch import still uses a default `tag:implementation-gap`

The command refuses such a file. Batch import accepts it and applies
the factory calibration. Until that changes, check its inputs first.
```

Name the limitation in the title, since readers can meet it in
a list. The mark promises no work. Open an issue or a plan if someone
intends to do it or there is more to say about the repair.

| Situation | What to do |
| --- | --- |
| The software already had to behave this way and fails | [Investigate a defect](#track-unfinished-work). Agreeing on a repair does not make it a deliberate gap. |
| A new rule leaves earlier work acceptable | State the scope of the rule. The earlier work has no gap. |
| Part of the work lands | Narrow the passage to what remains. Check what other readers were told. |
| All of it lands | Remove the mark and update the account. Keep any reasoning or declarations that still apply. |
| The project changes its mind | Reconsider the design and the arguments that rely on it before removing the mark. |

To limit a principle or an assumption, put the marked heading inside
its section. Readers who open the declaration alone then see it.
A missing mark cannot show that everything is built.

%% See `design@methodology@reuse-investigations`.
## Preserve an investigation someone else can build on

Someone may need a finding long after the proposal that prompted
the investigation has been dropped. Give it a grounding account a
reader can find independently when that would save significant work
or help them recognise a consequential fact. A short observation
needed to understand one argument can stay with that argument.

%% Few writers open the reference, per `grounding@methodology@links-to-references`, so what every finding needs stays here.
Say what you examined, with its source or revision, how and under which conditions you did, what you found and what remains open.
Keep what you observed apart from what you conclude from it.
Keep the circumstances that could change the conclusion with the
finding. For example, an instrument might report gaps differently in
a live export and an archive. Someone combining both needs to know
which one you tested.

When marking an applicability section with `tag:applicability`, name the condition in its
title. Someone opening an argument that relies on the finding may
see only that title before deciding whether to read the evidence.

Read [Preserve evidence](handbook:references/knowledge/grounding.md) before you write a grounding subject or change what one claims.
It has the questions that a later reader will bring to your finding, and shows how
they come to see the conditions that limit its reuse.

## Organise subjects for readers

A **register** collects records of one kind. A component's design
register starts at docs/design/README.md, the **design map**. Each
**area** can be a file of subjects or a directory of smaller areas.
Grounding and [custom subject registers](handbook:references/handbook.md#would-readers-use-this-knowledge-as-a-collection-of-its-own) use this organisation too.

| Within a design area file | What belongs there |
| --- | --- |
| Level one | Area title and any shared introduction |
| Level two | Each subject title ends in `subject:<id>`. Its identity stays the same when moved within the component. |
| Level three | Start sections within the explanation. To declare a project-wide principle or assumption, end the section title with `principle:<id>` or `assumption:<id>`. |
| Deeper headings | Organise a section. A declaration includes its subsections. |

In a design subject, a heading can end in `tag:warning` for a sign that a premise may be failing or
`tag:implementation-gap` for agreed behaviour that is still missing.
Give each heading one marker at most. When a second one seems to fit,
give that point its own heading, nested if it qualifies the first.
List marked passages with `{{command}} show register@<component>@design --tag warning`.

In a register of your project's own explanations, a heading can end in
`tag:warning` too. Mark an implementation gap in the design subject that
applies the explanation, since the software falls short there.

A subject can cover several choices with different grounds. Explain
how the parts fit, which properties matter to preserve and why.
%% See `habit@agents@stretches-an-argument`.
When you add a case to an existing subject, reread its reasons with only that
case in mind. If they do not lead to it, write the reason it really has, or say
that you know of none.
Describing today's mechanism creates no promise to keep it.

To start a register or turn an area that has grown into a directory, read
[how the maps work](handbook:references/knowledge/organisation.md#open-a-register-or-divide-an-area) first.

When adding an area, introduce the terms and conditions
its readers need together. Try opening a subject with `{{command}} show`.
Can someone entering there understand it without reading its neighbours?

%% See `design@methodology@partition-by-argument`.
### Where should one subject end?

Examine each consequential choice on its own merits. Then consider
how someone else will use what you learnt. Several choices you debated
separately may answer one question for that reader.

| Concept | How to recognise it | How it helps organise the record |
| --- | --- | --- |
| Complete explanation | Readers can understand and question the answer, including what might change it. | Keep decisive qualifications with the answer. |
| Independently useful explanation | Someone might reasonably come looking for this answer on its own. | Give that question a subject readers can find and cite. |
| Shared context | A convention or distinction helps readers interpret the collection throughout. | An area introduction can supply it to each reader. |
| Landmark | Readers of one explanation may want to find a particular part quickly. | Give that part a descriptive internal heading. |

Try writing a sentence that sends a contributor to the proposed
subject. Read what they would receive, including the surrounding
introductions. What can they now decide? What could they get wrong
if they never open the neighbouring subjects?

If several explanations share a premise, try changing one solution.
Then try correcting the premise itself. Which other explanations
need reconsideration in each case? Cite a shared policy where it
governs a choice and explain its local effect.

For examples of deciding where to split, what to put in an introduction
and how to keep shared reasoning accurate, see
[organising subjects](handbook:references/knowledge/organisation.md).

## Track unfinished work

Use the responsible component's open issues directory. Give the file a
stable slug, a kind in frontmatter, a useful title and enough introductory
prose to judge relevance before any further heading.

```markdown
---
kind: observation
---
# Different file counts for the same commit

Two machines reported success with different counts. We have yet to
establish whether the two runs examined the same files.
```

| Kind | Why open it? |
| --- | --- |
| Defect | A known problem needs correction. Give expected and observed behaviour. |
| Observation | A finding may matter but its interpretation is uncertain. |
| Question | An answer would inform a decision. |
| Opportunity | An improvement looks promising without a commitment to pursue it. |
| Task | Intent is established and work remains. |

File an incidental observation with what you know. It can wait for
investigation. A **lead** is a promising direction to examine. A lead
in an issue, a plan example or a reviewer's suggested fix gains no
authority from appearing there. Distinguish it from the
observation, a possible explanation and the desired outcome. Preserve
ideas along the way, optionally under Leads. Say what would distinguish
explanations and what affects timing. Put detailed measurements or
reproduction notes in an optional final level-two Supplement. Keep
essential qualifications in the introduction or main account.

If a finding calls a design or promise into question, cite it in
the issue. For instance, an importer might count a field containing
only spaces as corrupt. Point to the rule for missing readings and
say whether it covers whitespace or leaves that case open. Someone
extending the rule can then discover the outstanding question even
if the code later moves.

When revisiting an issue, check what still matters. Another solution may
meet the need or the concern may have lost its purpose. Explain what
resolved it, preserve remaining leads and repair references before removal.
A planned repair alone leaves a defect open.

## Connect the account with citations

%% See `design@knowledge@citation-purpose` and `design@methodology@code-change-reads-its-record`.
### What would disappear with this citation?

Imagine approaching the work from either end. At the passage you are
writing, what would someone struggle to find without the pointer?
At the destination, who would benefit from finding this particular
use among the incoming references?

| Purpose | Question a reader might bring |
| --- | --- |
| Justification | Which promise rules out the simpler solution? |
| Explanation | Why does this operation handle an apparently ordinary input separately? |
| Discovery | Where else has this problem arisen? |
| Application | Which implementation and tests put this rule into practice? |
| Maintenance | If we close this issue, which workarounds deserve another look? |
| Scrutiny | Where can I examine the evidence and its limits? |

One useful direction can be enough. These questions overlap. Use them
to judge a connection without having to classify it.

For example, a test may be clear to anyone reading it. A citation in
its comment can still help someone revising a guarantee find the test
that would expose its loss. Conversely, someone learning a technique
can benefit from a link to a worked example even when replacing that
example would leave the technique intact.

Put a citation beside a consequential application. Someone starting
at the rule can then find that use with `{{command}} show`. A design
can illustrate its reasoning with a particular implementation. Avoid
maintaining a second inventory of callers in the design. It can look
complete long after a new caller arrives elsewhere.

%% See `habit@agents@copies-instead-of-pointing` and `design@methodology@maintaining-affected-knowledge`.
When a sentence says in passing how another part behaves, cite the entry or the code that explains it, or leave the
sentence out. Whoever changes that behaviour can then find your sentence.

Cite the particular explanation, constraint or evidence. Keep the
local reasoning a reader needs even when they can follow the link.

### How do I write and check a citation?

Use `{{command}} list` to find the component name used in citations.
For example, if it is `parser`, try
`{{command}} show register@parser@design` for the inventory of design
subjects or `{{command}} show register@parser@issue` for issues.

Copy the whole citation, including its kind and anchor. Enclose it
in backticks in Markdown or in a comment. Replace the placeholders
below with the actual names from the inventory.

```markdown
Keep missing readings distinct from malformed input because the two
counts answer different questions. See `design@<component>@<id>`.
```

A workaround can point to `issue@<component>@<id>` in the same way.
Removing the issue leaves a dangling citation that `{{command}} check`
can report. Revisit the workaround before removing the pointer.

The built-in scan covers Markdown, Rust, and the comments of TOML and YAML files, subject to exclusions.
The script of a CI step is a string to YAML. Put a citation for it in a comment above the step.
A citation in a shell script can help its reader, and `{{command}} show`
lists it last. Removing the target gives no such warning there.

For examples near code or instructions, see
[implementation](handbook:methods/implement.md) and
[authoring](handbook:methods/author.md). If a change depends on
reverse lookup finding a particular use, look up the target with
`{{command}} show` and check for the source location.

%% See `design@knowledge@direct-reliance` and `design@knowledge@grounding-subjects`.
### What does the connection mean?

As you form an argument, ask what you are taking from another
passage. A later reader might reach the same conclusion for a
different reason. Which premise, if withdrawn, would make you
reconsider? You can mark that direct reliance between subjects of
design, grounding or a register your project declares, principles and
assumptions. An issue or a goal takes an ordinary citation.

```markdown
- `relies-on` `assumption@<id>`
  A second writer could invalidate the comparison.
- `relies-on` `grounding@<component>@<id>`
```

Inside a principle or assumption the bullet speaks for that declaration.
Elsewhere it speaks for the enclosing subject. Add an explanation on
following lines indented by two spaces when readers would need one.

For any premise, try opening the argument with `{{command}} show`.
A direct declaration brings the finding and the titles of any marked
applicability sections to the reader's attention. For a design premise,
a principle or an assumption it brings the titles of its marked
implementation gaps. Would someone miss a
limit on the argument without that help? If the finding only illustrates
a point, declaring reliance could suggest a dependency that does not
exist. An ordinary citation can lead readers to the illustration.

Explain an unclear connection in prose. If A relies on B and B on C,
declare A's reliance on C when it also matters independently. Silence
leaves the question open.

## Change or retire an existing account

### What changed when you made the discovery?

Compare the finding with the scope of the existing claim. If the
software breaks a promise, the claim may be right and the software
wrong, so find that out first. If the finding
disproves that claim today, correct the record promptly and check
who relies on it. If the discrepancy is clear but the remedy is
uncertain, open an issue. The finding matters even if you abandon
the proposed work.

%% Twelve of 67 false statements were of this kind, in `grounding@knowledge@what-a-change-makes-false`.
A result can also end a status that others recorded, such as “nobody has
measured this” or “waits for the trial”. Search for these.

If the claim still holds and only the planned change would invalidate
it, keep it as the account of what callers get today. You can record
an agreed replacement beside it as an implementation gap. Otherwise
update the account alongside the change, [so that it reads as if written today](#when-you-change-an-explanation-that-exists), and ask again
[what a reader will learn from it](#what-will-a-reader-learn-from-this-statement).

%% See `design@methodology@maintaining-affected-knowledge`.
### What depends on the passage you are editing?

After the edit, read the whole file again if it is short, and otherwise the entry with its tables and headings. In code, read
the comments around the edit. A sentence you did not touch is easy to overlook.

Compare what a reader could conclude before and after the edit. A
spelling correction may leave every conclusion intact. Replacing
“the exporter always includes a timestamp” with “the exporter can
include a timestamp” changes what an importer may assume. Look for
the code that reads the field and the explanation of why it is safe
to require it. A citation to the exporter can still lead to the
right place while the importer now relies on a promise nobody makes.

%% See `habit@agents@loses-conditions-in-a-rewrite`.
When rewriting an account, put the two versions side by side and compare the explanations. Could a
reader now dismiss an alternative for a different reason, overlook
a cost or assume a stronger commitment? Restore missing qualifications
and distinguish a deliberate change of judgement from a change of wording.

Use `{{command}} show` with the old citation while it still resolves.
Start with any declared applications. Read the other references
too. Which passages draw a conclusion from what changed?
A comparison may still be useful, a workaround may
need a different explanation, and a test may now protect the wrong
behaviour. No check reads the places listed under “In places that no check reads”, so
nothing else will remind you of them. Search for the literal identifier in excluded
paths. Search by concept too, with `{{command}} search`, and for other copies of the old sentence with `{{command}} search --phrase`. Tests and other callers can rely on a
premise without citing it.

If the importer can obtain a reliable timestamp another way, its
own promise to callers may still hold. Follow a change to the next
argument while the conclusion it uses is in doubt. Once it holds,
you can stop along that route. A caller that also reads the export
directly needs separate attention.

On a change of meaning check the conclusions readers still draw, even
when identifiers survive. At completion compare the proposal with what
you learned and actually built. Run `{{command}} check` for mechanical
problems. A resolving link can still support a mistaken inference.

### What if a passage goes away or moves?

Before retiring a destination, even a whole register or component,
ask what each use still needs. If the premise survives elsewhere,
point readers there. If it disappears, reconsider the argument that
used it. Deleting a broken link alone can hide that work.

Keep a slug through a reversal while it still identifies the subject.
Reconsider it if the scope changes or it now implies a false answer.
Redirect links by purpose after a split or merger. Look into history
before losing a surprising constraint. Remove obsolete material and
expose remaining discrepancies.

### What should survive a replacement?

Imagine removing the solution. What would return? What would an
alternative still have to accomplish? Which difficulties would leave
with the old approach?

Ask separately what you learned while solving them. Preserve useful
observations as grounding, including the version and conditions under
which they held.

If the reasoning would guide other choices, try applying it in a
second situation before proposing a principle. Keep the lesson where
someone facing that question will look. Retire instructions that only
served the old approach.

%% See `design@methodology@method-occasions`.
## When the change is documentation

Try following the explanation as its reader. For an API comment,
compare the promise with the behaviour a caller can observe. For
instructions, try the example from the reader's starting directory.
Check the published result when a generator or renderer intervenes.
Run applicable project checks and verify repairs.
Before you undo a trial or part of a draft with Git, see
[how to go back](handbook:methods/implement.md#can-you-go-back-after-a-trial) without losing your other edits.

%% See `design@methodology@consumer-interface-argued-from-goals`.
For a changelog or migration note, compare with the last release.
Check earlier supported versions and any unreleased builds people
rely on. For a first release, find out what early users have. See
[Implementation](handbook:methods/implement.md) for deciding which
transitions need support.

Help a reviewer follow the change. For example, moving a chapter
in one commit and changing its advice in the next can make a change
of meaning easier to see.

A documentation edit alone can proceed without the implementation
method, even inside a source file. Follow project standards for the
files you edit. If a comment supplies command help, check how the
command displays the revised words. If you change executable behaviour,
including an assertion in a runnable documentation example, use
[Implementation](handbook:methods/implement.md).

## Keep the circumstances of a decision

Normally preserve the useful exchanges from a substantial design
discussion. Focus on questions a future investigation might ask. Which
problem prompted the change? What did the owner actually agree to?
Include enough of the question to interpret a short answer. For other
work, choose evidence when reconstructing the sequence would be valuable.

%% See `design@methodology@plan-lifetime`.
### Save the discussion while you have it

When the owner signals that a substantial discussion is ending,
save the exchange while you still have access. For autonomous work,
do this as you finish planning. When iterating together, do it before
the session ends or you retire the working document.

Read [Save a discussion](handbook:references/knowledge/recovery.md#save-a-discussion-for-later-readers) before you do. It has the
commands and says what to check before you publish the file and where to put it.

A historical exchange can explain how an idea arose. Keep findings
people routinely depend on in the maintained record, including the
reasons and limits they need to judge whether a conclusion applies.
Readers should be able to make that judgement without finding the
original report.
