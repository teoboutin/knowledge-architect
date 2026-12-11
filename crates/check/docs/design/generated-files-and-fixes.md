# Check design: Generated files and fixes

## Generated files and fixes

### A generated or an installed file that differs from its text by line endings alone is current `##generated-text-compared-without-line-endings`

One function, `current` of `path@check@src/currency.rs`, answers at each place that asks whether a file
is current, a generated one or an installed one: the check `generated`, what `check --fix` writes and
what it refuses over, the line by which `index --staged` names a working copy out of date, and the
check of the installed files. A command asked to write compares bytes: `index`, per
`design@check@index-takes-no-dry-run`, what `index --staged` stages, per
`design@check@index-staged-write`, and the install.

A checkout under `core.autocrlf=true`, the default of Git for Windows, holds with CRLF a text file that
a commit holds with LF. Under an exact comparison the check of a project fails on a fresh clone there,
at each generated index and each installed file, with nothing changed. The test
`a_clone_that_converts_line_endings_holds_current_generated_files` of `path@testing@tests/binary.rs`
clones a project under that setting, and fails when `current` compares exactly. What the comparison
gives up is a drift of line endings alone, which `index` and the install write over. The exact
comparison is `rejected@check@generated-file-compared-by-exact-bytes`.

The nearest rival asks that each project declare its line endings: it adds an ask, and the check fails
on such a clone until the ask is followed. Two other scopes lose to heads that stand. Under the check
`generated` alone, `check --fix` writes, and refuses over, a file that `check` calls current, and
`index --staged` calls it out of date, against `principle@one-question-one-command`, beside which the
line itself is an open divergence, in
`issue@check@index-staged-leaves-the-working-tree-s-generated-file-stale`. With `index`
and the install leaving such a file too, `design@check@index-takes-no-dry-run`,
`design@check@index-staged-write` and `design@agent-skills@overlay-by-separate-skills` are reversed to
avoid a harmless rewrite.

**Relies on:**

- `principle@one-question-one-command`
- `design@check@index-takes-no-dry-run`
- `design@check@index-staged-write`
- `design@agent-skills@overlay-by-separate-skills`

### Every writer of the generated files and the `generated` check take them from one list `##one-list-of-generated-files`

**One list names every generated file, and each writer and the gate read it.** `cargo klarch
index`, `index --staged`, `check --fix`, the hook of the history commands, through
`design@check@check-publishes-the-generated-files-of-a-commit`, and the `generated` check take the
same pairs of
destination and expected bytes from one function, so no writer can generate one another reader
does not know about, nor disagree about what is in it. Each is derived from the file-register instances, one per instance whose
directory is there. **An extension's generated files are read the same way**: the extension
names their paths before the walk and renders their bytes when prepared, and the writer and the
gate both take them from those two calls, per
`design@check@an-extension-plugs-in-through-phased-hooks`. **So is the assembled changelog**, where
two changelog crates or more are read, per `design@model@assembled-changelog-from-two-crates`: its bytes
are rendered from the parsed changelogs, and its path is named before the walk, per
`design@model@changelog-crates-read-before-the-walk`.

### `check` publishes the generated files of a commit's tree, and `cli` adapts them to the hook of the history commands `##check-publishes-the-generated-files-of-a-commit`

`generated_files_of_commit` answers the generated files the tree of a commit needs, each by its
path from the project's directory and its bytes, over the one list, per
`design@check@one-list-of-generated-files`, and the tree assembly of
`path@check@src/commands/history/tree.rs`, the binary's extensions prepared with `Purpose::Index`,
per `design@check@an-extension-reads-a-snapshot`. A tree that holds no manifest has none. It refuses,
`NotGenerated::Refused`, where any writer refuses the tree, over an incomplete model, per
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, and per
`design@model@assembled-file-not-overwritten`; a failure of git is `NotGenerated::Failed`. The
history commands write each merged tree as a commit no ref reaches before they ask, so an extension
reads `Revision::Commit` as under `commits`, and no tree variant of `Source` is added. `check`
publishes it rather than `model`, since the model alone does not compute a tree's generated files:
the one list and the tree assembly are `check`'s.

`cli` holds the adapter, `path@cli@src/cli/generated_files.rs`, which implements the history crate's
hook, `TreeFixer`, over this function, per `design@history@generated-files-regenerated-through-a-hook`,
and maps a path between the repository's top level and a project below it. Why the adapter is in
`cli` and not in `check` is `design@knowledge-architect@history-crate`.

