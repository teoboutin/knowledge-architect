# Commit messages

## Where does `reword` take a new message from? `subject:reword-takes-a-file-a-filter-or-a-replacement`

A shell changes text on its way into a command. In December 2026 backticks inside a new message were
run as a command twice, and the damaged messages had to be replaced again.

### The message is the file, byte for byte

A new message comes from a file, one for each commit. `reword` keeps lines that begin with `#`, which an editor's
clean-up would remove.

It also keeps a mistake in the file. `git log --format=%B` adds a line feed, per
`grounding@version-control@a-commit-message-can-change-when-read-or-written`. If you save a message that way to edit it, it
gains a blank line at its end. That happened to a whole series on 7 December, and only a
diff made by hand showed it. The plan now counts such lines. Take the text from `git cat-file commit`, or
remove the last line.

The tool these commands come from trimmed the end of a message. We keep the file as given.
Nobody is known to have weighed the two.

### Editing the message that is there

Agents mostly change a message rather than write one. In December 2026, 157 of 275 calls also ran
a script over the old text, and one such script added the blank lines above. The owner thought
that "at least filter and replace would actually be useful to agents". So `reword` has both, with
the meaning they had in the tool these commands come from.

- `--replace <old> <new>` wants the text exactly once in each named message. With none or two,
  nobody can tell what was meant, and the whole call is refused.
- `--filter <command>` covers the rest, such as a pattern or a text that stands there twice. A filter
  that fails refuses the call. What it prints is kept byte for byte, as a file is. The old tool
  trimmed the end.

The filter runs for the plan and again for `--apply`. One that gives another answer the
second time writes a message that the first plan did not show.

Both take their text from the command line, where the shell runs what stands between backticks. A
damaged old text is not found. A damaged new one goes into the message, and the plan shows
at most that a line changed. Single quotes prevent it for `--replace`. A filter passes through a second
shell, which runs backticks in the double quotes inside them. Put such text in a file, and use
`--message-for` or a filter like `sed -f <file>`. That is also why we
have no option for a whole message on the command line.

The other options of the old tool wait in
`issue@history@the-dropped-options-of-reword-wait-for-triage`.

### What it refuses

- An empty message, as `git commit` does.
- The message the commit already has. It usually means a wrong file, a filter that found nothing
  or a second run.
- A NUL byte, which Git cannot store.
- Text in another encoding, per `design@history@messages-in-another-encoding`.

- `relies-on` `grounding@version-control@a-commit-message-can-change-when-read-or-written`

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

### Only one author stays

A commit has one author, and the new one takes that of the anchor, or of the target of a fixup. `git rebase`
does the same and says nothing. The plan names each author who drops out, by name and email.

    author dropped: B <b@example.org>, as A <a@example.org> stays the author

We write no `Co-authored-by` line. Whoever gathers can tell whether the other person should be credited, and
can say so with `--message-file` or a later `reword`.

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
