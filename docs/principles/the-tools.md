# knowledge-architect principles: The tools

The principles on what a command of the tools answers, writes and prints, on how the tools reach git and Cargo, and on how code is tested.

## What a command answers, writes and prints

### Every command's exit code says whether it ran before it says what it found `##exit-code-ladder`

| code | meaning |
| ---- | ---------------------------------------------------------------------- |
| 0    | the command ran, and its subject is in order                           |
| 1    | the command ran, and reports a negative answer about its subject       |
| 2    | the command could not run: bad arguments, no project, unreadable input |

This binds every command of `cli::Command`, in every binary that offers it, per
`design@cli@the-commands-are-a-library-module`. A command that answers several candidates in one
run, as `id` does, answers one it cannot read as a candidate with 1, a negative answer about it,
since the run still answers the others. `path@cli@README.md` lists which
outcome of each command maps to which code.

**The third code is what makes the other two mean anything.** It is the code of an invocation that its arguments
refuse, per `principle@a-refusal-by-arguments-writes-nothing`. A project runs `check` and
`commits` as gates, in CI and in a session, and reads the exit code without reading the output.
Without code 2, a mistyped invocation or an unreadable input is indistinguishable from a tree
that fails its check, and a gate that treats both as a failure cannot say which one to repair.

It serves `goal@documentation-stays-consistent`, by which conformance is established by running the
checker, for the commands a project runs as gates. For every other command it serves
`goal@tasks-a-tool-does-better-are-the-tool-s`: a task taken in by a tool is run by an agent, a
saved workflow or a script that acts on the outcome, and a code that tells a run that did not happen
from a negative answer lets it act without reading the output.

clap supplies 2 for a parse failure, per `design@cli@arguments-parse-through-clap`, so
the boundary costs nothing at the parse. What the ladder costs is that a command routes its own
unreadable-input errors to 2 rather than to the code it uses for a negative answer.

**Constrains:**

- `cli`
- `check`
- `query`
- `create`
- `transcript`
- `worktree-pool`
- `history`

**Relies on:**

- `design@cli@the-commands-are-a-library-module`
- `design@cli@arguments-parse-through-clap`

### An invocation of a command of `cli::Command` that its arguments refuse writes nothing `##a-refusal-by-arguments-writes-nothing`

An invocation is refused by its arguments when it gives an argument the command does not declare, omits one the
command requires, gives a value the argument's declaration does not accept, or gives a combination the command does
not accept. The refusal comes before the command writes anything, with code 2 of `principle@exit-code-ladder`. This
binds every command of `cli::Command`, a later one included, in every binary that offers it, per
`design@cli@the-commands-are-a-library-module`. A command a project adds beside them is the project's, and so is what a
project's own program does with a refusal.

It serves `goal@documentation-stays-consistent`, by which conformance is established by running
the checker: a gate that reads an exit code as the verdict must be able to tell an invocation that did not run from a
check that passed. The caller of a refused invocation also knows that the tree is as it was, so it repairs the
invocation and runs it again over the same tree.

The nearest rival is a value or a combination checked where the command uses it, after the command began to write. It
leaves a caller that runs blind, per `design@cli@arguments-parse-through-clap`, with a changed tree behind a code that
says the command did not run. Refusing first costs nothing at the parse: clap resolves the whole command line before a
command is dispatched, and supplies code 2 for a parse failure. A combination the declaration cannot express is refused by `cli::run` before any work, per
`design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`.

Three cases are no refusal by arguments, and the rule says nothing of them:

- a read of the project before the refusal;
- a value the argument's declaration accepts and the command then refuses, or answers negatively, by the state of
  the tree or by what the value names, whatever its code;
- code 2 after a write that failed.

How the rule is tested is `design@cli@a-refusal-by-arguments-is-tested-by-one-undeclared-argument`.

**Constrains:**

- `cli`
- `check`
- `query`
- `create`
- `transcript`
- `worktree-pool`
- `history`

**Relies on:**

- `principle@exit-code-ladder`
- `design@cli@the-commands-are-a-library-module`
- `design@cli@arguments-parse-through-clap`

### One question has one command that answers it `##one-question-one-command`

A second command answering the same question in its own format is what drifts, and there would be
nothing to say which of the two was right. Which command answers whether a generated file is
current is `design@check@a-generated-file-s-currency-is-the-check-s-question`.

**Constrains:**

- `cli`
- `check`
- `query`
- `create`
- `transcript`
- `worktree-pool`
- `history`
- `agent-skills`

### A tool of knowledge-architect that writes into a project loses nothing the project wrote `##a-tool-s-writes-lose-nothing-the-project-wrote`

