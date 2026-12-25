# Commit messages

## Why does `reword` take its messages from files? `subject:reword-takes-each-message-from-a-file`

A shell changes text on its way into a command. In December 2026 backticks inside a new message were
run as a command twice, and the damaged messages had to be replaced again.

### The message is the file, byte for byte

`reword` takes one file for each commit. It keeps lines that begin with `#`, which an editor's
clean-up would remove.

It also keeps a mistake in the file. `git log --format=%B` adds a line feed, per
`grounding@version-control@commit-messages`. If you save a message that way to edit it, it
gains a blank line at its end. That happened to a whole series on 7 December, and only a
diff made by hand showed it. The plan now counts such lines. Take the text from `git cat-file commit`, or
remove the last line.

The tool these commands come from trimmed the end of a message. We keep the file as given.
Nobody is known to have weighed the two.

### Editing in place is not settled

Agents mostly change a message rather than write one. More than half of the calls we looked at also ran
a script over the old text. The tool these commands come from had options for that. The owner
agreed to leave them out of the first version, and thinks "at least filter and
replace would actually be useful to agents". See
`issue@history@the-dropped-options-of-reword-wait-for-triage`.

### What it refuses

- An empty message, as `git commit` does.
- The message the commit already has. It usually means a wrong file or a
  second run.
- A NUL byte, which Git cannot store.
- Text in another encoding, per `design@history@messages-in-another-encoding`.

- `relies-on` `grounding@version-control@commit-messages`

## What if a message is not in UTF-8? `subject:messages-in-another-encoding`

A commit says which encoding its message is in, and UTF-8 if it says nothing. A
message in another one would show as `thÃ©` where someone wrote `thé`, for every reader from then
on. We know of no project that met this. An editor that saves in Latin-1 is enough
to cause it.

### Refuse rather than convert

`git commit` converts such bytes as if they were Latin-1, which is wrong for any other
encoding. A real conversion needs a table for every encoding. So `reword` refuses a file that is
not valid UTF-8 and names the first bad byte. It refuses a commit that declares
another encoding, since the file does not say what it is in.

### Joining two messages

A gather joins the messages of its commits, and `squash!` adds one to another. If the two
commits declare different encodings, the text is refused unless it is plain ASCII. To get
past it, name a commit in UTF-8 with `--anchor` and give the
message with `--message-file`.

Declarations are believed. `latin1` and `ISO-8859-1` count as different.

## Where does a gathered commit go, and what does it say? `subject:a-gather-sits-at-its-anchor`

### Naming the commits

`squash-scattered` takes two commits or more and puts one where the oldest was. Its
message is all of theirs, oldest first. `--anchor`, `--message-file` and
`--keep-anchor-message` choose otherwise. These defaults were an agent's proposal. Nobody
weighed them further.

One author's name survives, per
`issue@history@gathering-commits-of-two-authors-keeps-one`.

### Folding what `git commit --fixup` made

`--fixups` finds the commits whose subject begins with `fixup!`, `squash!` or
`amend!` and folds each into its target, as `git rebase --autosquash` does.
`path@history@tests/autosquash.rs` compares the two case by case. We depart from Git
in two places.

- The body of a `squash!` keeps its lines that begin with `#`.
- A fixup with no earlier target is refused. Git leaves it as an ordinary commit
  and says nothing.

The owner first asked whether a short Git command would do. It would need an
editor variable that harnesses refuse, and before 2.44 it folds nothing without
`-i`, per `grounding@version-control@rebase-behaviour`. A conflict also leaves it halfway.
