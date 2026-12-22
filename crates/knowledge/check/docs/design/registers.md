# Check design: Registers and their homes

These subjects explain what the checker asks of a register once its
declaration is sound. The **home** of a register at a component or location
is the file or directory holding its entries there. For how a register
is declared and read see `design-area@model@registers`.

## Why does an issue get a file of its own? `subject:a-file-register-is-a-directory-of-entries`

Closing an issue should prompt someone to revisit the workaround it
explained. If issues shared one document, removing a passage would leave
that document in place and a link to it would still work. With one file
per entry, closing the issue deletes the file and every reference to it
becomes a finding. Each entry also has a history of its own.

Shared trackers had another cost. We have reports of sessions replacing
text across a whole tracker when they meant to change one entry. Separate
files confine that mistake.

### Any stray file is reported

A Markdown file in the home is an entry named after the file. The
README.md at its root is an optional introduction. A file of another type,
a directory that is no declared group or a mistyped metadata key is
a finding. Left alone, each would look like part of the register while
the listing left it out. An entry owes a title, its declared
metadata and any declared sections in order.

### An issue starts with enough to judge it

Someone choosing what to investigate needs to learn quickly why an issue
might matter. Require prose directly below its title, before any other
heading. For a small observation that can be the whole issue.

Issues used to owe a summary, details and a section on what would close
them. Short issues said everything twice. The owner also saw agents read
the closing section as the exact shape of the fix, when it held an idea
nobody had examined. Further sections are now free, and a writer can
describe a lead without prescribing the remedy.

An issue may end with a `## Supplement` for reproduction logs and
measurements. `show --without-supplement` stops at that heading, so
a later section would disappear with it. Report any heading of level one
or two that follows. See
`design@query@show-prints-whole-unless-asked-without-supplement`.

### An empty register still has an address

Closing the last issue removes the directory from a fresh checkout.
The declaration still says where the next one belongs. Show that
destination with zero entries, because people seldom record something
that has nowhere to go. A file standing at that path blocks it and needs
repair. Unlike a design home, the directory costs nothing to add later,
since creating it moves no existing text.

Keep a README when it helps a reader choose the right register. Ours
in Check sends parsing issues to the model. A copy of the recording method
in every component would only give obsolete advice more places
to survive.

The former index.md stays a reserved path, as explained in
`design@model@a-file-register-index-is-rows`. A plan has a layout of its
own. See `design@model@plan-document-directory`.

## How can contributors regroup files without changing citations? `subject:groups-are-subdirectories`

A component with forty issues may want those about Windows together.
Someone citing one of them needs its identity to survive the change.
Give a group a directory one level below the register. The entry keeps
its name, which is unique across the register at that component, so
a move between groups breaks no reference. A reader sees the groups in
any file browser. Entries can also stay at the top.

### Declare the groups and compare in both directions

A misspelled directory would quietly start a second group. List the
groups in a `register.toml` beside the entries. Report a directory the list
omits and a listed group with no directory. The file accepts nothing else,
so an unknown key or a file without `groups` is reported too.

### Keep the list beside the entries it describes

Groups belong to one register in one component. Someone adding a group
then edits a single directory. The manifest could hold the lists in
a table for each component. That would put a local editorial
choice in a file the whole project shares. A single list for all
components would offer the groups of one to the others.

### Other registers group in other ways

Subject registers have areas, and a plan can hold directories without
declaring them. The checker reports a `register.toml` beside a heading
register, since it would look like configuration that took effect.
It does not look beside a design, grounding or custom subject register,
so the same file passes there unread.

## Why must an issue use a declared kind? `subject:issue-kind-list-closed`

A maintainer lists the defects before a release. An issue filed as
`bug` or `defects` would be missing from that list, and nobody would know
to look for it. Report a kind outside the list where it is written. The
query gives less help. A misspelled filter returns an empty list without
naming the accepted kinds.

### A new kind should change what someone looks for

Adding one is a reviewed change to the manifest. The defaults follow the
reason for keeping an issue. An opportunity is separate from a task so
that contributors can record improvements without committing the owner
to them. A list that gains an entry for every new situation stops
helping anyone choose. Before adding a kind, ask who would filter on it
and what they would do with the result. Timing, for instance, can apply
to any issue and is explained in its text.

### Old kinds need a person to translate them

A `todo` could express an idea or a commitment. During migration keep the
retired kinds distinct on issues in the older form, since the checker
cannot choose the replacement. See
`design@model@record-migration-window`.

## When should a heading register become a directory? `subject:heading-register-two-shapes`

A heading register keeps its entries as identified headings. Goals use
this shape, and so does a custom register declared with it. A short
collection reads best as one file. A long one can move to a directory
of the same name, whose README.md introduces the documents holding the
entries. A citation of the register names it in either shape, as
explained in `design@model@register-home-reference`.

### Two homes let a reader act on half the register

If goals.md survived beside goals/, a contributor finding one of them
would have no reason to look for the other. A new goal could land in
either. Require exactly one form for each component or location, and a README
in the directory form.

### An unlisted document is one nobody finds

The README links every document of the collection in reading order.
Report one it omits as well as a link that leads nowhere. Check the
documents in the walk, so an ignored scratch file needs no link. A link
inside a code example illustrates the syntax and lists nothing. A path
in backticks is a reference in prose and does not count as a row either.
For the accepted link forms see `design@check@links-are-navigation-rows`.

The README itself defines no entry. An entry recorded there would
compete with the documents it introduces, which is the confusion
splitting was meant to end.

### Recognise the home by its owner

A definition counts when it sits in the home belonging to that anchor.
Matching file names by their ending would accept an identifier in any
document that happened to end in goals.md, including one inside a plan.

### Design and grounding use another arrangement

Their entries are subjects organised in nested areas, under
`design@knowledge@design-navigation`, which also explains why a design
register starts as a directory. Their maps list areas by citation. See
`design@model@establish-subject-structure` for how a map is read.

## What if a reader sees a declaration the tools silently ignore? `subject:labelled-lists-checked`

A contributor leaves a dependency in an old list under a bold “Relies on”
label. The reference resolves, so everything looks in order. A reverse
lookup never mentions it, because declared reliance is now written as
a bullet where the argument uses the premise. The next person to change that
premise trusts an incomplete answer.

### Report the retired labels wherever they survive

Look for the old labels for reliance and scope in every Markdown
document. A list can outlive the entry it described. Report a near
spelling too when it introduces a list. The same words in an ordinary
sentence declare nothing and pass. The author decides which relationships
still hold and explains scope in prose.

### Check the same observations readers receive

Judge current claims from the model's own reading. Report a malformed
bullet, a premise the same source names twice and a claim that names its
own source. The reference check separately establishes whether
the target exists.

- `relies-on` `design@model@relies-on-list`
  Two declarations can use the same premise. Detecting a duplicate
  requires knowing which declaration each bullet belongs to.

### What a pass leaves unanswered

A well-formed claim can still be mistaken, and a premise can go
undeclared. The check also reads claims only in subject registers.
A bullet copied into an issue looks the same to a person and counts there
as an ordinary citation.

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
had failed to show.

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
