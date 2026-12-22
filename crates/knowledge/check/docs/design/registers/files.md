# Issue identity, grouping and classification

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
