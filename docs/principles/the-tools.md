# knowledge-architect principles: The tools

The principles on what a command of the tools answers, writes and prints, on how the tools reach git and Cargo, on how code is tested, and on the situations code is designed for.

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

**Applies to:**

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

**Applies to:**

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

**Applies to:**

- `cli`
- `check`
- `query`
- `create`
- `transcript`
- `worktree-pool`
- `history`
- `methodology`

### A tool exposes uncertainty for judgement before acting on it `##judgement-at-uncertainty`

Use a tool for what it can establish mechanically. When the next action
depends on a judgement it cannot make, preserve the affected work. Give
the main session the question, the facts already established and what
remains uncertain. The main agent can investigate, delegate a focused
inquiry or bring the decision to the owner. Recheck facts that may have
changed before acting on an answer.

For example, the age of a directory cannot establish that its contents
are disposable. An agent can trace which run created it and whether a
report survives elsewhere. The same distinction applies when a worker's
reply is missing or two pieces of evidence disagree. An investigation
can settle a fact without granting authority to take an irreversible
action. The owner decides every such action per `goal@the-owner-decides`.

Guessing can lose work. Refusing without giving the evidence makes the
next session repeat the investigation. A specific question leaves room for
judgement while keeping routine checks with the tool, per
`goal@tasks-a-tool-does-better-are-the-tool-s`.

**Applies to:**

- `*`

### A tool of knowledge-architect that writes into a project loses nothing the project wrote `##a-tool-s-writes-lose-nothing-the-project-wrote`

A command of knowledge-architect that writes into a project neither overwrites nor removes content
the project wrote. The rule holds within the operating conditions the writing Component states,
per `principle@code-designed-for-its-operating-conditions`. Where a write would do either, the command refuses before its first write, or
keeps what stands and reports it. Treat each byte as the project's except for three kinds. These are
the files on the generated list under `principle@safe-fix-definition`, what the run
itself wrote; and the bytes an earlier run of a tool left in a directory the tool keeps for its own
reuse across runs, apart from the project's working copy, which the tool's next run resets,
outside the copy of the project the tool put there. Where the tool's contract has a holder release
such a directory, the third kind also covers what the holder changed within the released copy
itself, its edits and commits included, once the tool has verified that the directory is its own
disposable one and that no one holds it.

What the rule admits today:

- `init` and `new-component` keep each hand-written document that exists, and each refusal comes
  before the first write, per `design@create@init-keeps-existing-files` and
  `design@create@init-asks-no-confirmation`;
- `new-component` keeps every byte of the manifest it does not change, per
  `design@create@component-manifest-edit`;
- `check --fix` and `index` write generated content under
  `principle@safe-fix-definition` and `design@check@index-takes-no-dry-run`.
  Adoption preserves project prose and retains verified legacy bytes under
  `design@create@setup-ownership`;
- the hand mutation writes a file's earlier content back only over the mutant the run wrote, per
  `design@mutate@restore-by-comparison`;
- a detached slot in `worktree-pool` is such a directory wherever it is registered, per
  `design@worktree-pool@pool-location`, and its release relinquishes the whole copy, per
  `design@worktree-pool@release-relinquishes-the-slot`. `take` discards in a released slot only
  bytes of the third kind, keeping the assigned target directory as a cache. It leaves scratch
  intact. Both `take` and `prune` skip slots whose ownership, identity or lease they cannot
  verify. Neither reclaims feature worktrees or deletes branch refs. Only the owner can
  authorize `prune`. Besides removing eligible free slots it deletes scratch for takes at or
  before the age cutoff that hold no leases. Scratch can hold the only copy of a report, per
  `design@worktree-pool@take-resets-slot`,
  `design@worktree-pool@take-deletes-unignored-untracked-files`,
  `design@worktree-pool@clean-keeps-ignored-paths`, `design@worktree-pool@take-deletes-no-scratch`
  and `design@worktree-pool@slot-pruning`;
- `worktree feature` writes only what the run itself creates, refuses before it creates the worktree
  where it would write over a branch or a path that exists, and removes on a failure only what it made,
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

The third kind holds because such a directory holds no work of the project: what the tool put
there is a copy of the project that a commit or the working copy holds, and what an earlier run
left in that copy is that run's own output, since the project's work is done in its working copy
or on a branch. A release makes the boundary explicit: what its holder did not keep elsewhere
before releasing is relinquished. The owner chose that boundary for the pool's slots, per
`goal@the-owner-decides`. The cost of the third kind: the rule gains an exception, and a file
written into such a directory by mistake, or an edit kept there past the release, is lost at the
tool's next run. A tool that keeps such a directory states, in a head of its own, what keeps the
project's work out of it, its rival and its cost, as
`design@worktree-pool@release-relinquishes-the-slot` and
`design@worktree-pool@take-deletes-unignored-untracked-files` do for a slot.

A harness path or prefix cannot show who wrote the bytes it contains.
If evidence is insufficient, keep them and ask for investigation. The main
session may delegate that investigation. Only the owner can authorize
irreversible loss.

**Applies to:**

- `*`

**Relies on:**

- `design@create@setup-ownership`
- `principle@safe-fix-definition`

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

**Applies to:**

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

**Applies to:**

- `git`
- `check`
- `cli`
- `create`
- `model`
- `query`
- `transcript`
- `worktree-pool`
- `history`
- `gates`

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
verdict to be about the project's own tree.

The invocations of git this covers are `design@git@failed-git-is-an-error`, and the reads of Cargo
`design@cargo-reader@failed-cargo-is-an-error`.

