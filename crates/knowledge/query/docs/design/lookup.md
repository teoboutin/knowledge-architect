# Finding entries and their uses

## What should opening a register show? `subject:inventory-before-validation`

Before describing a new problem, a contributor wants to see whether
an issue already covers it. A maintainer about to change a component wants
the titles of its design in the order the author gave them. Both can name
the register. For some time `klarch show` answered with its location and
the passages citing it, and left them to look through the directory.

### List each entry where it was written

Give the title, the citation and the source location of every entry,
with any metadata its register declares. Say that a title or a value is
missing, because a blank could pass for the author's choice. The model
supplies these observations, as described in
`design@model@index-rows-from-walked-entries`.

Give the path where the file changes and then only the line, as `:42`.
Every line used to repeat the path, although all the headings of an area
are in one file. In December 2026 the outlines of our design registers
took 270 kB that way and 153 kB without the repetition, and a harness
cuts a long result short. The cost is that someone who filters the
output gets lines without their file. The citation beside an entry still
opens it. A heading inside a subject has no citation, so the reader has to
go back to the whole outline to see which subject and file it is in.

### Follow the author's order in an explanatory register

An area can hold an introduction and no subjects yet. A list of subjects
would leave it out along with the conventions it explains. The outline
of such a register therefore includes every area in the order of the maps
and begins with the opening of the register. Under each subject it shows
the internal headings with their marks, since these can reveal a concern
the title never mentions. We put the same revealing heading under a vague
title in three registers. While only design showed it, someone scanning
grounding or a project's own register had no reason to open that subject.

Opening an area prints its own text after the introductions around it.
`design@knowledge@reading-in-context` explains what each reader needs.

### Show the introductions of a heading register between its titles

The list of goals used to leave out everything around them. A reader could
go through all the titles and never learn that one purpose yields to
another, or that a group is meant to be usable on its own. The owner
suggested showing the introductions here,
because reading the goals is important. They stand where the author wrote
them, by the rules of `design@model@shared-text-of-a-heading-register`.

With the introductions the answer looks like the register itself. A line
at the top says that it lists titles and names the file to read. It comes
first because a harness that shortens a long result can drop the end.

A design register still gives its own opening and only the titles of its
areas. Its areas are many and one lookup reaches each introduction.

### Summarise when the question spans every component

`klarch show 'register@*@design'` gives the home and the number of entries
for each component. Listing them all would hand several hundred titles
to someone who is still choosing where to look. In both forms the passages
citing the register follow the listing. Someone retiring a register can
then find the readers who were being sent there.

### Leave the repair of a register to the checker

- `relies-on` `principle@validate-before-exploration`

These listings were once meant to help someone repair a register, and
each kind of register answered differently over damage. A broken
component was marked in one, and an unreadable issue vanished from a
search in another. Now no listing answers until the first three phases
of the check pass, and the checker names every place to repair.

The refusal gives the first finding with its repair. A frequent cause
is harmless, a file deleted or moved and not yet staged. A deleted file
cites nothing, so lookups could ignore it, but they would then accept a
tree that `check` stops at, to save one `git add`.

A missing title or value is still marked, because those phases accept it.

## How does someone find an entry they cannot name? `subject:list-finds-what-show-reads`

A contributor meets a symptom, or is about to choose an exit code, and wants to know what the record says about it.
`show` needs a citation. Only issues had a search by title, `klarch issues`. For a design people used `grep`, and
in about 25 days of saved sessions up to December 2026 `grep` on `subject:` appeared 646 times. The count includes quoted
text, so take it as an order of magnitude.

### List finds, show reads

`klarch list` serves every register. It prints titles and nothing of the text, and each row begins with the citation that
`show` takes. The outline that `show` gives of one register is for a reader who wants its order and its introductions.

`klarch list` replaces `klarch anchors` and `klarch issues`. Klarch had gathered many direct subcommands, which made its
help hard to navigate, so one command finds titles and one reads. We could have repaired the search of `issues` alone, which
left design without one. Listing through `show` would have made
its answer sometimes a text and sometimes an inventory.