**Relies on:**

- `design@check@one-list-of-generated-files`
- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
- `design@model@assembled-file-not-overwritten`

### `index` takes no dry-run flag, since writing a generated file destroys nothing `##index-takes-no-dry-run`

**Writing a generated file destroys nothing**, since its content is a function of the walked tree,
per `principle@generated-files-are-pure`, so `cargo klarch index` takes no dry-run flag. Its one
flag, `--staged`, chooses the tree and the destination, per `design@check@index-staged-write`. The
dry run a write command normally owes exists because a write can lose something, and here it
cannot: the worst a run can do is replace a file with what the tree says that file is. It writes
only where the bytes differ, so running it to look moves not even an mtime, and it names each file
it rewrote.

**That last claim is held by a refusal, not by the paths being generated.** `fs::write` follows
a symlink and writes through it, so a generated path that is one would replace content this
command never produced: the symlink refusal holds the claim, and removing it makes the paragraph
above false. A second refusal keeps a known cause of failure out of the writes: a destination
directory the manifest declares but the tree does not have is a manifest defect rather than
something to create, and nothing creates it, so a write there would fail, losing nothing, possibly
after other writes. Where the assembled changelog is generated, two more refusals apply, per
`design@model@assembled-file-not-overwritten`: no write over a file at its path without the
generated header, which holds the claim at a path the manifest names, where the project may have
written a file of its own, and no write while the file would omit what a changelog crate holds. All are checked over **every** destination before any is written, so a refusal
comes before the first write, exit 2. A write that fails for another reason exits 2 when nothing
was written before it, and 1 once something was, naming what it wrote.

**Relies on:**

- `principle@generated-files-are-pure`

### Whether a generated file is current is answered by the check `generated`, not by `index` `##a-generated-file-s-currency-is-the-check-s-question`

Verifying is not `index`'s question. The `generated` check of `cargo klarch check` is the gate,
and it names the first line at which the committed file and the regenerated one disagree, per
`principle@one-question-one-command`.

The design this decision did not keep: `rejected@check@index-diff-with-write-flag`.

**Relies on:**

- `principle@one-question-one-command`

### `index --staged` writes the staged tree's generated files into git's index, and no working-tree file `##index-staged-write`

`cargo klarch index --staged` generates each file from the tree git's index would commit, per
`design@check@staged-tree-source`, and sets the staged entry of each whose staged bytes differ, or
that the index lacks, leaving the working-tree file as it is. After it, `check --staged` finds no generated file out of date in what will be committed, and plain `check` judges the working tree as before. It serves a commit
of part of the working tree when an unstaged change touches the same register: the `index.md` that
commit needs then differs from what `index` writes, and without this command the repairs are a
hand edit of a generated file or moving the unstaged file away.

- It gates the staged tree on phases 1 to 3, per `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`, and refuses,
  having staged nothing, a destination the index holds as a symlink, a gitlink or a directory, asked
  of the index itself so that no walk row hides it, or whose directory the staged tree does not
  hold. A symlink's or a gitlink's mode would carry the generated text, and `--index-info` would
  replace the entries under a directory.
- It stages every entry in one locked write, so the index changes for all of them or for none: a
  held lock is exit 2 with the index as it was. How, and what a refused run can leave in the object
  store, is the doc comment of `stage_generated` in `path@git@src/snapshot.rs`.
- It writes through `apply`, the one writer of the generated files, with git's index as the
  destination the command chooses and no fix names, so a write into the index is refused, as a
  write of `--fix` is, where it is no write of a listed generated file, and the one locked write and
  the refusals above hold whoever built the fix.

It writes into git, where `principle@safe-fix-definition` refuses a fix that touches git. That
test is the one `--fix` applies before a fix, and `--fix` never applies this one, per
`design@check@fix-refusal-mixed-state`. What it writes is the staged entry of a generated file,
whose bytes the staged tree determines, so no bytes a writer meant are lost. The rival, writing
the staged rows into the working-tree file, lost: after it, plain `check` fails, since that file no
longer matches the working tree, and `check --staged` fails until the file is staged.

The design this decision did not keep: `rejected@check@index-staged-writes-working-file`.

### `check --fix` applies the safe fixes `design@check@fix-scope` admits, then runs the full check `##check-fix-flag`

