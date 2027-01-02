# Check design: Generated files and fixes

Some committed files are computed from others. The handbook with its
AGENTS.md, the collections of principles and assumptions, the assembled
changelog and the files an extension declares can all be written again
from their sources. These subjects explain who writes them, what may be
lost when they do and how a contributor finds out that one is out of date.

Two inputs decide the content. Most of these files depend on the project
alone, as `design@check@generated-files-are-pure` explains. The handbook also
depends on the methods bundled with the tool.

## Every command must agree on what is generated `subject:one-list-of-generated-files`

A contributor runs `generate`, sees it succeed and then watches `check`
report a file that `generate` never mentioned. That happens as soon as
two commands keep their own idea of which files are generated. Take the
destinations and their exact contents from one function. `generate`, its
staged form and `check --fix` call it. The check compares against the same
generators, and the history commands receive the list through
`design@check@history-gets-generated-files-from-the-checker`.

### The list must exist before the documents are read

A generated file repeats claims that belong to its sources. If the walk read
it, one principle would be defined twice. An extension therefore names
its paths before the walk and supplies their contents later, once the model
is sound. See `design@check@an-extension-plugs-in-through-phased-hooks`.
The assembled changelog works the same way. Its path comes from the
manifest, and its text from the parsed changelogs, when at least two crates
have one (`design@model@assembled-changelog-from-two-crates`).

### One destination has one owner

Two generators writing the same path would undo each other on every run.
The tool checks for collisions with its own outputs. Two extensions
can still declare the same path. Different texts then fail the write
check against the first generator's bytes. Authors of extensions must
coordinate their destinations.

The collections of principles and
assumptions sit at paths where projects used to keep registers they wrote
by hand. Write there only over a file that opens with our notice. This
matters most when history is replayed, since an old commit can still hold
the handwritten register. See `design@model@principles-and-assumptions-read-once-for-every-reader`.

### A page that no longer belongs is part of the edition

Renaming a method leaves its former page behind, where a reader can still
find it and follow it. A list of files to write cannot express that. For the
handbook the edition therefore includes the pages to remove, which are the
files in its directory that no source produces. Nothing is removed unless
the whole new edition could be assembled.

## Replayed commits need their own generated files `subject:history-gets-generated-files-from-the-checker`

Someone reorders two commits that each changed a different crate's
changelog. The sources merge cleanly, but the assembled changelog conflicts at both
steps. Even without a conflict, the merged text can differ from what the
sources of that commit produce, and whoever opens it finds a wrong file. The history commands
need to know what each new commit should contain.

### The answer has to come from the checker

`generated_files_of_commit` in `path@check@src/commands/history/tree.rs` reads
a commit from Git objects and returns the path and contents of the files it
should contain, by the same list as every other writer. The model alone
cannot answer, because extensions join the list in the checker. The history commands write each merged tree as a commit that no
branch points to before they ask, so an extension sees an ordinary commit.

The history crate knows nothing of projects. It offers a hook, and `cli`
connects the two and translates paths when a project sits below the root
of its repository. See
`design@history@moving-or-folding-commits-writes-generated-files-again`.

- `relies-on` `design@check@one-list-of-generated-files`
- `relies-on` `design@history@moving-or-folding-commits-writes-generated-files-again`

### A replay leaves the handbook as the commits had it

Regenerating the handbook in an old commit would replace the methods its
contributors read with today's. The function returns no handbook page for
a commit. Two consequences reach someone rewriting a branch. A conflict in
AGENTS.md or a page is never resolved for them, so the command refuses and
leaves the rebase to be done by hand. And when a replay combines changes
to handbook sources, the merged pages can disagree with them. `commits`
accepts that, as
`design@check@an-old-commit-keeps-its-own-handbook` explains. Run `check` at
the end and regenerate there.

### Refusing differs from failing

A commit whose record is incomplete, or whose changelog cannot be read, is
refused for the same reason that every writer refuses it. Git failing to
read an object is reported apart from that, because the remedy is
different. A commit with no manifest is no project and has no generated files.

- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `design@model@assembled-changelog-written-only-if-nothing-is-lost`

## A fresh clone should pass before anyone edits it `subject:generated-text-compared-without-line-endings`