The old names have no alias. The owner remarked that these commands are mostly for agents, who "only learn about it fresh in each session from
documentation", so such a change "never breaks anyone's habits". What can still hold an old name is a project's own instructions or scripts,
which the changelog asks to update. See `issue@methodology@writing-tools-for-agents`.

### Look for each word on its own

`klarch issues` joined its words into one phrase, so two words that a title has in another order found nothing. That
reads as "nobody has reported this". Each word now has to occur somewhere in the title or the identifier.

In a register of subjects a heading can reveal what the title does not say, as the outline explains above. So a heading can supply the words
that the title lacks. It is printed under its subject, or the row would look like a mistake. One heading has to have
them all, because words spread over a long subject say little. The text below the headings is not searched. For a question about a subject,
rather than about titles, there is `design@query@search-ranks-by-words`.

### Refuse a name that does not exist

`klarch issues` took a first word that named a component as a restriction, and any other as text. A misspelled
component then looked like an answer. The component has an option now, `--in`. An unknown register,
component, kind or group is refused with the names that exist.

Somebody used to the old command can still give the component as a word. A title need not name its component, so the
answer can be empty, or a part that looks complete. A note on stderr then gives the option. Matching words against the component as well would flood a search for `check` or `history`.

### Keep the list short enough to read

A harness shows only the first 2 kB of a long result. The list of our 200 issues was 69 kB, more than half of it spaces that lined the
columns up with the longest title. The rows have no columns now, the kind of an issue stands once above its rows, and a closing
count tells a reader whether the list is whole. All titles of a large register are still too long for one result here, about 41 kB for our 446 design
subjects, so search by words or component.

Each row also gave the date of the last change until 0.13. The record names no use for it, and the owner proposed to remove it: "it serves nothing", and
it takes room in the context of whoever reads the list. `git log` gives the date of one issue.

## When may a lookup leave part of an entry out? `subject:show-prints-whole-unless-asked-without-supplement`

Someone repairing a defect opens the issue and needs the steps that
reproduce it. Someone else is scanning a dozen issues for the one that
affects their change. The second reader would gladly skip the logs. If the
first never sees them, the repair starts from a guess.

### Print the whole entry by default

A shorter default with a notice at the end would rely on the person
repairing the defect to read the notice and ask again. The person scanning
loses only some time when they receive too much. The two mistakes have
such different costs that the reader who wants less has to ask for it.

When we introduced the option, many instructions also told agents to open
an entry with `show` in order to read all of it. A new default would have
changed what each of them meant without touching its text.

### Say what the shorter reading omits

`show --without-supplement` stops an issue at its `## Supplement`
heading. In place of the rest it gives the number of words, the references
they contain and the command that prints everything. The references matter
because a citation in the omitted part may be the very reason the issue
came up in a search. Without them the reader sees no connection and may
dismiss it.

Only an issue can have a supplement. Every other entry prints whole with or
without the option. So does an issue opened by its path, which is a request
for the file. What an author can safely put there is explained in
`design@methodology@an-issue-supplement-holds-what-no-verdict-needs`.

## What if the reader wants the uses and not the text? `subject:show-references-without-the-text`

On 26 December 2026 a reviewer asked what cites each of the 48 files of a change. `show` answered with about a megabyte, since it prints a file
before the places that cite it. A harness that shortens long output drops the end, which was the part they wanted. They went
back to `git grep`. That finds a citation as it is written, and misses one written with `*` for every component.

### Leave the text out when asked, and give the same uses

`show --references-only` prints for each reference the first line of its ordinary answer, which for an entry or a file says where it is, and what cites it. The references are those of the ordinary answer,
which stays as it was: someone who opens an entry to read it must not miss the text, as in
`design@query@show-prints-whole-unless-asked-without-supplement`.

The option takes citations. Finding which entries a branch changed is
`issue@query@no-command-lists-the-standing-entries-citing-a-set-of-entries`.