A command of knowledge-architect that writes into a project neither overwrites nor removes content
the project wrote. Where a write would do either, the command refuses before its first write, or
keeps what stands and reports it. What the project wrote is every byte of its tree but four
kinds: a file at a path this version's installed text is installed to, even where it was edited by
hand, and a file of the generated list, both knowledge-architect's by their path, per
`design@check@owned-namespace-check` and `principle@safe-fix-definition`; what the run
itself wrote; and the bytes an earlier run of a tool left in a directory the tool keeps for its own
reuse across runs, apart from the project's working copy, which the tool's next run resets,
outside the copy of the project the tool put there.

What the rule admits today:

- `init` and `new-component` keep each hand-written document that exists, and each refusal comes
  before the first write, per `design@create@init-keeps-existing-files` and
  `design@create@init-asks-no-confirmation`;
- `new-component` keeps every byte of the manifest it does not change, per
  `design@create@component-manifest-edit`;
- `check --fix`, `index` and `install-agent-skills` write only files of those two kinds, per
  `principle@safe-fix-definition`, `design@check@index-takes-no-dry-run` and
  `design@check@owned-namespace-check`;
- the hand mutation writes a file's earlier content back only over the mutant the run wrote, per
  `design@mutate@restore-by-comparison`;
- a slot of the pool `worktree-pool` keeps, a linked worktree under git's common directory, is such
  a directory: `take` deletes, in a slot it leases, only the untracked files that no ignore rule
  counting under the per-user ignore file's pin covers, bytes of the fourth kind, after it detaches the slot at the commit taken; it skips a slot whose
  tracked files differ from its HEAD, whose git directory holds a mutation record or that holds a commit
  no ref reaches past the commit its last take detached it at, and deletes no scratch directory, per `design@worktree-pool@take-resets-slot`,
  `design@worktree-pool@take-deletes-unignored-untracked-files`,
  `design@worktree-pool@clean-keeps-ignored-paths` and
  `design@worktree-pool@take-deletes-no-scratch`; `prune`, run by the owner or on the owner's word,
  removes a free slot with its ignored files and skips the same slots, per
  `design@worktree-pool@slot-pruning`;
- `worktree feature` writes only the pool's directories `<common>/klarch/` and `features/`, a new
  branch and a new worktree, in a directory it creates exclusively, refuses an existing branch or
  path before it writes into the worktree's place, and, where it fails after git made them, removes
  the worktree, and the branch while it still points at its commit, naming anything a removal left,
  per `design@worktree-pool@feature-worktree-verb` and
  `design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`.

`goal@agents-work-without-drift` has agents carry a project's work with less
supervision, so a command an agent runs writes with no person reading first what it would replace.
`goal@every-target-project-can-adopt-it` has an existing project adopt
knowledge-architect by bringing the documents it holds into conformance, so `init` runs over a tree
that holds what the project wrote. The owner reported that such a loss would arguably make a tool
poor to use.

The nearest rival overwrites or removes, lists what it did, and leaves the recovery to git. No
commit holds a project's uncommitted content: `init --vcs none` runs where no repository exists,
and the hand mutation runs over uncommitted work, so a line printed after the write recovers
nothing.

The fourth kind holds because such a directory holds no work of the project: what the tool put
there is a copy of the project that a commit or the working copy holds, and what an earlier run
left beside that copy is that run's own output, since the project's work is done in its working
copy. The cost of the fourth kind: the rule gains an exception, and a file written into such a
directory by mistake is lost at the tool's next run. A tool that keeps such a directory states, in
a head of its own, what keeps the project's work out of it, its rival and its cost, as
`design@worktree-pool@take-deletes-unignored-untracked-files` does for a slot.

One case is not settled: a file of the installer's namespace that the version does not ship.
`design@check@owned-namespace-check` gives it to the install, which removes it, whoever wrote it,
and so does `check --fix`, per `design@check@fix-scope`, on which `init` and `new-component` end.
By the rule above such a file is what the project wrote, since this version installs nothing at its
path, so removing it is a loss the rule has a run refuse before it writes. `init` removes it today
and lists it as `fixed: removed`, against the rule, which
`issue@create@init-outside-a-worktree-deletes-an-owned-file-silently` records with the work that
reconciles the two.

**Constrains:**

- `*`

### A project-relative path that a tool prints is spelled with `/` on every system `##printed-paths-with-slashes`

A project-relative path that a tool of knowledge-architect prints, or writes in a repair it
suggests, is spelled with `/` on every system the tools run on, per
`design@knowledge-architect@platforms-served`, whatever call prints it. That the path is
project-relative is what decides. An absolute path, or one the user gave, is printed as the system
writes it, as the paths of the `--out` directory of `worklist` are, and a manifest row or a listed
name that the model refuses is printed as it was written. Which function spells such a path, and in
which crates, is `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`.

