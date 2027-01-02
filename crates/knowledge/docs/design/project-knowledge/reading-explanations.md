# Reading and maintaining explanations

## Which distinctions should the model carry? `subject:when-the-model-should-carry-a-distinction`

A contributor who has identified a dependency can name it once.
That lets later readers retrieve the affected arguments together.
A declaration that the contributor examined all dependencies would
also be easy to collect. It would leave each reader to rediscover
which dependencies mattered and give them little help finding omissions.

### Structure knowledge where it helps people exercise judgement `principle:structure-for-judgement`

Before requiring a field, classification or relationship, try using
it. What could a reader discover, compare or check? What could they
miss without it? What would a mistaken declaration lead them to believe?

For a relationship, try starting from each end. Are authors already
expressing the connection? If so, see whether a stricter convention
would let tools recognise it consistently. If authors would have to
make a new distinction, show what a reader could learn or do with
it beyond what the existing record already supports.

Count the choices contributors and reviewers must remember across
a whole task. Even easy judgements compete for attention. Checking
each convention by hand can leave a reviewer less able to notice
a missing premise elsewhere. Try a convention that prevents the
mistake or lets a tool detect it. Weigh the attention saved across
later uses against the work of maintaining the structure. Even a
small mistake can justify a check when the choice recurs often.

When readers need to cite an item independently, try making the
first citation from another component. An author with no immediate
use for an optional identifier may well have omitted it. If adding
it now requires editing a second document, a contributor may judge that
edit out of scope and point to a whole file instead. Reviewers then
have to spot such workarounds. Weigh that recurring burden against
the cost of requiring an identity when the item is written and
maintaining it through later changes.

Include the effect on what people think to record. An empty register
can help a newcomer recognise a kind of knowledge worth preserving
and see where to put it. Leave authors room to organise an explanation
around the problem their readers need to understand.

### Does a reader need to address this part independently?

A reference to a numbered instruction can silently change meaning
when someone inserts a step. Giving every step a stable identity would
let a reference survive renumbering. Authors would have to maintain
those identities through edits, splits and combinations. Try reading
the step apart from the method.
If the reader needs the surrounding conditions anyway, keeping the
instructions together can remove the need for the reference.

A warning illustrates another possibility. A tool can select the
subject by a marked passage while readers cite the whole explanation.
See `design@knowledge@declare-a-meaning-so-tools-can-select-it`.

## When can exploration trust the record? `subject:validity-for-exploration`

A contributor considering removal of a subject asks who cites it.
An unreadable file can hide the only citation. With two callers the
answer can be more convincing still. The one site returned is correct,
yet the contributor may remove a promise the other caller relies on.
A worker receiving only selected material has even less opportunity
to notice what went missing.

### Establish structural and relational validity before exploration `principle:validate-before-exploration`

When designing a way to explore the record, try leaving a source
unreadable, duplicating an identity in another component or removing
the target of a relationship. Could someone act on the resulting
selection as though it came from a sound record?

Before answering even a local query, have the model establish whether
it could read the declared record across the project, identify
its parts unambiguously and resolve the declared relationships to
permitted targets. A caller in another component can otherwise
disappear from an apparently complete list of references. Do
the same before dividing a selection among investigators.

What follows depends on what the reader can still know.

- **A source could not be read, or a part has no clear identity.** Give no
  answer, and direct the caller to the checker. Nobody can say what is missing.
- **A citation names nothing.** Answer, and say with the answer that such
  citations exist and where. The places are known, and sometimes they are
  what the reader is looking for.

Judge the integrity of what the model represents even when no current
command uses a particular connection. Otherwise adding a reader could
expose records that had silently lost information for years.

Include every recognised checked citation. A comparison in prose or a
Rust comment can be the only lead from an implementation to the subject
that explains it. Renaming that subject can break the lead even though
the author declared no reliance. Check path references too, according
to what their form asserts about the target. Establish which paths
belong to the project and apply the relevant existence and ignore
rules before returning a verdict.

Judge the whole record in Model, independently of
the operation or selection the caller has in mind. Every exploration
starts from that same judgement. An individual operation can still
reject a bad request, such as a tag the selected register does not
support.

For diagnostics, keep the observations needed for repair, such as
both sites of a duplicate definition. Contributors can use the
checker and inspect the files directly while the record is broken.

#### What an empty result leaves open

Even in a sound record an empty result cannot establish that nothing
depends on a subject. Before removing it, examine what the lookup covers.
Search relevant excluded sources directly and consider uses nobody declared.

### Which operations need that verdict?

