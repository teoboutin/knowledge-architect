# What a run mutates

## A mutation is one the caller writes and names; the tool generates and enumerates none `subject:mutation-command`

`run` takes one mutation from its caller, `--replace OLD --with NEW` or `--patch`, and applies
it to the live tree; the tool chooses no site and generates no mutant. The value of the check is a
mutation its author writes against a claim, the plausible wrong implementation the claim is about,
and a tool that generates its own mutants answers another question: whether some mutant of a
function survives, not whether the test written for one claim catches the wrong implementation of
that claim. That is why cargo-mutants, which generates its own, by default replacing a function's body, is no
substitute: a function with one tested branch and five untested ones can read as covered, a
mutation the author wrote cannot be expressed at all, and it is an external install that a
project's build does not pin. Running it over a branch's changed code, as a source of leads beside
the hand mutation, is another question, which this head does not settle. It is also why thaum's
sweep, which enumerates the
invariant-check sites of one directory of its engine, is not taken in: a generic sweep would need
each project to declare its sites and its mutation, a recorded list that no second project has asked
for. One mutation per run over a recorded list of
mutations, the sweep generalised, which no goal ranks: the owner's ranking; the list waits for a
second real use.

The owner chose to share the generic part of thaum's tool. Under
`goal@targeted-mutation-testing`, the caller selects a plausible defect.
Sharing the operation lets callers rely on the same baseline, application
and restoration procedure without repeating those steps by hand.

## A run mutates one file, and refuses a patch that names another `subject:one-file-per-run`

`run` takes the one file `--file` names; a `--patch` that names any other path is refused with 2,
before the baseline. The record, its comparison and its restore are per file, and a patch whose
other hunks the run would drop gives a verdict about a mutant that is not the one the caller wrote.
This is the current limit of the tool, not its scope: a crate that applies a mutation of
several files over one limited to one file, which no goal ranks: the owner's ranking;
`issue@mutate@a-mutation-of-several-files` holds the work.

## The apply, the run and the restore are one command `subject:one-command-owns-the-interval`

A hand mutation performed as separate acts leaves a window in which the file is mutated and
anything may edit it. Both failures the tool exists to prevent live in that window: an edit inside
it defeats the exact reversal, and nothing between applying and observing establishes that what
ran was mutated. One command bounds the window to its own execution, so the tool asserts both ends,
the read-back line before the command runs and the comparison before the restore, rather than
instructing a session to.

The measurement it rests on was taken in thaum, where the tool was built: performed by hand against
an instruction, three of five mutation checks in a single unit of work were invalid, two because the
edit never applied and one because the verdict was read off a grep that matched cargo's own error
line, as thaum's commit "1f unit 10: who answers a question is one value, so the fabrication is
unrepresentable" records.

## Git converts nothing of the file that a `--patch` run plans, or that a test of the hand mutation compares, whatever the machine's git is set to `subject:git-converts-no-line-ending`

`apply_in` of `path@mutate@src/run.rs`, which plans the mutant in a scratch repository, gives that
repository the attributes `* -text -ident -filter -working-tree-encoding`, in the file of it that git
reads before the machine's attributes and before the target's own, where the target is a
`.gitattributes`; and `git_in` runs git there under `apply.whitespace=nowarn` and
`apply.ignoreWhitespace=no`. Each turns off one way in which `git apply` writes a mutant other than the
one the patch names, or takes a patch that names another text:

- `-text`: the line endings, under `core.autocrlf=true`, the default of Git for Windows, or an attribute
  that gives the target CRLF;
- `-ident`: the keyword `$Id$`, which an attribute of the machine expands;
- `-filter`: the content, which a filter of the machine's configuration rewrites;
- `-working-tree-encoding`: the encoding, in which git would read and write the target, or refuse it;
- `apply.whitespace=nowarn`: the trailing spaces of an added line, which `fix` strips;
- `apply.ignoreWhitespace=no`: a context line that differs by its spaces, which `change` takes.

A patch that changes nothing then gives a mutant, whose verdict is `SURVIVED`. The test
`a_patch_run_converts_nothing_that_the_machine_s_git_is_set_to_convert` of
`path@mutate@tests/modes.rs` holds each, both ways of a line ending, and fails with any attribute or
either setting taken out. The tests that compare a file a git command wrote run it under
`core.autocrlf=false`: `apply_and_reverse` of `path@mutate@tests/harness.rs` and `linked_worktree` of
`path@mutate@tests/modes.rs`.

The nearest rival, the settings of the machine, gives the mutation's author the conversions they chose
for their checkouts, and a verdict that depends on the machine. A verdict is about the one mutation its caller names, per
`design@mutate@mutation-command`.

- `relies-on` `design@mutate@mutation-command`
