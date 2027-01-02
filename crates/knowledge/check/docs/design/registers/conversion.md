# Recognising incomplete conversions

## What can go wrong while a design register is converted? `subject:design-layout-migration`

A converter can preserve every word and still leave a reader with the
wrong conclusion. A subject moved under another area inherits a different
introduction. A relative link inside it now starts from another directory,
and a link to a heading can lose its destination while the file still
exists. Some of these changes pass every check.

### Decide the areas by reading

Choose where each subject belongs and what context it needs by hand, under
`principle@compatibility-and-converters-need-a-reason`. A project can start with a single general
area and split it as the reasons become clearer. Keep an identifier where
the same explanation survives and it still tells what that teaches. Check incoming links and any saved
selection that used the former grouping.

### What must be right from the first revision

Readers need the maps, the boundaries of subjects and their identities
at once. Without them a citation has no reliable destination. An old
single-file design home, or entries left at the old heading level, stop
the check.

Writing useful internal headings can require recovering the original
argument, and a project can do that progressively. `check` lists
the outstanding subjects and still judges everything else.

## Where does the comparison with a rejected alternative belong? `subject:rejected-alternatives-stay-beside-the-choice`

Version 0.12.0 kept the designs a component had decided against in `rejected.md` or a
rejected/ directory, each with its reason. We retired that register. How the checker
treats such a file today is in `design@model@no-mode-lets-old-records-pass`.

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

## What is worth keeping of a tripwire? `subject:keep-the-sign-of-a-tripwire-not-its-schedule`

A tripwire of version 0.12.0 described an event that would reveal a failing
premise, and a horizon after which to stop looking. Watching by count became a
procedure of its own. One entry expired after fifteen commits of a certain kind
and an audit.

### Keep the sign and drop the schedule

What remains useful is recognising the sign, especially when the failure would
otherwise be silent. Move it beside the choice it calls into question
and mark the passage with `tag:warning` if a reader should be able to find
it before suspecting the problem.