Git for Windows normally converts line endings on checkout. A file committed
with LF arrives with CRLF. Comparing bytes would report every generated file
as out of date in a clone where nobody has touched anything. The test
`a_clone_that_converts_line_endings_holds_current_generated_files` in
`path@testing@tests/check_outcome/generated.rs` reproduces such a clone.

### Whoever asks whether a file is current gets one answer

Ignore the difference between CRLF and LF in the check, in `check --fix` and
in the warning that `generate --staged` prints about a working copy. If only
the check were tolerant, the fix would rewrite a file the check had just
accepted. They all use `current` in `path@check@src/currency.rs`.

- `relies-on` `principle@one-computation-per-answer`

### A command asked to write still writes exact bytes

`generate` answers a request to produce the files. It writes LF wherever
the bytes differ, so in the clone above it rewrites every one of them. Entries
staged by `generate --staged` are exact too, so a commit holds the same
bytes whatever machine made it. See `design@check@generate-staged-writes-only-the-index`.

- `relies-on` `design@check@generate-staged-writes-only-the-index`

The cost is that a file whose line endings alone have drifted is never
reported. We could instead have asked every project to declare its
line endings to Git. A new clone would then fail until somebody had done so.

## What can regeneration replace? `subject:regeneration-discards-hand-edits`

A contributor improves a sentence in a handbook page, runs the check and is
told to regenerate. If they do, the sentence is gone. The file could be
reproduced, but their words existed nowhere else. We once argued that
writing a generated file could destroy nothing. That holds for what the
generator wrote and fails for what a person added.

### Warn while the edit still exists

The difference alone does not say whether the sources moved on or somebody
edited the page. The check reports both as out of date. For the handbook it
first tells the reader to move any direct edit into the sources, and in
a staged check to stage those sources too. The catalogue in AGENTS.md also says
that the pages are generated, since someone about to edit one has no reason
to look for advice about sources.

`generate` and `check --fix` themselves do not pause. We left that open
because telling an edit from an ordinary stale page would cost every
routine regeneration, and we do not know how often work is lost. See
`issue@check@regeneration-can-delete-handbook-edits`.

### A stray file in one of our directories is removed

Everything in the handbook directory and in the directories of agent
definitions belongs to the generator. A note or a data file
left there is reported as belonging to no page, and `generate` or
`check --fix` then deletes it. This includes a file Git has never tracked,
whose contents Git cannot recover. A file Git ignores is not listed and
stays. Keep working files elsewhere.

### Look with the check, write with the command

`generate` has no preview. The check already compares every file without
writing and names the first line that differs. A preview would answer that
question a second time. It could earn its place for another task, such as
examining a large change of the methods before accepting it, and could
share the comparison. `generate` names each file it rewrites and leaves
the others untouched.

### Refuse before the first write

A generated path can lead somewhere else. Writing through a symbolic link
changes the file at its other end. Check every destination first, along with
the conditions of `design@model@assembled-changelog-written-only-if-nothing-is-lost` for the
assembled changelog, and write nothing if one fails.

- `relies-on` `design@model@assembled-changelog-written-only-if-nothing-is-lost`

An extension or the changelog setting can also name a directory that does not exist.
That is more likely a misspelling than a request to create one, so it
is refused. The directories of the handbook and of agent definitions are the exception. The project has
declared that layout, and a clone that lost them needs them back.

### Leave a readable entry point if writing stops

Replace each handbook page as a whole, so an interruption never leaves half
a page. Write the chapters before the pages that link to them, AGENTS.md last,
and remove retired pages at the end. A run that stops early can leave a mixture
of editions, but the entry point does not yet send readers to a page
that was never written.

## Commit one change while another is still in progress `subject:generate-staged-writes-only-the-index`

A contributor has finished one edit to a handbook source and staged it, with
a second edit still unfinished in the same file. The commit needs a page
that contains the first edit alone. `generate` would produce a page with both.
Without another command they would have to write the page by hand or move their
unfinished work away.

### Compute from the index and write to the index

`generate --staged` generates from the tree Git would commit, described in
`design@check@staged-tree-source`, and updates the staged copies alone.
Afterwards `check --staged` finds every generated file current.
The working files are untouched, including a retired page that still holds
an edit.