`cargo klarch check --fix` applies the safe fixes `design@check@fix-scope` admits, lists each file it
wrote or removed, then runs the check, whose report and exit code are the run's. It makes an edit cycle
one command: updating the generated files is needed after nearly every edit of a register, and
without the option it takes `index` then `check`. The option came from the owner: "it's quite
common for tools similar as this one to provide a "quick fix" option, that performs the fixes it
can safely do automattically", as `cargo clippy --fix` and `eslint --fix` do, and the same words
lean "toward using a generic name for the cli option". Without `--fix`, `check`
is unchanged, and `index` and `install-agent-skills` stay as commands, each for one fix alone. The
option takes a generic name because a later safe fix needs no new option. The rival, a separate
`fix` command that writes and then runs the check, lost: with the option, the check stays one
command rather than two that end in one report. `commits` judges history and takes no `--fix`,
and the gates run `check` without it, so continuous integration judges the tree as committed. It
refuses a partial commit's mismatch, per `design@check@fix-refusal-mixed-state`, and `--staged`,
per `design@check@fix-with-staged`.

### `check --fix` refuses where a generated file it would write differs from the staged tree's, not wherever the tree holds staged and unstaged changes `##fix-refusal-mixed-state`

**Where the project's part of the index differs from HEAD, and a generated file `--fix` would
write differs from the one the tree git's index would commit needs, `--fix` writes no generated
file.** It names each such path, a path the staged tree does not need included: a commit that
stages such a file by its path, without the entries that make the staged tree need it, records an
index whose rows name files the commit lacks, and that tree fails. It names them with the two
repairs: `index --staged` then `check --staged`, to commit the staged changes, and `index`,
to fix the working tree as a whole. `--fix` cannot lose unstaged content, since it writes only
generated and installed files; the hazard is a wrong commit, since the `index.md` it writes
reflects the working tree, and staged with a partial commit it makes a commit whose tree fails. A
file already current on disk is not written, so no refusal names it: the hazard is in what `--fix`
writes, and refusing a run that writes nothing would refuse one that `index`, the repair it names,
cannot clear. Where no staged tree is there to commit, an unmerged index, a staged tree holding no
manifest, as one where the manifest is written and not yet staged, or a staged tree stopped in
phases 1 to 3, nothing is compared and the fix runs. Any other failure to compute the staged
side refuses, naming it, such as an extension that cannot prepare over a snapshot: a comparison
skipped in silence lets the partial commit through, per `design@model@a-failed-parse-is-loud`. The
refusal comes before the first write, per `design@check@fixes-after-a-full-check`, so it is exit 2,
which promises an untouched tree, per `design@check@fix-exit-code-after-a-write`.

A refusal wherever the tree holds both staged and unstaged changes loses: it also fires where
the unstaged changes touch no input of a generated file and the fix is correct for both trees,
which blocks the edit-then-`--fix` loop for nothing. A printed note in place of the refusal loses: a
line in a long report is missed where an exit code is not.

### `check`'s mode holds one of `--fix` and `--staged`, so the command has no value that asks both `##fix-with-staged`

`CheckMode` holds one of the two, so the rule is the domain's type, and `cli`'s `conflicts_with` spells it while parsing,
per `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`. `--fix` repairs the working tree. Combining them would tie every fix to a write
into git's index. The owner advised against the combination when ruling on `index --staged`, since more kinds of quick fix
may come that it might not suit, and said this was not definitive.

### A fix removes every unshipped file the check reports in the installer's namespace, whoever put it there `##a-fix-counts-the-installer-s-namespace-whole`

The installer's namespace counts whole for a fix under `principle@safe-fix-definition`, per
`design@check@owned-namespace-check`: an unshipped file the check reports there is removed, as the
install removes it, whoever put it there. The rival, removing only the files the install itself
wrote, has nothing to tell them by: ownership is decided by a name, with no record and no history,
per that head.

**Relies on:**

- `principle@safe-fix-definition`
- `design@check@owned-namespace-check`

### `--fix` applies only the kinds of repair added to it on purpose, each passing the safe-fix test `##fix-scope`

`--fix` applies a repair only when it passes `principle@safe-fix-definition`. Passing the test
makes a repair admissible, not owed: each kind of repair `--fix` applies is a member added on
purpose. The rival, `--fix` repairing every finding whose repair passes the test, loses: `--fix`
would then become a source of defects where the project may never have meant to cover some
repairs.