Ask what someone will take the answer to establish. A list of usable
anchors or an assurance that a name is free guides the next edit. Both
are exploration, even when someone happens to ask during a repair.

A diagnosis needs access to the observations that prevented a verdict.
For instance, report the expected location of a missing home. Requiring
a valid record first would hide the reason it failed. A repair needs
enough evidence to carry out that particular change safely. Knowing
where a file is missing does not establish what to write there.

Consider generated output from the recipient's point of view. A
collection of principles and their applications gives a reader an
answer about the record just as a lookup does. Require the same readable
record before publishing it. A collection generated while a citation names
nothing can lack that application, and carries no warning. We had first agreed to refuse there too.
`design@check@a-writer-refuses-over-an-incomplete-model` says why generation goes on. For a method assembled from handbook sources,
establish what the assembly actually consumes. Sharing a command with
the collections alone gives no reason to require a valid model for
every output. See `design@check@a-writer-refuses-over-an-incomplete-model`.

### Why answer while a citation is broken?

Until December 2026 we had agreed that no lookup should answer then. The owner had
proposed to require a sound record. "The checker is expected to pass on every commit", they said, and "When repairing a
broken structure, you never care about the semantic". An agent proposed to count ordinary broken
citations too, and the owner was strongly in favour of strict requirements.
We built it, and before merging described the consequences to them again. They gave a use that decides against it.

> Actually sometimes the intended use case is that you change a subject and
> slug, and then you know what to revisit because of the broken links, so you
> look up the entries to revisit using show

The broken citations are then a list of work that the contributor made on
purpose. To judge each place they have to read the entry around it, often with
its own references. So a repair can depend on the meaning after all, and a refusal would take `show` away exactly there.

We also looked at how often it happens. In 14 days of saved sessions, roughly one lookup in twenty
ran after `check` had reported a broken citation and before the repair. The owner
pointed out that those two weeks were a large restructuring and may not be typical.

What the refusal protected against is still real. Rename a subject and look up
the new name. A passage that cites the old one is missing from the list, which looks complete.
The warning comes with every answer for that reason, whatever was asked, and stands before it.
It names the first places and counts the rest, since a rename can break dozens.

The danger of a warning is that readers stop seeing it. If one stands for
days, or an agent removes a subject although the warning named a caller, reconsider this choice.

### Which citations count?

Every citation in backticks that the resolver does not accept, in any file
the project reads. One exception is a planned path whose file now exists. A lookup of the
file still lists the plan, and the author of a plan meets this each
time they create a file it announced. If the file is the home of a register, `show` of the register lacks
the plan and does not warn, a small loss that we accept.

A citation without backticks is missing from the lists too, and no warning
tells it. Only the backticks say that a text is a citation. Finding one without them is a guess of the
checker, which reports it.

Two more losses bring no warning. A citation in a file that no check reads, such as a shell script, has to
be collected before a rename, see `design@query@reverse-lookup`. A Markdown link to a
missing file is reported by the checker alone, since no lookup lists links.

A project that upgrades from version 0.12.0 can hold many citations of things that no longer exist, such as
the registers of rejected alternatives. In a trial upgrade 162 citations did not resolve. Its lookups
warn until they are repaired.

### How long does the verdict hold?

A single exploration can ask several questions of the same model.
The verdict belongs to that model and can be kept for
its lifetime. Finish collecting the inputs first. In particular,
include the configuration and observations that determine what belongs
to the record. A different tree examined in the same process needs
its own model and verdict.

### Which questions can a model settle?

A reader refuses if the first fails, and warns if the second does. The other
two do not concern it.

| Validity | Question | Who can establish it? |
| --- | --- | --- |
| Structural | Could we read the required inputs and identify each part unambiguously? | The model checks the declared scope, organisation and identities. |
| Relational | Do checked citations, paths and declared relationships satisfy their target and cardinality rules? | The model resolves them across the project. |
| Compliance with project rules | Does the intelligible record satisfy additional requirements, such as keeping generated copies current? | Check and project extensions enforce those policies. |
| Semantic | Does the evidence support the explanation and the dependence it claims? | Contributors and reviewers examine the grounds and their application. |

A reference to a nonexistent subject prevents interpreting that relation, and leaves
the rest of the record intelligible.
A rejected approach with no incoming citation has an intelligible
position in the record. Whether such an entry is allowed is a policy
for the checker. A stale generated copy or an extension's need to
retrieve external evidence need not prevent reading the authored record.

### Why require the whole project?

