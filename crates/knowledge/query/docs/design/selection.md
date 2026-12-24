# Selecting material for investigation

Following one citation is enough for many questions. Some need a reader to
look through a whole component, or several readers to share a register.
These subjects explain how to choose that material and what has to
accompany it so that each reader can interpret their part.

## Divide a declared scope into readable portions `subject:register-partitions`

A maintainer suspects that an old premise survives in several places and
wants every design subject examined with that question in mind. The register
is too long for one careful reading. Dividing it by hand is slow, and
a subject left out by accident leaves no trace.

`klarch partition` takes a register, or the part of it belonging to one
component or one area, and returns portions that together contain every
entry selected. A worker assignment can receive the same portions.

Whether it is worth keeping is undecided. The owner finds it arguable, and added that it can still have other uses. A few real
assessments should show whether anyone needs it.

### A portion says where to look

The owner made this point when we separated the command from the old record
search. A portion directs a reader's attention. It neither obliges them to
read all of it nor forbids them to follow a lead elsewhere. The question
they are given says what has to be established.

The older search tied the two together. It collected entries by following
citations from a starting list and required a verdict on each. A fact that
nobody had cited stayed out of reach, while a passing mention could add an
entry with no bearing on the work. What we learned about its coverage is in
`grounding@methodology@record-search-coverage`. Here the caller names the
scope, so its limits are visible to everyone who relies on the result.

### Balance the amount of text and keep the order

Entries differ greatly in length. In an earlier version of this record, the
average issue was almost six times as long as the average rejected
alternative. Equal numbers of entries would give very unequal work, so the
command divides by bytes. Neighbours stay together because authors order
subjects to be read that way, although a boundary can still fall within
an area.

The number of portions is a maximum. One very long subject can leave fewer.
It is also separate from the number of workers running at once.
The command starts no worker, so a caller can look at the inventory and
the sizes and change the scope before paying for anything.

The introductions described below are repeated in each portion. They are
excluded from the balancing, and the preview gives the size with and
without them.

### Give every reader the introductions around their part

A reader who receives the second half of an area has not seen how it
opened. A term or a qualification stated there may govern everything they
were given. Each portion therefore includes the opening of the register and
the introductions of the enclosing areas, once each, with the location of
the map. These explain the assigned subjects and add nothing to the
assignment. See `design@knowledge@reading-in-context`.

A portion of the goals gets the same care. It opens with the introduction
to the register and the groups its goals belong to, as
`design@model@shared-text-of-a-heading-register` establishes them. The
entries follow the order in which the register's README lists its documents.

The limits known about the premises of those subjects come at the end, as
described in `design@query@limits-of-direct-premises`.

### Stop before anyone starts from an incomplete selection

- `relies-on` `principle@validate-before-exploration`
  The whole record should be sound before anyone divides it.

An earlier version began with the recognised identifiers, so a subject
without one silently left the assignment. Neither the person dividing the
register nor the worker could tell. When we discussed whether to pass on
such a subject with a warning, the owner observed that investigating it
would not repair it. The person preparing the work can.

The command now refuses if a selected subject register has a missing or
repeated identifier, or areas that do not fit its map. It names the repairs
for all the selected components together. Asking for a single area does not
avoid this, since the damage may be what keeps a subject out of that area.

### The text comes from the tree where the command runs

A portion can contain edits that have not been committed. A reader's
checkout is at a commit and may differ. Say so in the assignment, and save
the portion as a file for the reader.

### A form cannot show that a portion was read

We once offered a form with a heading for each entry and a check that every
heading was filled. Nobody used it in 46 runs. Such a check shows that each
heading has text and never that the entry was read. See
`grounding@methodology@unread-work-lists`.

### A partition can silently omit work `tag:implementation-gap`

Heading and file registers get a narrower check for repeated identifiers.
A goal missing its slug disappears from the assignment. So do headings
from an unreadable file. An unreadable issue can still contribute its
filename as an identifier but have an empty body.

A partition examines the registers it selects, one component at a time.
It gives no sign of the following.

- Damage outside the selection, unless a requested body exposes an unavailable premise.
- A principle or an assumption defined in two components, even when both
  are selected.
- A premise with no target, unless the caller asks for the bodies. It is
  then listed as unavailable.

The portion alone cannot establish that the wider record is sound. Only when nothing at all
could be selected does the command refuse and name the unreadable file or the entry without an identifier.
Run `klarch check` before dispatching. See
`issue@knowledge@validate-record-for-exploration`.

