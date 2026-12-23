# Recognising incomplete conversions and interpreting older registers

## What can go wrong while a design register is converted? `subject:design-layout-migration`

A converter can preserve every word and still leave a reader with the
wrong conclusion. A subject moved under another area inherits a different
introduction. A relative link inside it now starts from another directory,
and a link to a heading can lose its destination while the file still
exists. Some of these changes pass every check.

### Decide the areas by reading

Choose where each subject belongs and what context it needs by hand, under
`principle@migration-by-hand`. A project can start with a single general
area and split it as the reasons become clearer. Keep an identifier where
the same explanation survives. Check incoming links and any saved
selection that used the former grouping.

### What must be right from the first revision

Readers need the maps, the boundaries of subjects and their identities
at once. Without them a citation has no reliable destination. An old
single-file design home, or entries left at the old heading level, fail
even with `legacy-records` enabled.

Writing useful internal headings can require recovering the original
argument, and a project can do that progressively. `migration` lists the
outstanding subjects from the observation the strict check uses.
Turning the setting off therefore asks for nothing the inventory
had failed to show. `check` then lists the same subjects as findings and still
judges everything else.

### Migrating without the setting

A project can leave the setting off once its old `rejected` and `tripwire`
entries have moved. Missing headings then hide nothing. An old entry of either
kind still stops `check` before it judges a citation, and `generate` refuses.
Move those first.

## Why were rejected alternatives a register of their own? `subject:rejected-register`

During the window described in `design@model@record-migration-window`,
a component can still hold `rejected.md` or a rejected/ directory. Each
entry names a design the project decided against and explains why. While
the home exists its entries can be opened and cited as
`rejected@<component>@<id>`, so an old citation keeps leading somewhere.

### What the separation protected

An agent reading search results could take a rejected design for the
one in place. Keeping alternatives in other files made the difference
visible in the path. It also hid the comparison from someone reading the
choice, who had to follow a citation to learn what had been weighed.

That someone once rejected an idea says little about where its lesson
belongs. It can explain a tradeoff, reveal a constraint or justify
leaving a capability out. Put the reasoning where a reader facing that
question will look, and state plainly that the alternative is not
in use.

### Shared alternatives need a home of their own

When we retired the register here, 206 of its 218 entries were cited by
one design or principle and could join it. Twelve were shared. Look
at each citing explanation before moving one. If several depend on
the same comparison, give it a subject they can all reach.

## Which old alternatives has nobody claimed? `subject:orphan-rejected-entry`

An alternative that no design cites is hard to find from the choice it
explains. During migration it is also easy to delete with its file. Report
each legacy `rejected` entry that no design subject cites, at its
definition. A citation from a principle or an assumption counts, because
those are part of a subject.

### Mentions elsewhere leave it unclaimed

An issue, a goal or a commit message can mention an alternative without
showing where its reasoning belongs. Report the entry even then.

### Resolve the finding by recovering the reason

Integrate anything worth keeping into the subject that needs it and retire
the entry. A subject written only to hold a citation would clear the
finding and leave the reader where they started. If the reason has
expired, removing the entry is enough. Look first at what else cites it.

## Why is the expiry line of a tripwire left alone? `subject:tripwire-horizon-unchecked`

A legacy tripwire describes an event that would reveal a failing premise.
Its `**Watches until:**` line says when to stop looking. The checker
follows the references in such an entry and ignores that line.

### Finding the line says nothing about the event

Whether a horizon has passed depends on what happened in the project.
A check could establish that somebody wrote a horizon, which would tell a
reader little about whether it was reached. The owner saw no need
for that check.

### Keep the sign and drop the schedule

Watching by count became a procedure of its own. One entry
expired after fifteen commits of a certain kind and an audit. What
remains useful is recognising the sign, especially when the failure would
otherwise be silent. Move it beside the choice it calls into question
and mark the passage with `tag:warning` if a reader should be able to find
it before suspecting the problem.