A file outside the requested component can refer to it or compete
for a shared identifier. Judging only what one lookup needs
would require every operation to determine which omissions matter and
every caller to interpret those limits. A new relation could silently
invalidate several such judgements. With a single decision, introducing
the relation means specifying its validity once. A narrow
lookup then carries the same assurance about the record as a project-wide
inventory, and the same warning. We expect contributors to restore a passing record before committing. While
a source cannot be read, checker diagnostics and ordinary file tools suffice.

### When do contributors need exploration most?

During investigation and design a contributor may know neither where
to look nor which other parts of the project could be affected. A
subject lookup can bring the surrounding qualifications and callers
together before the contributor knows to seek either. Once the layout
is familiar, ordinary file reading, text searches and scripts are
practical ways to pursue particular questions during editing. Expect
contributors to combine both approaches even as exploration improves.

A living plan changes during investigation itself. Let its author
leave questions unanswered, try a name and revise the outline without
having to declare an identity for each idea. Once a plan contributes
a definition or citation, treat it as
elsewhere. Prose can already name a proposed subject. A special form
for future citations would add syntax and require updating the reference
when the subject appears. Revisit the structure of plans if it repeatedly
gets in the way of investigation.

A contributor looking for uses of a design can miss planned
work just as easily as an existing caller. See
`design@model@work-headings-are-cited-only-by-working-documents` for the cost when a cited document retires.

The scope still matters. An intentionally excluded file contributes
no citations. A valid record can omit a dependence entirely. Even a
correct declaration can be lost by a query that interprets the target
differently from the checker. Try following a known use in both
directions through the actual operation. See
`principle@answers-show-their-limits` and `design@knowledge@declare-a-meaning-so-tools-can-select-it`.

## What can a reader infer from the absence of a match? `subject:declare-a-meaning-so-tools-can-select-it`

A reader looking for a warning might find a heading about a migration
that lost citations. The same words could introduce a historical account,
a condition worth monitoring today, or both. Searching the words can
find candidates. To select a meaning reliably, give authors a way to
declare it.

### When readers need every item

A contributor assigning design subjects to investigators expects the
selection to include even a subject whose author forgot to identify it.
Recognise the subject by its heading level independently of its slug.
Otherwise the same omission could hide it from the inventory and the
check intended to catch it. Keep the observed subject visible for repair.
Require an unambiguous identity before using it to assign work. See
`design@model@an-entry-is-a-heading-at-the-register-level` and
`design@query@register-partitions`.

### When authors choose what to signal

A reader opening `design@methodology@no-handbook-page-over-40000-bytes` can see
that the route, version and content can change how much text reaches
an agent. The author of the underlying investigation marked that
condition with `tag:applicability`. The design declares reliance on
the finding. Together those two declarations bring the qualification
to a reader who might never have thought to ask about it. The reader
still has to decide whether the evidence applies to a particular
harness. See `design@knowledge@grounding-subjects`.

A controlled vocabulary lets the handbook teach authors what readers
will use each distinction for. A freely chosen label may tell a reader
little more than the heading already says. Agreed spellings also let
the checker catch an unknown tag that would silently disappear from
a selection. Each heading carries its own declarations. A parent can
give a match context without classifying every child the same way.

| Mark a passage about | What a reader might need | Where the signal reaches readers today |
| --- | --- | --- |
| Applicability in grounding | Which difference could invalidate my use of the finding? | The heading travels with a direct grounding premise in a lookup or investigation partition. The grounding outline shows it. |
| A warning in design or a project's own register | What might reveal a failing premise even while ordinary checks pass? | The outline of the register shows the marked heading. A selection by tag lists it, for design across components too. |
| An implementation gap in design | Which agreed behaviour can I not use yet? | As for a warning. The heading also travels with a direct premise in a lookup or investigation partition. |

Before introducing a classification, identify what a reader could ask
a tool to recover or check with it. For instance, a maintainer questioning
a premise can look for warnings. A designer exploring which reasoning
applies across the project can retrieve principles. Recognition and
judgement both help explain the value of recording a hazard, but which passages serve those
purposes depends on the reader and task. We have no corresponding use
for classifying passages by those benefits. Asking writers to do so
would add work and suggest a precision the labels cannot support.
See `design@knowledge@heading-meanings` for a tag we removed on
these grounds and for what one heading can declare.

### What a selection by tag should mean

Select by heading, read and cite by subject.
Show which headings matched and return the explanation once even
when several match. This keeps premises and qualifications available
and lets authors reorganise the explanation without breaking citations.
See `design@query@selection-by-tag` for the command.

An empty selection could establish at most that no matching declaration
was found in the material examined. A design may still carry an
unrecognised risk. A contributor may also have recognised it and left
the warning in ordinary prose.

