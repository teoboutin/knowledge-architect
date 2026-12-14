# knowledge-architect principles: The checker

The principles on what a check reads, what a finding says, and what a fix and a generated file may hold.

## What a check reads

### Nothing about a project is compiled into the tool, and the project's own files declare every list a check reads `##nothing-of-a-project-is-compiled-in`

Every list a check reads comes from the project's `knowledge-architect.toml`, or from a file of the
project that already declares it: the components, the locations, the registers and the walk's
exclusions are the manifest's; the changelog crates are the Components `[changelog] components`
lists, or, where it lists none, those whose `Cargo.toml` declares a package Cargo would publish,
since a second list by hand beside the `Cargo.toml` files would drift, per
`design@model@changelog-crates-are-listed-or-published`. The manifest is also the marker that makes a
directory a project root. So one binary checks any project, a copy of a mock project included, with no special case in the code. A path that must not be
checked is declared in the manifest, in one place, with its reason beside it.

The constraint derives from `goal@every-target-project-can-adopt-it`. A list
compiled in for one project is a list every other project is checked against. It also keeps the
tests honest: a mock runs the same code path as a real tree, so a test over a mock tests the
code that checks the real tree.

These are compiled in, and none of them describes a project:

- **What the word _component_ means**: the documents a component carries, the four built-in
  component registers and the registers `goal` and `principle` the root alone carries, per
  `design@model@components-carry-the-same-documents`, `design@model@registers-are-declared`,
  `design@model@goal-register-carried-by-the-root-alone` and `design@model@design-principles`, and
  the starting text
  `init` and `new-component` write in each document and home: a title and a line on what it
  holds, or that it holds no entry yet, with no entry, no reference and no link, so it passes every check in any project, and no
  goal, which is the owner's to state, per `design@agent-skills@goals-change-through-goal-setting`;
  the root CLAUDE.md is the primer's import line, on its first line per
  `design@check@import-on-first-line`, then its title, since what every root would say alike is the
  primer's, per `design@agent-skills@primer-limit`.
- **Where plan documents live**: the anchor `plans` at docs/plans/ of the root and its two
  plan types, per `design@model@plans-dir-fixed`, with the layout of a plan document's directory
  and its one frozen location, a milestone's harvested/, which leaves the walk by construction,
  per `design@model@a-harvested-slice-is-frozen`. It is the tool's convention for a kind of
  document every project has, not a fact about one project.
- **The directory of each Component of the tool's own source**, so that its string literals are
  read as data, per `design@check@checker-directories-are-compiled-in`.
- **Each crate's own directory and package name**, so that a binary built from another checkout
  is refused, per `design@check@a-foreign-build-is-refused`.
- **The agent harnesses it knows, and the installer's namespace in a project's agent
  configuration**, per `design@check@agents-table` and `design@check@owned-namespace-check`: what
  this tool writes, not what a project holds; and what a harness writes that the tool reads, the
  layout of Claude Code's transcripts and the values its reader knows, per
  `design@transcript@transcript-format-tolerated-and-reported`, which describe the harness, not a
  project. The files `init --rust` writes are of the same kind:
  the setup skill's snippets, per `design@agent-skills@rust-templates-one-home`, with the version
  and the checkout variable derived from the project's name filled in.
- **The grammar of a crate's changelog and the classes of its entries**, per
  `design@model@changelog-entry-categories`. The classes are patch, minor and major, Cargo's
  semver, which `goal@serves-one-kind-of-project` fixes, so the rival, classes declared in the
  manifest, would let a project declare a class Cargo does not read. The grammar is the tool's
  convention for a kind of document, as the plans layout is. The categories are the project's,
  declared by `[changelog] categories`, which is required.

**Constrains:**

- `cli`
- `check`
- `model`
- `query`
- `create`
- `transcript`
- `worktree-pool`
- `history`
- `git`
- `cargo-reader`
- `gates`
- `mutate`
- `testing`
- `agent-skills`

### No check and no gate reads the history before the base of the branch it judges `##no-history-beyond-the-branch`