`--fix` applies two kinds of repair today: an installed file missing, differing or no longer
shipped, and a stale or missing generated file. Every other repair touches git, such as staging a
deletion, or a hand-written file, such as the root CLAUDE.md's primer import, or is a choice. The
installed set is repaired only where the installed-file check reports it, judged from
git's listing after normalising line endings: a file git does not list, such as an ignored file in
the namespace, is never removed, since git holds no copy of it. The generated files alone, the rival, lost: repairing the installed set costs little, and it removes the
install-then-index sequence from an upgrade.

The list is enforced in one place, `apply` in `path@check@src/commands/apply.rs`, the one writer of
the installed set and of the generated files into the working tree and git's index, which every
command that writes them there calls. It
refuses, before its first write, a fix that is none of the listed kinds, whoever produced it, an
extension's `Custom` included, and the whole set of fixes with it. An extension's write of a file
of its own generated list is of the generated kind. So a finding that carries a fix of an unlisted
kind is refused at the one place every writer passes, and no producer of a fix can widen the list.

The design this decision did not keep: `rejected@check@fix-converting-old-entries`.

**Relies on:**

- `principle@safe-fix-definition`

### A fix run writes only the fixes its full check's findings carry, after every refusal, then runs the full check again `##fixes-after-a-full-check`

The order of a `--fix` run: `--fix` with `--staged` is refused while parsing; a manifest holding a
refused declaration writes nothing; the full check runs, and a finding of phases 1 to 3 stops the
run, printed as `check` prints a stop, with nothing written, an installed file included, per
`design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`; then the refusals, each
before the first write: the generated list's, the assembled changelog's among them, so the run
writes nothing while the assembled changelog would omit what a changelog crate holds, per
`design@model@assembled-file-not-overwritten`, a partial commit's mismatch, per
`design@check@fix-refusal-mixed-state`, and a destination that cannot be written safely; then
`apply` writes the fixes the findings carry, and refuses the whole set before its first write where
one is no kind `design@check@fix-scope` lists; then the full check runs again, and its report and
exit code are the run's. With no fix to apply, the first check is the run's.

The fixes are data the findings carry, so one full check decides what is wrong and what `--fix`
repairs: each judgement is made once, and a reader of the report sees which findings a fix repairs.
A fix as data, a write of a text to a path or a removal of a path, can be compared by a test and
checked by `apply` before it is written, which a fix that applies itself cannot,
`rejected@check@fix-as-a-trait-object`.
The nearest rival repairs the installed files before the gate of phases 1 to 3, since their bytes
do not depend on the model, from a comparison made apart from the findings,
`rejected@check@installed-repairs-before-the-gate`. One source of fixes over that rival: the session
ranked a single source of fixes above the repair of the installed files in a run stopped at phases 1
to 3, which no goal ranks. The cost falls on a pin move whose manifest phase 1 refuses, after which
`--fix` installs none of the skills that explain the migration; `install-agent-skills` still
installs over a tree that phases 2 or 3 stop.

A deletion a fix made is left as `design@check@fix-leaves-its-deletion-unstaged` says, and a
failed write exits as `design@check@fix-exit-code-after-a-write` says. The check stays the only
verifier: `--fix` only writes between two checks, so the rejected design of an `index` that prints
a diff and a `--write` that applies it, a second command answering whether a file is current in its
own format, `rejected@check@index-diff-with-write-flag`, is not reopened.

**Relies on:**

- `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`

### A fix run leaves a deletion its own install made unstaged, for the last phase to report `##fix-leaves-its-deletion-unstaged`

An upgrade that removes a shipped file leaves one thing to do: the deletion is unstaged, the last
phase reports it after the generated files are written, and staging it touches git, which no fix
does, per `principle@safe-fix-definition`. The rival, `--fix` treating the deletions its own
install just made as done, adds a special case to the family `agents` of the last phase. One
`git add` and one more run over that rival: the session ranked the cost of that special case above
the cost of the extra run, which no goal ranks, on the owner's report that deleting or renaming a
skill is rare, and that more than one run to handle one is not much of a problem.

**Relies on:**

- `principle@safe-fix-definition`

### A command of this Component whose write fails exits 2 only while it has written nothing, and 1 once it has written `##fix-exit-code-after-a-write`

A failed write exits 2 with nothing written, and 1 after any write, a deletion counting as a write,
since code 2 of `principle@exit-code-ladder`, the command could not run, promises an untouched
tree. In this Component, `check --fix`, whose install's writes and deletions count, `index` and
`install-agent-skills` follow it, each listing what it wrote and deleted before the failure, so a
session sees what to commit.

**Relies on:**

- `principle@exit-code-ladder`