A reference and a markdown link are spelled with `/`, and a path that Rust joins holds `\` on Windows. So
a repair such as `path@<anchor>@<dir>\<file>`, followed there, passes the check there and fails it on
Linux. A test that compares a printed text fails where the two spellings mix, so the gates on Windows
hold the rule for each text a test reads.

**Constrains:**

- `*`

**Relies on:**

- `design@knowledge-architect@platforms-served`

## How the tools reach git and Cargo

### An operation stated in git's own terms is a function of the library, however many git commands it takes, and a step that decides for a tool's matter is the tool's, however many tools share it `##an-operation-in-git-s-terms-is-the-library-s`

The library models operations on a repository, each stated in git's own terms: the paths, objects,
commits, refs and index it reads or writes. Such an operation is one function of the library
however many git commands it takes, as `snapshot_entries` reads the tree git's index would commit
through several git commands; rewording a commit's message, or folding a fixup commit into the commit it
fixes, would be one too. A step that decides for the matter a tool works on, such as which
commits to fold or what a check of the result must find, is the tool's, composed from those
operations, however many tools share it: the library holds no function that chooses which commits
a tool folds.

The crate's interface changes for reasons of its own, a git question that another tool needs and the
checker does not among them, per `design@knowledge-architect@git-crate`; so what admits a function
is what it says of a repository, never which tool calls it. The nearest rival, an operation that
enters the library once a second tool needs it, loses to this: under a count of tools the same
operation changes its home when a tool is added, with no change to the operation, so the design and
the code move after the fact.

**Constrains:**

- `git`
- `check`
- `cli`
- `create`
- `model`
- `query`
- `transcript`
- `worktree-pool`
- `history`

**Relies on:**

- `design@knowledge-architect@git-crate`

### A failure of git or of Cargo that a verdict on a project's documents depends on is an error carrying the reason, never an empty answer `##failed-git-or-cargo-is-an-error`

A failed invocation of git or of Cargo, and a text or an output of either that its reader cannot
read, is an error that carries the tool's reason wherever a verdict on a project's documents
depends on it, never an empty answer. An empty answer reads as a project that holds nothing: a walk reported as holding no
document is a run that checked nothing and said so as a clean verdict, and a manifest read as one
stating nothing, or a failed `cargo metadata` read as a graph with no dependency, is a verdict on a
project Cargo itself refuses. Both are against `goal@documentation-stays-consistent`: a tree that
passes the checker conforms, in the texts the checker reads, to every rule it holds, which needs a
verdict to be about the project's own tree. That is why
`rejected@cargo-reader@an-empty-answer-on-failure` lost.

The invocations of git this covers are `design@git@failed-git-is-an-error`, and the reads of Cargo
`design@cargo-reader@failed-cargo-is-an-error`.

**Constrains:**

- `git`
- `cargo-reader`
- `model`
- `check`
- `query`
- `create`

## How code is tested

### An integrated test drives the crate it tests through its public API, as a dependent would, and what it cannot observe there is fixed in the API or belongs to a unit test `##integrated-test-through-public-api`

An integrated test, in a mock environment or not, uses only the public API of the crate it tests,
as a dependent of that crate would, whether the crate is in the consumer interface or internal.
Where what it needs has an effect a dependent could see and it cannot observe it in what the public
API returns, the API hides it from dependents too, and the API is what is fixed; where what it would
observe has no effect a dependent could see, the claim is a unit test's. Code that no integrated
test can reach and no dependent can observe is suspect, and its comment and the commit
that added it are read before any of it is removed, per `design@agent-skills@local-intent-binds`.
The statement is a property of the default shape of `design@agent-skills@default-code-shape`, a
guideline as that head argues, and the
component-creation skill defines the integrated test in the same words, for the tests a shared test
Component holds.

Testing through the public API drives the improvement of that API, shows where it lacks, benefits
its consumers, such as those who write extensions, and shows code that is unreachable or has effects
a dependent cannot observe, which a unit test inside the crate cannot test either, probably a sign of
a defect in the design or of dead code. The rule is scoped to the integrated test, and to no mock
environment in particular, since not every project uses mocks or serves other projects. Its nearest rival, every test through the public API, is
`rejected@check@unit-tests-moved-under-tests`: as its measurement shows, a unit test often runs over
private functions, which such a move makes public or whose tests it drops, so the guideline leaves a
unit test where it is.

**Constrains:**

- `*`

**Relies on:**

- `design@agent-skills@default-code-shape`