Writing the staged version into the working file would fail twice. That
file would no longer match the working sources, and the index would still
need staging.

### Change all the entries or none

A partly updated index could be committed. Refuse a staged tree whose record
is incomplete and a destination that is a link, a submodule or a directory.
Refuse a generated file that Git ignores too. Git would accept it, and the next
check would stop because it is both tracked and ignored.
Then submit every change to Git in one operation. If another process holds
the index lock, the index stays as it was. The doc comment of
`stage_generated` in `path@git@src/snapshot.rs` describes what an interruption
can leave behind.

### Why `check --fix` does not do this

A safe fix never touches Git, under `design@check@safe-fix-definition`. Here
the contributor has asked for exactly that, and the destination comes from
the command. No finding or extension can request it. The staged copy can
still hold a direct edit found nowhere else, and that edit is replaced.

### The working copy still needs attention

After the commit the working page can be out of date for the working
sources. The command names each such page with the command that rewrites it,
and leaves the page alone. The next `check` reports it too. The message does
not always lead to a repair. Twice in November 2026, when the command already
printed it, a page was left stale after a commit. A reviewer found one of them
and the next `check` found the other. Each time one run of the generator
repaired it.

The command could also regenerate the working pages from the working
sources. That would pass the check, but this command would then write files
its user did not ask to change. We accept an occasional stale page at that
price. Reconsider if one reaches main or costs more than a run to repair.

## Repair and verify with one command `subject:check-fix-flag`

Almost every edit to a handbook source or a principle needs regeneration
before the check passes. `check --fix` writes what can be repaired safely, lists
those files and reports the check that follows. Its exit code is
that check's, so a clean result means the repaired tree passes. Contributors
may know this option from `cargo clippy --fix` and `eslint --fix`.

A separate `fix` command would either end in a report of its own or leave
the contributor to run the check again. The name is general so that another
kind of repair can join without a new option.

### Only the working tree is repaired

`commits` judges history, which no fix should alter. The project gates run
the check without the option, so that CI judges what was committed.

`--fix` cannot be combined with `--staged`. The combination would bind every
future kind of fix to writing in the index, which may suit some of them
badly. This argues from fixes that do not exist yet, so a real one can reopen
the question. `CheckMode` holds one or the other, so the code after the parse cannot
ask for both. See `design@knowledge-architect@an-invalid-invocation-is-refused-while-parsing`.

## Repairing the working tree must not spoil a partial commit `subject:fix-refuses-to-spoil-a-partial-commit`

A contributor stages half of their work and runs `check --fix`. The page it
writes reflects the whole working tree. They stage that page and commit.
The commit now describes sources it does not contain, and its own check
fails. Nothing was lost, and nothing looked wrong at the time.

### Refuse exactly when that could happen

Compare what `--fix` is about to write with what the staged tree needs. If
one of those files differs, write nothing and name it. Offer the two ways
forward. `generate --staged` followed by `check --staged` completes the
partial commit. `generate` brings the whole working tree up to date.

Staged and unstaged changes often have no effect on the same generated
file. Refusing whenever both exist would interrupt people for no reason.
A file that is already current is not about to be written, so it raises no
objection. Otherwise `generate`, one of the two remedies, could never clear
the refusal.

### A warning would arrive too late

The report that follows a fix can be long, and one line in it is easy to
miss. The exit code is not. It is 2, because nothing has been written yet.

### When the staged side cannot be known

With an unfinished merge, no staged manifest or a staged record that is
incomplete, there is no sound partial commit to protect, and the fix
proceeds. If the comparison fails for any other reason, such as an extension
that cannot read the staged tree, refuse and say why. Skipping it quietly
would let through the very commit this protects against, as argued in
`design@model@a-failed-parse-is-loud`.

- `relies-on` `design@model@a-failed-parse-is-loud`

## Which repairs may run without asking? `subject:fix-scope`

A fix that runs unattended has to be right every time. Being able to
compute one is not enough. If `--fix` applied every repair that looked safe,
each new finding could quietly add a way of changing projects. A kind of
repair joins only when someone decides that it should, after it passes
`design@check@safe-fix-definition`.

- `relies-on` `design@check@safe-fix-definition`

### Two kinds are admitted today