## Which limits on a premise should reach its reader? `subject:limits-of-direct-premises`

An argument relies on a trial, and the trial was run on one version of
a tool. Someone applying the argument to another version may never open the
trial, because nothing suggests that they should. The author of the
finding knew about the condition, and the reader needs a hint that it
exists.

### Bring titles and let the reader decide

When `show` prints a subject, it ends with the premises the subject declares
and what is known to limit them.

| Premise | What accompanies the argument |
| --- | --- |
| A finding | Its title and the headings marked as conditions on its use |
| A design subject | The headings marked as implementation gaps anywhere in it |
| A principle or an assumption | Only the gaps marked inside its own section |
| A subject of a register the project declares | Nothing, unless it cannot be read |

A principle or an assumption brings less because the rest of the enclosing subject may
concern another part of the solution. A design premise without a marked gap
is left out. Its absence is no evidence that everything has been built,
since an author can forget the mark.

A title cannot say whether the limit affects this argument. Take the agreed
rule that every query should refuse a broken record. Someone designing
a new query from that rule is unaffected by the older queries that fall
short of it. Someone building on one of those queries is directly affected.
Both declare the same reliance.

### Stop after one step

- `relies-on` `design@knowledge@direct-reliance`

A premise can have premises of its own. Bringing their limits too would
suggest that the author relied on all of them, and the list would soon say
little about the argument in hand. A mere mention brings nothing either.
Nor does a warning, in a design or in a project's own register. It may
concern a future change or an alternative that the argument does not use. A reader who needs to go further can open
the premise and find its own limits there. The reasons for not
passing a gap along are in `design@knowledge@design-ahead-of-implementation`.

### Match the premises to what was opened

Someone who opens one principle receives the premises that principle
declares. Adding those of the enclosing subject would make a condition look
necessary where the principle does not need it. Someone who opens the
subject, or the area file that holds it, receives them all.

In a partition the same finding may support several of the assigned
subjects. It appears once, with the subjects that use it. If those subjects
go to different readers, each reader gets it. A tag selection with
`--bodies` follows the same rule.

### What does an unavailable premise mean?

Check the target register and competing declarations before editing
the citation. A premise can exist and still be unavailable because the
register is broken or the declaration is ambiguous.

Leaving it out would look like a premise without known limits, so it is
listed under a heading of its own. It used to appear among the implementation
gaps, although a missing target says nothing about what has been built.
Gaps with the same title can still be hard to tell apart in this summary, see
`issue@query@premise-limit-summary`.

## Find the passages authors marked `subject:selection-by-tag`

Someone planning a release wants to know which agreed changes callers cannot
use yet. A search for likely words would find discussions of the idea along
with real cases. Opening every subject would take longer than the planning.
`klarch show 'register@*@design' --tag implementation-gap` lists the headings
their authors marked. The same option works on one component or one area,
including the areas nested in it, and with `warning` too. A register the
project declares with the subject shape answers for `warning` alone. The
command refuses a tag that no heading of the register could carry, since
an empty list would look like an answer.

### A heading is the lead and the subject is the answer

A title can tell a reader that a passage may matter. Judging it takes the
problem, the premises and the other choices around it. Each heading is
therefore listed under the citation of its subject. The headings that
enclose it are shown as well, because a gap inside a principle limits the
principle and the same title beside it may not.

With `--bodies` each matching subject follows once, in the author's order,
even if several of its headings match. It comes with the introductions and
the limits of its premises, as in a partition.

A subject whose premises carry the mark is left out if it carries none
itself. A widely used principle would otherwise fill the list with subjects
whose own behaviour is complete.

### An empty list is weak evidence

The command says how many subjects it examined and exits with 1, as other
listings do when they have no row. An author may have left a limitation
unmarked, so the answer cannot show that nothing is missing.

### Refuse a register whose marks cannot be read

- `relies-on` `principle@validate-before-exploration`

A heading with two markers has no single meaning. Leaving out its subject
would give a shorter list that looks complete. The command names every
selected register that needs repair and prints no list.

### A tag selection misses damage beyond each register `tag:implementation-gap`

A broken register outside the requested scope goes unmentioned, and so does
an unreadable source of another kind. A principle defined in two selected
components is listed as if both definitions were sound. So is a subject
that relies on an unavailable premise, and only `--bodies` shows that its premise
is unavailable. If no heading matches, the ordinary empty answer gives no
hint of any of this. Run `klarch check` before drawing a conclusion. See
`issue@knowledge@validate-record-for-exploration`.