Every check of the checker and every gate of the gates library judges the tree it is given and,
where it judges commits, the commits of the branch alone: `commits` judges the range it is given,
from the branch's base in the gates, or HEAD alone, per
`design@check@check-reads-no-range-of-history`, and no check
compares a file with its content at a tag, a release or any commit before that base. A question to
git about the base itself is within the rule: the gate `rebased` of `path@gates@src/gates.rs`, which
`--merge-ready` runs, per `design@gates@merge-checks-behind-one-flag`, asks whether the base the
project passes is an ancestor of `HEAD`, by `git merge-base --is-ancestor`, and a check that asks whether the range it lists is complete, as
`issue@git@a-shallow-clone-shortens-the-range-commits-judges` needs, asks the same kind of question. So does
`commits` asking git for the merge base of the base and the newest commit it judges, where the
branch whose SHAs it refuses starts, per `design@check@branch-shas-are-refused`.

A check that read past history would cost each run more with every commit the project makes, with
no bound the project controls, for every future run. `goal@every-target-project-can-adopt-it`
holds every target project as one that can adopt knowledge-architect, so a check is written for
the histories consumers have, with rewritten tags, shallow clones and imported squashes, each of
which would cost design and code of its own.

The nearest rival is a check that a released section of a changelog equals its content at the
version's tag. Its comparison with the tag reads history before the branch. The owner reported the
value of that check relatively low, believing that any review would flag a released section
changed in content easily, even without being asked to watch for that case: a judgement of expected use, open
to challenge. A narrower rival that
compares within the branch alone, and reports a released section the branch changes, cannot tell a
rewording that keeps the meaning from a change of the content that
`design@knowledge-architect@changelog-section-fixed-at-release` refuses: no comparison of bytes or
of sets tells the two apart.

**Constrains:**

- `check`
- `model`
- `gates`
- `git`

**Relies on:**

- `design@check@check-reads-no-range-of-history`

## What a finding says, and what a fix and a generated file hold

### A finding names a cause only where the repair depends on which cause holds `##finding-names-the-repair`

A finding's action names the repair. It names a cause only when several causes can produce the
finding and each needs a different repair; the finding then tells them apart by naming each case
with its repair, as a dangling reference does for an unknown kind, an unknown anchor and an
undefined id. Where one repair is correct for every cause, the finding names that repair and no
cause. A cause adds nothing the reader needs to act, and it can be wrong: a stale generated index
is left by a hand edit, by an upgrade of the checker that changes the generator's bytes, and by a
branch that changes the generator, and a finding that names one of them misleads the reader in the
other two cases. The test is checkable per finding: list the causes that can produce it, and ask
whether one repair is correct for all of them. The rival condition, that a finding names no cause
where its repair is a safe fix under `principle@safe-fix-definition`, lost: the repair of a
generated file that fails in every earlier commit of a branch is a history edit, which is no safe
fix, and it is the same repair whatever left the file out of date. How a repair is
carried out safely is the project's rule for that operation, not the finding's text. This serves
`goal@adoption-is-easy`: the finding is what a consumer reads first.

**Constrains:**

- `check`
- `model`

### A fix is safe when its bytes are determined by the tree and the pinned version, and it writes or removes only files of the installer's namespace or of the generated list `##safe-fix-definition`

This is the test every fix must pass before `--fix` applies it. The files of the installer's
namespace are knowledge-architect's by their path, per `design@check@owned-namespace-check`, and
how a fix counts them is `design@check@a-fix-counts-the-installer-s-namespace-whole`. A fix that
makes a choice, or touches git or a hand-written file, would rewrite what a writer meant, so its
repair stays the reader's. The test is what keeps `--fix` safe to run after every edit, which serves
`goal@agents-work-without-drift`.

**Constrains:**

- `check`

**Relies on:**

- `design@check@owned-namespace-check`

### A generated file's content is a function of the walked tree `##generated-files-are-pure`

No generated file holds hand-written bytes: not a file-register `index.md`, and not a file an
extension generates. Each is what its generator returns over the model, which is what lets the
check verify one by regenerating it and comparing, as `path@check@src/check/generated.rs` does,
rather than by writing the file and reading it back.

**The purity is a property to preserve, not one to observe.** A generator that embedded a
timestamp, a hostname, or anything the walk does not see would break both consequences at once: the
check would report a file stale that nobody had changed, and `index` would rewrite on every run.

**Constrains:**

- `model`
- `check`