**Applies to:**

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
that added it are read before any of it is removed, per the rule preserving local intent.
The statement is a property of the default shape of development guidance, a
guideline as that head argues, and the
components guidance defines the integrated test in the same words, for the tests a shared test
Component holds.

Testing through the public API drives the improvement of that API, shows where it lacks, benefits
its consumers, such as those who write extensions, and shows code that is unreachable or has effects
a dependent cannot observe, which a unit test inside the crate cannot test either, probably a sign of
a defect in the design or of dead code. The rule is scoped to the integrated test, and to no mock
environment in particular, since not every project uses mocks or serves other projects. Its nearest rival, every test through the public API,
moves the unit tests under a `tests/` directory, whose integration tests reach only public items: a unit test often
runs over private functions, which such a move makes public or whose tests it drops, so the guideline
leaves a unit test where it is.

**Applies to:**

- `*`

## The situations code is designed for

### Code is designed for the operating conditions its Component states, and a repair that serves only a situation outside them is not made `##code-designed-for-its-operating-conditions`

Code is designed for the operating conditions its Component states, where it states any. A failure
that only a situation outside them produces is no defect, and a repair that serves only such a
situation is not made. With none stated, every situation is in scope.

A Component states its operating conditions in one head of its design home, written when a design
or the triage of an adversarial review first needs them, and only where its reason passes the record gate of session guidance and a placement test of
recording guidance places it in a head. A situation is inside
the operating conditions where no such head of the Component excludes it. Whether the line falls
between a concurrent actor during a run and an unusual state that exists before it is each
Component's to decide in that head: this rule draws none, since a static case is usually covered by
the one check before the first write that the floor below keeps, and no line holds for every
Component. No setup step asks a project for its operating conditions: they enter a project when a
design first needs them, where the design activity opens a thread on them, or at the triage of an
adversarial review.

**What is still owed outside the operating conditions.** No correct result, no recovery and no
cleanup. A guard is kept, or added, only where it is one check at a site that already performs the
operation, such as a compare-and-swap of a ref, or a read of the destinations before a batch of
writes. A failure the code itself observes is still reported, by the exit code its command owes, as
`design@check@fix-exit-code-after-a-write` does: what is not owed is the detection of a situation the code cannot see. The rival that owes nothing at
all drops the compare-and-swap, which costs the same call as a plain write, and gains nothing.

**When a situation is added to the operating conditions.** Where both hold:

1. it is outside the intended use, the uses the project's goals serve; a situation that a system the
   project is developed or delivered on produces in ordinary use is never outside it, per
   `principle@no-system-a-target-project-uses-is-excluded`;
2. covering it needs more than the floor's guard, one check at a site that already performs the
   operation.

The session argues the exclusion and records it in the operating conditions head. Where one limb
fails, the record ranks the outcome: a situation inside the intended use is never excluded, and a
repair of it that needs more than one site goes by the centralise rule below; a situation outside
the intended use whose cover is the floor's guard is covered by it. A
situation an actor reaches through an input the code accepts is excluded only where the operating
conditions head argues the exclusion against the review assumptions about unsafe code, whose ground is
that the adversarial axis covers every accepted input. Every exclusion put to the owner was not
kept: `rejected@knowledge-architect@exclusion-put-to-the-owner`.

**The centralise rule.** Where the operating conditions leave a case the code would handle at
several sites, the design discussion and the session that writes the code look for a shape that
handles it at one site. Accumulating each write as a path and its bytes from pure functions, checking
every destination once, then writing all, is such a shape, an instance of
development guidance, as `design@check@fixes-after-a-full-check` builds it;
where the operating conditions exclude a concurrent writer during the writes, such a writer leaves
a state not cleaned up. Where a review finds such a case after the code is written, the development procedure's triage of the adversarial review's failures holds what follows. Repairing in place at every site is the
shape that spreads special cases over several functions. In this repository, the one site of a
guard or of a centralising shape that is an operation in git's terms is the `git` library, per
`principle@an-operation-in-git-s-terms-is-the-library-s`.

A guard written before its Component's operating conditions head, which serves only a situation
that head excludes, is removed when a change touches its code, citing the head; no sweep removes
such guards at once, since each guard's removal is judged against a head that the design of that
code writes.

The rule serves `goal@the-workflow-leads-to-better-code`: a target project's code is reviewed
adversarially as this repository's is, so the rule ships to every target project as shared guidance, and a project's choice is only whether, and which, operating conditions it states.
The argument is the one `principle@workflow-designed-within-expectations` makes for instructions
and checks, carried to code: the situations an adversary, an environment or a concurrent actor can
create have no limit, so without a bound on the situations served, the repairs grow with each one
found, as special cases handled at several sites. The owner reported that in code with a large
untrusted surface, the repairs an adversarial review asks lead there, and to slower code, possibly
less robust in the intended use; the holder heads of `history`, such as
`design@history@a-holder-reaches-the-commits-through-no-backup-ref`, are such repairs, and the rival
guard of `design@history@reword-refuses-no-range-another-ref-points-into` would have refused the
intended use. The two bounds stay apart: the expectations bound instructions and checks by the
owner's behaviour and the project's shape, and operating conditions bound code by the situations it
runs in. The nearest rival widens that principle to code: its expectations ship as the scope test of
edits of the shared guidance and cover the owner's behaviour and the project's shape, where operating
conditions differ per Component and bound code.

**Applies to:**

- `*`


**Relies on:**

- `principle@workflow-designed-within-expectations`
- `principle@no-system-a-target-project-uses-is-excluded`