| Repair | What makes it acceptable |
| --- | --- |
| Write a generated file that is missing or out of date | The contents are exactly what the generator computed for this tree. |
| Remove a file that belongs to no page from the handbook directory or a directory of agent definitions | The manifest gave those directories to the generator, and a complete new edition exists. |

Both can discard something a person put there, within the limits described in
`design@check@regeneration-discards-hand-edits`. Changing a file the project wrote is
outside both. Removing what an older version installed needs judgement about
who wrote what, so a person does it. See `design@cli@adoption-keeps-what-the-project-wrote`.

### Trust the computed list before the request

A finding carries its repair as data, and an extension can create findings.
Before writing anything, compare every request with the list computed for
this tree. One that names another file, different contents or a removal
the handbook did not ask for causes the whole set to be refused. An
extension's mistake then blocks fixes until it is corrected, which is
easier to notice than a wrong file.

The admission test is in `path@check@src/commands/apply.rs`, and `generate`
passes through it as well.

### Some files are never outputs

An extension also names its own outputs, so a wrong declaration could
present the project's manifest as a generated file. The manifest and the
root .gitignore decide what the run does. Handbook sources, saved discussions
and private files hold what people wrote. Refuse all of them, Git's own files
and AGENTS.md, except where the handbook itself writes AGENTS.md. Compare
names without regard to case, since on many disks `Agents.MD` is the
same file.

This list protects what the tool itself depends on. It does not know the
rest of the project. An extension that names README.md as its output will
have it replaced, so choosing that path is the extension's responsibility.

### A path can reach another file

A symbolic link in any parent directory leads the write elsewhere. With a second
hard link, a write into the file changes it under its other name too, and
`init` once changed a file outside its project this way. We now replace
files, which would leave the old text under the other name instead.
Refuse both kinds of link. `init` and `setup --handbook` accept that
outcome for a hard link. We kept the refusal here without weighing it again.

The inspection happens before the writes, so another process that swaps a
file in between can defeat it. Run these commands with the checkout to yourself.

## What does the report after a fix prove? `subject:fixes-after-a-full-check`

`check --fix` runs the whole check twice. The first run decides what is wrong
and what to write. The second reads the tree again and is the one reported.
Without it, the command would be vouching for its own repair.

### Everything that could refuse comes before the first write

A manifest with a refused declaration and a record that cannot be read
completely end the run with the ordinary report. A list computed from
a damaged record could omit entries or remove pages that still have a source.
See `design@check@a-writer-refuses-over-an-incomplete-model`.

- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`

The assembled changelog, a partial commit and an unsafe destination can each
refuse next. Only then are the files written. If the first check found
nothing to fix, its report stands and no second run is needed.

### Findings describe a repair and never perform it

A repair held as data can be compared in a test and refused with the rest
of its set. One that carried itself out would have changed the project
before anyone examined the others.

We considered repairing first and checking afterwards, with a separate
comparison to find stale files. That comparison could disagree with the
check about the same file. It would also run before we know whether the
record is complete.

## Can the caller assume nothing changed? `subject:fix-exit-code-after-a-write`

A disk can fill up after three handbook pages have been written.
If the command reports the same refusal as for a bad argument, a caller
might retry without inspecting those three changes.

### Distinguish an operation failure from a failure to print its result

When `generate` or `check --fix` reports an interrupted operation,
the renderer uses exit 1 if the outcome records completed changes
and 2 otherwise. Retiring a page counts as a change. If the check
after a repair cannot run, the files already repaired still matter.
Look for the list of completed changes before the diagnostic.

A failure to write standard output can itself produce exit 2, even
after all the changes succeeded. Inspect the destination before retrying.
See `design@cli@exit-code-ladder`.

- `relies-on` `design@cli@exit-code-ladder`

### A failed write leaves the old file whole

A write into the file itself empties it first. When we made that write fail
in a trial, docs/principles.md stayed empty, with no change listed. The next
`check --fix` found no first line that marks it as generated, took it for
handwritten and refused. We know of nobody who met this.

So we write each generated file under a temporary name beside it, give it the
permissions of the old one and rename it. An executable file stays executable.
If the process is killed in between, a file named `*.klarch-<number>.tmp` can stay
behind, and may be deleted.