### Printing the uses first would hide the text

That would serve both readers with one form. It would put a list of places before the explanation that
most lookups are for.

## Can one lookup answer for several entries? `subject:show-several-references`

Someone reading into a change often holds three or four citations at once. `show` used to take one, so agents
wrote a loop or repeated the command. In about 25 days of saved sessions up to December 2026, 5,010 shell calls used
`klarch show`. A loop appeared in 1,467 of them, and 1,018 named the command more than once. A script counted them,
quoted text included, so take the numbers as orders of magnitude. Each lookup read the whole project again, in
about half a second here.

### Give each entry the answer it gets alone

The answers follow in the order asked, each exactly as a separate call prints it. Entries of one area
therefore repeat its introduction. Printing it once would make an answer depend on its neighbours, and a reader who
goes straight to the third entry could miss the conditions around it. `klarch partition --bodies` prints shared
introductions once, for someone who reads a whole portion.

### Refuse a malformed citation before the first answer

A long answer followed by a refusal looks like a success to someone who reads the beginning, and the
answers after the typing mistake would be missing. So every citation is read first. This differs from `klarch id`, where a malformed name
is one of the answers and the others follow.

A citation that names nothing is an answer. It says so in its place, the others are printed, and the exit is 1.

## What if a citation names nothing? `subject:say-where-a-missing-identifier-exists`

We rename and split components. A citation in an old report then often has the right identifier under the wrong
component, and the reader learned only that it resolves to nothing. A script found that answer in about 70 calls
of 25 days of saved sessions, up to December 2026.

### Give the entries that have the identifier

`show` lists the citation of each, of any kind, from the same table as `klarch id`. An issue that became a design of the same name can
be found this way too. If the component itself is unknown, it says so, since the identifier may then be fine.

### Leave it to the reader to open one

Two components can use one identifier for different subjects. Printing the other entry would answer a question
nobody asked, and a script would take it for the entry it named. So the exit stays 1.

## Which arguments use this premise? `subject:reverse-lookup`

A maintainer has to correct a finding and wants to know what was built on
it. A plain list of files and lines would make them open every passage to
learn which ones matter, even where the author had already declared that
the argument depends on it.

### Separate declared uses from other citations

- `relies-on` `design@knowledge@direct-reliance`

`klarch show` first lists the passages that declare reliance on the entry,
each with its title, its citation and any explanation the author gave.
A principle inside a subject can make a narrower claim than the subject,
so the answer names the principle as the source and gives the enclosing
subject beside it.

The remaining citations follow with their locations. One may be an example
and another a dependence nobody declared, so they still deserve a look.
Each location comes after the citation of the subject, issue or other entry it is in, so a reader
can tell which explanations to open. Before that, people wrote scripts that looked for the heading above each
line. If a principle inside a subject holds the citation, it is the one named, as above.
Titles would help to choose too, but some entries have dozens of references. A place in no entry,
such as a Rust comment or a handbook page, stands alone.
A subject can declare its reliance in one place and cite the same entry in
a comparison elsewhere. Only the declaration itself moves to the first
list, and the comparison stays visible in the second.

### Bring the uses of what a subject defines

A subject can hold a principle or an assumption, and whoever relies on that cites it by its own name. `klarch show` of the subject used to leave
these uses out without a word. In December 2026 our own study of past corrections took two designs for unlinked that way, although one declared its
reliance on a principle of the other. The uses of each principle and assumption inside now follow those of the subject, under its citation. In the other
direction nothing is added. Who changes only the principle can start from there.

### Read an empty answer as a limit of the search

“Referenced by nothing” means that we found no citation of the entry.
A file that a `[walk]` row excludes can still hold one, and an argument
can depend on the entry in words alone.

A citation written for every component counts for each of them. Someone
moving one README.md would otherwise be told that nothing mentions
it, while an instruction about every component's README does. Both the
homes of registers and the paths of files are found this way. A file that
belongs to a nested component counts for that component alone, as
`design@model@generic-anchor-names-every-component-copy` has it.

