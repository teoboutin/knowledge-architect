# Model design: Register listings

## What should a list of entries cost the people who edit them? `subject:a-file-register-index-is-rows`

A contributor looking for an existing issue wants to scan titles and kinds.
Filenames alone give little of that. We used to commit a generated table in
every such register, so that anyone could browse it without running a tool.

### Unrelated work met in the same file

Two branches that each opened an issue both changed the table. Reordering
two such commits conflicted at each of them, as a test of the history
commands showed. In a sample of a hundred commits, 18 had touched at least
one of these listings. That counts edits and says nothing about how many
conflicts people met.

The benefit was small beside this. The entries sit in the same directory,
and anyone able to work on the project can run the tool. `show` now derives
the list from the entries when someone asks, with paths, titles and the
metadata the register declares.

### Why keep other generated files?

The same argument does not retire every copy. An agent receives AGENTS.md
before it has built anything. The collections of principles and assumptions
let a person read a whole set in an editor.
`design@knowledge@project-map` compares what each of these brings to its
reader. A register whose readers had no access to the tool could
justify a committed list again.

### The old filename stays reserved

A listing left behind by an upgrade is a Markdown file in a directory where
every Markdown file is an entry. Without a reservation, yesterday's table
becomes an issue called “index”. The path index.md at the root of a file or
plan register therefore never holds an entry. The checker reports a file
there, except during the window of `design@model@record-migration-window`,
and nothing regenerates it. The reservation follows the declared
registers, so an index.md elsewhere is an ordinary document.

### Remove a listing only when Git still has it

`migration registers --apply` removes listings that are committed and
unchanged. It ignores whether the table was up to date, since Git keeps it
either way. Checking it against a rebuilt table would have preserved the
old generator just to recognise its output, and refused exactly the stale
listings nobody wants. A file with local changes, or one whose state Git has
been told to hide, may hold the only copy of something. Leave that for
a person to inspect.

## List what contributors wrote, even when it is not yet valid `subject:index-rows-from-walked-entries`

A contributor repairing a register needs to see the entry that is broken.
Two issues can claim one identifier, a heading can lack its slug and a
file can sit in a group nobody declared. Building the list from resolved
identifiers would drop or merge precisely these.

### Start from the files

Take each entry from the document that holds it. Keep both halves of
a duplicate. Show a missing title or a missing value as missing, because
an empty cell could be read as something the author chose. A group is the
directory an entry sits in, whether or not the register declares it, and
a declared group with no entries contributes nothing. Report a document
whose headings could not be read, since its entries are absent from
the count.

A list like this describes what is there. Whether the entries are acceptable
is the checker's question, and the two should agree on what they found.

### What these observations are for

A list that includes broken entries helps someone repair them. It is a poor
basis for exploring the project, since a reader cannot tell what else
the damage hides. `principle@validate-before-exploration` asks for a sound
record before that use, and `design@query@inventory-before-validation` says
where `show` still differs. The model should keep supplying the complete
observations to diagnostics when that changes.
