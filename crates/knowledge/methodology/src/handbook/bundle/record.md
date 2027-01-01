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
   every citation still resolves. Updating links leaves
   the arguments around them unchanged.

If you change documentation, a changelog included, see also [what to check](#when-the-change-is-documentation).

## What deserves a place in the record?

Imagine the next person changing this part of the project. What
could they break or have to rediscover if they had only the result?
Would they even suspect that they needed to check? What would still matter if the solution changed?

A test may explain the behaviour it protects while leaving the reason obscure.
A short explanation beside it may be enough. If the reason itself answers
a question callers will need to revisit, give them an account they can
find and challenge. An explanation can also drift, hide something important or make an incidental choice look binding. A routine search command needs no explanation, and unusual flags without which a measurement cannot be repeated do.

%% See `design@knowledge@preserving-understanding` and `habit@agents@updates-a-useless-statement`. Keep the warning about
%% reading the code. Without it the question turns into the old test of
%% what a reader could derive.
### What will a reader learn from this statement?

Ask this when you write a statement and again when you find one that is out
of date or tells how things used to be, in the record, in a
method or in a comment in the code. What could someone reading the project
today miss, misunderstand or have to work out again without it?

It is easy to correct the facts of an old sentence and never ask. The sentence
is then true again and may still teach nothing. Ask as if you were writing it
now, and keep it, say what matters instead, or remove it.

| Statement | What a reader learns |
| --- | --- |
| "This function used to read the whole file." | Nothing yet. Find out why it changed. If the reason is worth knowing, write [the reason](#keep-what-you-learned-on-the-way), and otherwise remove the sentence. |
| "The previous parser is in v0.12, if you need the old format." | Where to find something they may need. Keep it while someone could. |
| "The second check reads what the first one wrote, so keep them in this order." | Something the code shows to whoever traces it. Keep it. The next editor may swap them without tracing anything. |
| "The suite has 1,858 tests." | A number that changes every week. If the length of a run is what matters, write "The whole suite takes minutes, so run the test you need first." |

That a reader could work something out from the code is no reason to leave it
out or to remove it. They may draw another conclusion, or
never think to ask. Having just done
the work, you find everything in it obvious.

For a sentence or a comment, look at the commit that wrote it. That is enough of a search. If you still cannot tell what it was for, keep what could help someone
and say what is uncertain. Before you remove or rewrite a whole explanation that you
cannot account for, read [how to recover its reason](handbook:references/knowledge/recovery.md).

%% See `design@knowledge@explain-the-present-state` and `habit@agents@tells-the-change`. Agents tell the change without noticing. So keep the order to
%% reread, the pairs in the table and the words to look for, even if they look obvious.
## Explain why it is this way now

Someone opens the record to learn why the project is as it is, and what would go wrong if they changed it. They never saw how it was before.
You have just changed it, so your first draft will probably tell the change. "We moved the size check from the reader to the importer" says why today differs
from last week, and nobody will ask that. Such accounts also pile up and hide the reason that holds today.

**Ask of each passage: would it still be worth writing if the project had reached the same state by another route?** If not, leave it out, and tell it in the commit
message, whose reader has the diff. This holds for designs, goals, guides, instructions and comments. Findings, issues and plans may [tell more](#when-you-change-an-explanation-that-exists).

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

Some texts may tell more of the past.

- **Grounding** says what was observed, when and under which conditions. If a finding was wrong, correct it, and do not add the correction below.
- **An issue** says what has been tried or ruled out, and whether by a trial or only by reading, as far as it helps whoever takes it up.
- **Commit messages, changelogs, working documents and saved discussions** tell what changed, and why.

%% See `design@knowledge@kinds-of-account`.
## Where does it belong?

Ask what kind of claim the reader will encounter, what the existing material already explains
and what would lead a newcomer to it. One finding can serve several purposes.

| What you have | Where it goes |
| --- | --- |
| A guess, an open question, a proposal under discussion or an explanation you are still working on | A [working document](handbook:methods/plan.md), such as a plan, which can also coordinate a trial. Mark what is settled before someone acts on it. |
| A tentative lead | The working document, or an observation issue if nobody will follow it up now. Say where it came from, such as an experiment and its revision. |
| A problem, a question or a possible improvement that nobody takes up now | An [issue](#track-unfinished-work) |
| Something the owner told you | See [the table for it](#what-did-the-owner-tell-you-that-the-next-agent-would-have-to-ask) |
| Something the owner requires of the whole project | A goal, in words [they confirm](#record-what-the-owner-told-you). It binds because the owner requires it. |
| Reasoning that transfers to other choices | A [principle](handbook:references/knowledge/principles.md), once it is settled |
| A condition that several designs rely on, or are likely to | An [assumption](handbook:references/knowledge/principles.md) |
| Something observed, reported or inferred that others may need | [Grounding](#preserve-an-investigation-someone-else-can-build-on), with its sources and conditions. If an investigation establishes more than you needed, preserve what is costly and reusable there too. |
| A problem and the choices behind our answer to it | A [design subject](#explain-an-engineering-problem-and-its-resolution) |
| A change that the project agreed on and the software does not follow yet | The design, now. [Mark the difference](#when-the-design-runs-ahead-of-the-software). |
| A record that conflicts with reality, while you cannot tell which side needs correction | An [issue](#track-unfinished-work) that exposes the discrepancy. If you can tell, [correct it](#what-changed-when-you-made-the-discovery). |
| An implementation detail that matters only at its use | A comment there for a surprising mechanism, or the API documentation for a caller's obligation |
| A design discussion with the owner | [An archive in Git history](#keep-the-circumstances-of-a-decision) |
| Knowledge that people would read and maintain without the software, such as the equations of a method or the rules of a game | Perhaps a [collection of its own](handbook:references/handbook.md#would-readers-use-this-knowledge-as-a-collection-of-its-own) |

These are examples. Before you write or reword a principle or an operating assumption, read [how to write one](handbook:references/knowledge/principles.md). Every session reads it.
Before you propose a goal or change what one requires, read
[what kind of knowledge it is](handbook:references/foundations.md#what-kind-of-knowledge-emerged) and [how far its wording reaches](handbook:references/foundations.md#how-far-does-the-wording-reach), and for a change
[what the earlier wording protected](handbook:references/foundations.md#what-did-the-earlier-wording-protect). They say when to ask the owner.

- Maintain standing instructions and contracts like the rest. The memory that a harness writes by itself is no home for knowledge. It can keep directing work toward an API long after it disappeared.
- An observation worth keeping can go straight into the record, even if there is no plan.
- If a detail is lost during a long session, find it with `{{command}} transcript search`, and return to the original observation before you rely on it.
- When you move a report or a guess into the record, keep who said it and how sure they were. If the owner reported a failure and you
  suspect a cause, keep the two apart. If the original reason for a choice is unknown, say so, and explain
  separately any grounds for keeping it today.

### Which area and component should hold this explanation?

%% See `design@methodology@recognising-design-areas`.
Imagine someone revisiting the problem without knowing which code
implements the solution. What would they look for? If they need a starting point of their own, for several
related questions or for one that fits no existing area, introduce a design area in its own document
and describe its purpose in the [design map](#organise-subjects-for-readers).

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
project as a whole, and its consequence for one part beside the design of that part.

## Record what the owner told you

%% See `design@methodology@autonomy-builds-on-recorded-answers`.
### What did the owner tell you that the next agent would have to ask?

Agents can take more decisions by themselves as a project gets older, if the answers the owner
already gave can be found. Suppose an owner mentions, while discussing a file
format, that laboratories often work without a network. The next agent
considers a feature that needs one. It can decide alone only if that sentence
left the conversation.

Look back at what the owner said, including remarks made in passing. Keep each one that
would help with a question that has not come up yet, where an
agent will look before making that kind of choice. Leave out what would teach a reader
nothing, since a recorded remark looks important to whoever reads it later.

| What the owner told you | Example | Where it helps |
| --- | --- | --- |
| What they want | "A reading must never disappear silently." | A goal, in words the owner confirms |
| What they do not support | "We don't serve hospitals." | The account of the project's scope, or an assumption if designs rely on it. Say whether they refuse it or only promise nothing. |
| Who uses the project, how, and what can be taken for granted | "Laboratories often work without a network." | An assumption, if more designs are likely to rely on it, and otherwise the one that does |
| How to weigh one thing against another | "I'd rather lose speed than a reading." | A principle, or a goal if it binds |
| What happens in the world outside | "The instrument was recalibrated in May." | Grounding, with who said it and when |
| What to do in this one case | "Keep the old name here." | The design of that case |

%% See `habit@agents@magnifies-the-incidental`. Keep both halves. Remarks in passing are worth recording, and generalising them is the fault.
- Keep the question with the answer, and any condition the owner attached. Give it
  the reach the owner gave it. "Laboratories often work without a network" holds beyond the file format
  you were discussing. An answer about one export says little
  about the others.
%% See `design@methodology@quoting-the-owner`.
- Quote the owner where the exact words matter. If they gave no reason, do
  not supply one.
- If you cannot tell how far an answer reaches, ask while the owner is there.
  "Is that true of every laboratory?" costs little.

%% See `design@methodology@grounds-for-a-choice`.
### What did the owner contribute to this choice?

%% See `habit@agents@drops-the-owners-hedges`.
Check what you attribute to them against the question and the reply
together. Stay as unsure as they were. "I think" and "likely" belong in the account, unless something
has settled the matter since. "I think we should release first" can also be a polite request. If you cannot tell,
and it matters, ask. Keep any condition they attached to their agreement, as a condition on the
design. It can still matter when a different solution would also satisfy it.

%% See `design@methodology@designs-rest-on-argument` and `habit@agents@overweights-the-owner`.
Leave out that the owner agreed, whatever words they used. It
belongs in the commit message or the plan. In a design it looks like a
reason, and a later contributor may think they need permission to improve the solution.

%% Keep the row on what the owner refuses or allows. A session once removed about a dozen such sentences as agreements, per `design@knowledge@preserving-understanding`.
Take the owner out of the sentence and read what is left.

| Sentence | What is left | What to write |
| --- | --- | --- |
| "We skip empty files, which the importer writes when it is interrupted. The owner agreed." | A reason | The same without the last sentence. |
| "The owner agreed that nothing else needs checking." | Nothing | Look for the reason. If you find none, "We check nothing else, and do not know why." Write that nobody weighed it only if you know that. Never make one up. |
| "The owner reports that laboratories work offline." | A fact only they could supply | Keep it as their report. It can turn out wrong or change. If a source settles it, cite the source instead. |
| "The owner preferred the shorter name. Both would do." | Two ways that would do | Keep it as their pick, with what was weighed. It stands until something new separates the ways. If they only said yes to your recommendation, it is no pick, so give your reason. |
| "The owner requires that no reading is lost." | A requirement, and it binds | Propose a goal, and cite it. If it is too narrow for one, or they decline, keep it here as theirs, with its scope. |
| "The owner does not want old exports deleted." | A refusal or a prohibition. A permission that still holds, such as to merge without asking, is of the same kind. | Keep it as theirs, with what it covers. It is no agreement, and it holds until they lift it. |
| "The owner decides when we publish." | Who decides | Keep it, with what it covers. |

If every contributor has to know one of the last two, put it in the project's instructions.
An argument the owner brought is written like any other. Name them for it only
if a reader would need to know where it came from.

%% See `design@knowledge@design-subjects` and `design@methodology@explaining-design`.
## Explain an engineering problem and its resolution

A **design subject** is an explanation a reader can find and cite
as a whole. Someone encountering a difficulty may have no idea which
solution to look for. Help them recognise the subject from its title
and opening.

### What would help a reader understand the design?

Explain the design to someone about to change it. Where would
they have to guess? Use whichever questions fill those gaps.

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

Follow the mechanisms far enough
to explain the choices a reader might question. Distinguish what you
observed from what you suspect. Leave genuine gaps visible, the root cause included.

### Where should the explanation begin?

Choose an opening that gives the reader a reason to follow the rest. It can be a failure, a new use, two properties that compete, a distinction,
a question that several choices answer or a principle. The questions above supply material. They prescribe neither fields
nor a reading order.

Give every design subject at least one internal heading. Start sections
at level three. Choose the wording and order to suit the explanation.

Read the title and internal headings alone. Can a reader anticipate
the answer well enough to choose what to read? If a title suggests
a broader promise than the text supports, narrow it. “Failure can
follow registration” gives more of a lead than “Cause”.

If a new solution could hide an old failure, several choices
seem inconsistent or you cannot find an opening, read [worked design explanations](handbook:references/knowledge/design-examples.md), which begins with six openings.

%% See `design@methodology@explaining-design`. Without this, writers could invent a defect to justify a new capability.
A new capability needs no failure to justify it. Walk through an ordinary use, and give the
reader a case that distinguishes two plausible interpretations of
success.

If the project has no design subject yet, read
[a first design subject](handbook:references/knowledge/design-examples.md#a-first-design-subject) before you write one. It shows
the area, the headings and the identifier.

%% See `design@methodology@what-a-method-keeps`. The second half guards against a bad precedent, per `design@methodology@instruction-admission`.
In a project that has entries already, open two before you write your first of a kind in this session. Those you have read for the work count. Take one from another file if you can. `{{command}} list grounding` finds findings, for example. Take their form, and judge their reasoning by this method, since older entries can have faults.

### Keep the reasoning with the choice

Explain an attractive alternative likely to come up again alongside
the choice it helps explain, under an ordinary heading. Make its status clear to someone arriving
through search. If several choices draw on the comparison, give it its own subject or point
to where it is argued, and explain its consequence for each.

A deliberate absence can deserve its own subject. If a silent
failure would undermine an important premise, name the observation
that should prompt reconsideration there.

%% See `design@knowledge@design-ahead-of-implementation`.
### When the design runs ahead of the software

The project may agree on a behaviour that part of the software does not follow yet. Write the design as agreed, and put the difference under a heading of its own.

```markdown
### Batch import still uses a default `tag:implementation-gap`

`import` refuses a file without its calibration. Batch import accepts it and applies
the factory calibration. Until that changes, check its inputs first.
```

Name the limitation in the title, since readers can meet it in
a list. To limit a principle or an assumption, put the marked heading inside
its section. The mark promises no work. Open an issue or a plan if someone
intends to do it. Software that already had to behave this way and fails has [a defect](#track-unfinished-work) and no gap.

When part of it lands, narrow the passage to what remains. When all of it does, remove the mark and update the account. If the project changes its mind, reconsider the design and what relies on it before you remove the mark.
If a new rule leaves earlier work acceptable, state the scope of the rule. That work has no gap.

%% See `design@methodology@reuse-investigations`.
## Preserve an investigation someone else can build on

Someone may need a finding long after the proposal behind it has been dropped. Give it a grounding account of its own
when that would save significant work
or help them recognise a consequential fact. A short observation
needed to understand one argument can stay with that argument.

%% Few writers open the reference, per `grounding@methodology@links-to-references`, so what every finding needs stays here.
Say what you examined, with its source or revision, how and under which conditions you did, what you found and what remains open.
Keep what you observed apart from what you conclude from it.
Keep the circumstances that could change the conclusion with the
finding, such as whether you tested a live export or an archive.
A section on them can end in `tag:applicability`. Name the condition in its
title, since someone opening an argument that relies on the finding may
see only that.

Read [Preserve evidence](handbook:references/knowledge/grounding.md) before you write a grounding subject or change what one claims.
It has the questions that a later reader will bring to your finding.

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

A register of your project's own explanations can use `tag:warning` too, and no
`tag:implementation-gap`, which belongs in the design subject that applies the explanation.

%% See `habit@agents@stretches-an-argument`.
A case that you add to an existing subject looks argued for, even when nothing there argues for it. So reread its reasons with only that
case in mind. If they do not lead to it, write the reason it really has, or say
that you know of none.
Describing today's mechanism creates no promise to keep it.

To start a register or turn an area that has grown into a directory, read
[how the maps work](handbook:references/knowledge/organisation.md#open-a-register-or-divide-an-area) first.

When adding an area, introduce the terms and conditions
its readers need together. Open one subject with `{{command}} show`.
Can someone entering there understand it without its neighbours?

%% See `design@methodology@partition-by-argument`.
### Where should one subject end?

Examine each consequential choice on its own merits. Then consider
who will use the answers. Several choices you debated
separately may answer one question for that reader. Then explain how they fit together. If someone might come looking for one answer
on its own, give it a subject they can find and cite. If readers only want to find a part quickly, give it
a descriptive internal heading. Keep the qualifications that decide an answer with it, and put a convention that
helps with the whole collection into the introduction of the area.

Write a sentence that sends a contributor to the proposed
subject, and read what they would receive, including the surrounding
introductions. What can they now decide? What could they get wrong
if they never open its neighbours?

If several explanations share a premise, ask which of them need another look when that premise turns out wrong, and which when one solution changes.
Cite a shared policy where it governs a choice and explain its local effect.
[Organising subjects](handbook:references/knowledge/organisation.md) has examples, and says what to put in an introduction.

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
investigation. Keep apart what you observed, a possible explanation, the desired outcome and a **lead**, a promising direction to examine. A lead
gains no authority from appearing in an issue, a plan or a reviewer's report. Preserve
ideas, optionally under Leads. Say what would distinguish
explanations and what affects timing. Put detailed measurements or
reproduction notes in an optional final level-two Supplement, and
essential qualifications in the main account.

If a finding calls a design or promise into question, cite it in
the issue. Someone who extends that rule can then discover the outstanding question even
if the code later moves.

When revisiting an issue, check what still matters. Another solution may
meet the need or the concern may have lost its purpose. Before you remove it, put what it established where a later reader will look, keep the leads that remain and repair references. Say in the commit message what
resolved it.

## Connect the account with citations

%% See `design@knowledge@citation-purpose` and `design@methodology@code-change-reads-its-record`.
### What would disappear with this citation?

Look from either end. What would someone at this passage struggle to find without the pointer?
Who would, at the destination, benefit from finding this use among the incoming references?

| Purpose | Question a reader might bring |
| --- | --- |
| Justification | Which promise rules out the simpler solution? |
| Explanation | Why does this operation handle an apparently ordinary input separately? |
| Discovery | Where else has this problem arisen? |
| Application | Which implementation and tests put this rule into practice? |
| Maintenance | If we close this issue, which workarounds deserve another look? |
| Scrutiny | Where can I examine the evidence and its limits? |

One useful direction can be enough, and you need not classify it.
A test may be clear to anyone reading it, and a citation in
its comment can still help someone who revises the guarantee find it.

Put a citation beside a consequential application. Someone starting
at the rule can then find that use with `{{command}} show`. Do not
keep a second list of callers in the design, since it can look complete long after a new caller arrives. An
example is fine, and so is a list of those that do not follow it yet.

%% See `habit@agents@copies-instead-of-pointing` and `design@methodology@maintaining-affected-knowledge`.
When a sentence says in passing how another part behaves, cite the entry or the code that explains it, or leave the
sentence out. Whoever changes that behaviour can then find your sentence.

Cite the particular explanation, constraint or evidence. Keep the
local reasoning a reader needs even when they can follow the link.

### How do I write and check a citation?

Use `{{command}} list` to find the component name used in citations. If it is `parser`,
`{{command}} show register@parser@design` gives its design
subjects and `{{command}} show register@parser@issue` its issues.

Copy the whole citation, including its kind and anchor. Enclose it
in backticks in Markdown or in a comment. Replace the placeholders
below with the actual names from the inventory.

```markdown
Keep missing readings distinct from malformed input because the two
counts answer different questions. See `design@<component>@<id>`.
```

A workaround can point to `issue@<component>@<id>` in the same way.
When the issue goes, `{{command}} check` reports the citation. Revisit the workaround before removing the pointer.

%% See `design@knowledge@what-checked-citations-give`. Words can be right when the entry is gone, and the finding says so.
Do not clear a finding by putting the citation of an existing entry into plain words. Once the entry goes, nobody can tell that a pointer was meant.

The built-in scan covers Markdown, Rust, and the comments of TOML and YAML files, subject to exclusions.
The script of a CI step is a string to YAML. Put a citation for it in a comment above the step.
A citation in a shell script can help its reader, and `{{command}} show`
lists it last. Removing the target gives no such warning there.

%% See `design@knowledge@direct-reliance` and `design@knowledge@grounding-subjects`.
### What does the connection mean?

As you form an argument, ask what you are taking from another
passage. Which premise, if withdrawn, would make you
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

Whoever opens the argument with `{{command}} show` then sees the finding and the titles of its marked
applicability sections, or the marked
implementation gaps of a design premise, a principle or an assumption. If the finding only illustrates
a point, use an ordinary citation, since reliance would suggest a dependency that does not
exist. If A relies on B and B on C,
declare A's reliance on C when it also matters independently. Explain an unclear connection in prose. A missing declaration says nothing.

## Change or retire an existing account

### What changed when you made the discovery?

Compare the finding with the scope of the existing claim. If the
software breaks a promise, the claim may be right and the software
wrong, so find that out first. If the claim is wrong today, correct the record promptly and check
who relies on it, even if you abandon the proposed work. If the remedy is
uncertain, open an issue.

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
the comments around the edit. You look at the sentence that you changed, and your edit can have made the one beside it false.

Compare what a reader could conclude before and after the edit. Replacing
“the exporter always includes a timestamp” with “the exporter can
include a timestamp” changes what an importer may assume. Look for
the code that reads the field and the explanation of why it is safe
to require it. A citation to the exporter can still lead to the
right place while the importer now relies on a promise nobody makes.

%% See `habit@agents@loses-conditions-in-a-rewrite`.
When rewriting an account, put the two versions side by side and compare the explanations. You remember what you left out, so the new text looks complete to you. Could a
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

Follow a change to the next
argument while the conclusion it uses is in doubt. Once it holds,
you can stop along that route. A caller that also reads the changed thing directly needs a look of its own.

At completion compare the proposal with what
you learned and actually built. Run `{{command}} check` for mechanical
problems.

### What if a passage goes away or moves?

Before retiring a destination, even a whole register or component,
ask what each use still needs. Point readers to where the premise survives, or reconsider the argument that
used it.

Keep a slug through a reversal while it still identifies the subject.
Reconsider it if the scope changes or it now implies a false answer.
Redirect links by purpose after a split or merger.
%% A changed quotation still reads well and passes every check, and this section sends the author through every place with the old name.
Leave quotations as they were written.

### What should survive a replacement?

Imagine removing the solution. What would return, and which difficulties would leave
with it? What would an alternative still have to accomplish?

Keep what you learned while solving them, including the version and conditions under
which it held, as [a lesson beside the choice](#keep-what-you-learned-on-the-way) or as grounding. If the reasoning would guide other choices, try it in a
second situation before proposing a principle. Retire instructions that only
served the old approach.

%% See `design@methodology@method-occasions`.
## When the change is documentation

Follow the explanation as its reader. For an API comment,
compare the promise with what a caller can observe. For
instructions, try the example from the reader's starting directory.
Check the published result when a generator or renderer intervenes, such as the help of a command that comes from a comment.
Before you undo a trial or part of a draft with Git, read
[how to go back](handbook:methods/implement.md#can-you-go-back-after-a-trial) without losing your other edits.

%% See `design@methodology@consumer-interface-argued-from-goals`.
For a changelog or migration note, compare with the last release, and
check earlier supported versions and any unreleased builds people
rely on. For a first release, find out what early users have.

A documentation edit alone can proceed without the implementation
method, even inside a source file. If you change executable behaviour,
including an assertion in a runnable documentation example, use
[Implementation](handbook:methods/implement.md).

%% See `design@methodology@plan-lifetime`.
## Keep the circumstances of a decision

A design discussion with the owner is [archived with the branch it led to](handbook:methods/contribute.md#archive-the-discussions-behind-this-branch), so that someone can later see what prompted a choice and what the owner agreed to.
The rest of a conversation is not archived by default. If something in it will matter later, [record it](#record-what-the-owner-told-you) now.

Nobody should need the exchange to judge whether a conclusion of the record applies.