### List the places that no check reads apart

When the gates moved to other systems, a list of the texts to
revise was taken from `show`. It missed comments in `ci.yml` and `rust-toolchain.toml` that the work had
made false, and four reviewers found them with `grep`. The walk reads the comments of both formats now, per
`design@model@comments-of-configuration-files`. A shell script or a `.gitattributes` can hold a citation too, so the references end with the places that the walk still does not read. The script of a CI step
is one, since YAML holds it as a string. A comment in a TOML file is not, and stands among the ordinary references.

They have a heading of their own because `check` does not resolve them. After a rename it says nothing, so
whoever changes the entry has to look at them now. We do not know the language of such a file, so any word that has
the form of a citation counts, also inside a string. A wrong match costs a glance.

Material of working documents and saved discussions are left out. They hold dozens of old citations, and nobody
updates them. Files under a `[walk]` row are left out as well, because a project excludes them on purpose. Ours
hold the tests and their mock projects.

### Keep the answer usable by another display

A graphical reader could link to the source and to its enclosing subject
separately. If the query returned one line of text, that program would have
to parse it or repeat the search. `ReverseIndex` therefore returns the
identities, titles, locations and explanations as separate values, and the
terminal output is one way to arrange them.

The query also decides which kinds of entry can be relied upon. In the
first version the command line made that decision. A second display that
forgot to make it would have reported no dependants at all.

The rest of `show` returns text for each reference, and says beside it whether the reference named
something. Nobody has needed the parts of an entry apart.

### Refuse when a source could not be read

- `relies-on` `principle@validate-before-exploration`

We used to answer because whatever a lookup prints does exist. That
is true of each location and says nothing about the list. With one of two
citing files unreadable, `show` listed the other and exited normally. With
the only one unreadable it reported that nothing referred to the entry.

Every command that answers from the record now calls the function of the
model that runs the first three phases of the check. If they find
something, wherever it is, the command prints no answer, exits with 2
and sends the reader to the checker. A damaged file in an unrelated
component stops it too, since that file could hold the missing citation.

### Warn when a citation names nothing

After a subject is renamed, a passage that still cites the old name is
missing from the references of the new one. The lookup answers and says first,
on stderr, how many citations of the record name nothing, with the first three places.
Someone going through the passages to revisit can then open each entry.
`design@knowledge@validity-for-exploration` explains why we do not refuse.

The warning is the same for every question. We could have shown only the broken
citations that resemble the reference asked for, but nobody can tell what a
broken citation was meant for. The exit code does not change, so a script that
tests it sees no difference. A program that calls the library finds the citations in `Answer::broken`.

## What does a path show when it names no file of one component? `subject:show-a-path-of-every-component`

A contributor meets `path@*@README.md` in an instruction and wants to know
which files it speaks about. The lookup used to answer that no anchor was
named `*`, although the checker accepts the citation.

- `relies-on` `design@model@generic-anchor-names-every-component-copy`

### List the copies and who cites them together

Name each component that has the file, with the citation that opens its copy.
Printing the text of every copy could bury the reader in twenty documents
they did not ask for. The passages listed below are those that use the
generic form. The ones that name a single copy appear when that copy
is opened.

### Refuse what the checker refuses

The answer comes from the same resolver, so a path no component has is
a negative answer with the checker's explanation.

### For a path elsewhere, list who cites it

- `relies-on` `design@model@escape-anchor-elsewhere`

`path@elsewhere@tokio/src/lib.rs` names a file this project does not hold.
`show` used to call `elsewhere` an unknown anchor, although the checker
accepts it. There is nothing to print, but someone checking what we say
about another project wants the passages that cite its file. They are the
whole answer. If there are none, the exit is 1, since nothing here can
tell whether the path is right.

## What does `show` answer for a path that `check` refuses? `subject:show-refuses-what-check-refuses`