### How could a reviewer discover a warning that a change removes?

Preserving the warning beside the argument helps someone who knows
to open it. A reviewer trying to discover an unexpected failure mode
needs a way in. In earlier work on Thaum a retrospective attributed
several useful discoveries to reviewers reading the standing list.
That judgement about what readers might otherwise have missed gives
us a reason to try making warnings visible again. It cannot predict
how often a new outline would help. See
`grounding@methodology@most-tripwires-were-judged-unneeded`.

A reviewer starting from the proposed tree alone could miss the only
account of a hazard precisely when a refactor removes its protection.
Offer a compact outline from both revisions when the records support
comparison. Let the reviewer choose what to pursue. Requiring a verdict
on every heading would make review cost grow with the accumulated list.
Keep the outline separate when even the title could give away the
answer a cold reader is meant to discover. Implementation remains
open in `issue@query@a-review-can-miss-a-removed-warning`.

### Define simple conventions for the knowledge tools must recognise `principle:conventions-for-modelled-knowledge`

Eliminate ambiguity about the declared meaning while preserving
judgement about which meaning applies.

For a distinction the model already carries, try two ways of
expressing the same intention. What could a reader or tool recover
from each? If one loses a distinction the author intended, consider
requiring the more informative form.

For example, a link to a file can keep working after a subject has
been removed. A citation to the subject lets the checker report
the missing target. Keep a way to cite the file when the whole file matters.

Try reading a citation away from its source. Can someone identify
the target and its provenance and use the citation directly for lookup?

We can require a single spelling when alternatives express the same
thing. Each additional form needs consistent interpretation wherever
we check, retrieve or present that knowledge. Reconsider a restriction
when it prevents useful expression or makes ordinary work needlessly
difficult. Leave unrelated presentation choices to the author.

Where a plausible spelling would silently lose the relationship,
check whether we can recognise the attempt reliably and suggest
the accepted form. Try the same spelling in ordinary prose and in
examples of another project's notation before deciding to report it.

### Why check the declaration?

Asking every successive reader to notice a malformed declaration
defeats the purpose of relying on selection. A reviewer given only
matching subjects may never see the author’s attempt. Check the form
where the record is written. When reserved syntax makes an attempted
declaration recognisable in a position where it has no effect, point
the author to that site. A tag before a heading title, for example,
can look convincing to a reader while going missing from every search.
Ordinary prose can still discuss the syntax. Leave the significance of the observation,
the soundness of the argument and the possibility of missing knowledge
to readers able to investigate them. See `design@check@meaning-of-a-pass`
for the scope of a check.

## What can one heading declare? `subject:heading-meanings`

A principle can guide new work while some existing operations fall
short of it. An author might mark its heading both as a principle and
as a limitation. A reader of the outline then has to guess whether
the limitation concerns the rule itself, one of its applications or
everything under the heading.

### Give each heading at most one meaning

An internal design heading is ordinary, or it declares a principle,
an assumption, a warning or an implementation gap. Each answers
a different question.

| Meaning | Question it answers |
| --- | --- |
| Principle | How should I reason about this kind of choice? |
| Assumption | Under what conditions can I rely on this approach? |
| Warning | What might reveal that a premise is failing? |
| Implementation gap | Which agreed behaviour can I not use yet? |

To qualify a principle or an assumption, put a heading inside it.
Its own title can then name the limitation, such as an operation that
still accepts invalid input. The section reaches someone opening just
the principle or its generated copy, because both keep the body.
Both rebuild the title from its text and its identity, so a second
marker on that heading would disappear there. A sibling heading would
be left out altogether.

A heading in a register the project declares is ordinary or a warning.
`design@knowledge@custom-registers` explains why it takes no other mark.

Headings nest freely within the subject. A child has its own meaning
and inherits none. A declaration extends over its subsections up to
the next sibling.

### When does a classification earn its place?

- `relies-on` `principle@structure-for-judgement`
- `relies-on` `principle@conventions-for-modelled-knowledge`

We once offered a tag for alternatives. We imagined a reader looking
for options to reconsider. Such a reader is already questioning
a particular choice and has a reason to open its subject. The
comparison is there, with the argument it belongs to. No design here
used the tag when we removed it.

Ask what would lead someone to the passage before they know its
subject, or which other operation needs to tell it apart. A warning
passes because the reader does not suspect the risk. An implementation
gap passes because someone planning work can look across subjects.
That a passage matters is no answer. Most of a good explanation
matters. Another kind of reader could still justify a tag for
alternatives. Start from what they would ask.