A file has one citation, through the closest component above it, per `design@check@deepest-anchor-wins`. A register or a working document is cited as such and
not by its path. Git prints paths from the root of the repository, so someone who looks a file up from there often names it in a form that `check` refuses.

### Give the same refusal, with the citation to use

Until 26 December 2026 `show` printed the file and said that nothing referred to it, with exit status 0. In a project that passes the check no
citation that `check` reads has that form, so the answer was wrong for every file that something cites. A reviewer met it with a file that an open issue
names.

The answer now comes from the resolver of the checker, with its words, as for a path at `*`. See `design@model@cause-words-in-the-resolver`. The refusal gives the citation, so a second
call finds the file and its references.

Printing the file under the right citation would save that call. The answer would then be headed by another name than the one asked for, and
a register would be printed as a file or as a list, depending on how the reader spelled it.

## Is this name already taken? `subject:id-lookup-command`

A contributor wants to call a new subject `stale-cache-entry`. `show` can
only answer for a complete citation, so they would have to guess every kind
and component in which the name might exist.

### List every match and let the reader judge

`klarch id` takes names on their own, several at a time. For each it
prints the citation of every entry with that name, whatever its kind or
component, or says that the name is free.

Whether a match is a conflict depends on what is being named. Two
components can each have a subject of that name, and an issue can share it
with a design. A command that applied one of these rules would answer
wrongly for the others. Components and locations are places where
entries live and have no entry of their own, so a free name may still be
the name of a component.

### Refuse to call a name free when a source is missing

- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `principle@one-computation-per-answer`

An unreadable file could define the name. The command therefore requires
the first three phases of the check to succeed and exits with 2 otherwise.
It looks in the same table of entries as the checker, so a name reported
free is not one the checker already knows.

#### A name can be free and already cited

Someone may have cited a subject that nobody has written yet, or kept
citing one that was renamed. `id` calls that name free, since nothing defines it.
A new entry under the name would then receive citations meant for something else.
The warning on broken citations comes with the answer, and `klarch check` names each of them.

### A malformed name is one answer among several

`Cache`, which breaks the naming rule, gets its own line and the other
names are still answered. The exit is then 1, as for a name in use. Someone
who pastes a complete citation is told to give only its last part. See
`design@cli@exit-code-ladder`.

## Where does each component keep its records? `subject:where-each-component-keeps-its-records`

The map in AGENTS.md tells a newcomer what each component is for. It
describes the tree it was generated from. After moving a component, or on
an unfamiliar branch, a contributor needs to know which names citations
accept here and where each register is kept.

### Compute the names as the checker does

- `relies-on` `principle@one-computation-per-answer`

`klarch list` without a register works out the components and locations from the
manifest and the files with the same code as the checker. A name it lists
is therefore one that a citation can use. It keeps the order and the
descriptions of the map, which `design@knowledge@project-map` explains, so
that a reader can move from one to the other. Working documents are entries of
a register, and `klarch list work` gives them.

### Say once what holds for every component

The command was called `anchors`, our own word for what a reader calls a component. It gave the path of every
register of every component, 79 lines for 19 names here, though each component keeps them at the same
places. The register lines also cut through the drawn tree. Of some 400 recorded uses, by a rough
count, about 170 went straight to `grep` to find one component.

There is now one line for each, and the last lines give the places of the registers that every component carries. A line gives
the path of any other register, such as the working documents of the root, and of one kept elsewhere. The number of entries tells a reader where there is something to read. `list` took this over so that one
command answers what exists, as `design@query@list-finds-what-show-reads` explains.

### Show where a first entry would go

A component without open issues may have no issue directory, because Git
keeps no empty ones. Reporting nothing would suggest that issues have no
place there. `klarch list issue --in <component>` begins with the declared
destination, also when the list is empty.

When a home that must already exist is absent, such as a component's
design, the command refuses like every lookup. The checker names
the path where it expects the home.

The printed form may change between versions, as
`design@knowledge-architect@printed-output-internal-unless-named` explains.
