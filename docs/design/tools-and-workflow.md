# knowledge-architect design: What the tools and the workflow hold to together

## 7. What the tools and the workflow hold to together

### A project's record lives in its repository, as files and commit messages, never in an external tracker `##the-record-lives-in-the-repository`

Every home the workflow gives a kind of recorded item, and every home a project gives a kind of its
own, is a file or a directory of the project's repository, and a reason recorded beside code or
agent-facing text sits in that text and in the message of its commit. An agent reads and edits the
record as it reads and edits any other file, and each commit holds the record as it stood with the
code of that commit. A discussion kept on a hosting service, such as a pull request's, is admitted:
the decisions it reached are recorded in the repository.

Three goals each give a constraint:

- `goal@records-reach-their-reader`: a recorded item is cited where it bears,
  by a reference the checker checks, so the item sits where such a reference can name it;
- `goal@documentation-stays-consistent`: in a tree that passes the checker,
  nothing cited in the texts the checker reads is missing, so what is cited is in that tree;
- `goal@agents-work-without-drift`: what agents build stays within the design
  the project has recorded, so the recorded design is readable in the checkout an agent works in,
  as it stood at the commit the agent works on.

The nearest rival keeps entries, such as what is outstanding, in an external tracker that an agent
reaches through a separate tool. The checker reads the files git lists in one tree, per
`design@model@git-supplies-the-walk`, and resolves a reference against a tree it reads so, and nothing outside one: an entry
in a tracker can be the target of no checked reference, it is not versioned with the code, and no
commit's check reads it.

**Relies on:**

- `design@model@git-supplies-the-walk`

### A tool of knowledge-architect that writes into a project loses nothing the project wrote `##a-tool-s-writes-lose-nothing-the-project-wrote`

A command of knowledge-architect that writes into a project neither overwrites nor removes content
the project wrote. Where a write would do either, the command refuses before its first write, or
keeps what stands and reports it. What the project wrote is every byte of its tree but three
kinds: a file at a path this version's installed text is installed to, even where it was edited by
hand, and a file of the generated list, both knowledge-architect's by their path, per
`design@check@owned-namespace-check` and `design@check@safe-fix-definition`; and what the run
itself wrote.

What the rule admits today:

- `init` and `new-component` keep each hand-written document that exists, and each refusal comes
  before the first write, per `design@create@init-keeps-existing-files` and
  `design@create@init-asks-no-confirmation`;
- `new-component` keeps every byte of the manifest it does not change, per
  `design@create@component-manifest-edit`;
- `check --fix`, `index` and `install-agent-skills` write only files of those two kinds, per
  `design@check@safe-fix-definition`, `design@check@index-takes-no-dry-run` and
  `design@check@owned-namespace-check`;
- the hand mutation writes a file's earlier content back only over the mutant the run wrote, per
  `design@mutate@restore-by-comparison`.

`goal@agents-work-without-drift` has agents carry a project's work with less
supervision, so a command an agent runs writes with no person reading first what it would replace.
`goal@every-target-project-can-adopt-it` has an existing project adopt
knowledge-architect by bringing the documents it holds into conformance, so `init` runs over a tree
that holds what the project wrote. The owner argued, with a hedge, that such a loss
makes a tool poor to use.

The nearest rival overwrites or removes, lists what it did, and leaves the recovery to git. No
commit holds a project's uncommitted content: `init --vcs none` runs where no repository exists,
and the hand mutation runs over uncommitted work, so a line printed after the write recovers
nothing.

One case is not settled: a file of the installer's namespace that the version does not ship.
`design@check@owned-namespace-check` gives it to the install, which removes it, whoever wrote it,
and so does `check --fix`, per `design@check@fix-scope`, on which `init` and `new-component` end.
The owner held, of `init`, that removing such a file where the project wrote it is a loss, which
the run refuses before it writes. `issue@create@init-outside-a-worktree-deletes-an-owned-file-silently`
holds the work that reconciles the two.

### A project-relative path that a tool prints is spelled with `/` on every system `##printed-paths-with-slashes`

A project-relative path that `model`, `check`, `query`, `create` or `xtask` prints, or writes in a repair
it suggests, is spelled with `/` on every system the tools run on, per
`design@knowledge-architect@platforms-served`, whatever call prints it, through the function of
`design@model@path-spelling-home`. That the path is project-relative is what decides. An absolute path,
or one the user gave, is printed as the system writes it, as the paths of the `--out` directory of
`worklist` are, and a manifest row or a listed name that the model refuses is printed as it was written.
`git` spells the paths it prints by a function of its own, per
`design@git@paths-to-git-with-slashes`. Two other crates print a path. Those of `transcript` are no
project's: they are absolute, or relative to the transcript directory, as `Corpus::name` of
`path@transcript@src/reader.rs` gives them, and under `show --redact` their private part is written
as a placeholder, per `design@transcript@home-paths-from-tilde`. What `mutate` prints on Windows is outstanding, in
`issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`.

A reference and a markdown link are spelled with `/`, and a path that Rust joins holds `\` on Windows. So
a repair such as `path@<anchor>@<dir>\<file>`, followed there, passes the check there and fails it on
Linux. A test that compares a printed text fails where the two spellings mix, so the gates on Windows
hold the rule for each text a test reads.

The nearest rival builds every `PathBuf` with `/`: its sites are each `join` and each `push`, more than
the sites that print, and each is one to forget. A change of `Finding` alone lost: other sites print a
path, and a finding's text can hold `\` as a character of its own.

**Relies on:**

- `design@knowledge-architect@platforms-served`

### No check and no gate reads the history before the base of the branch it judges `##no-history-beyond-the-branch`

Every check of the checker and every gate of the gates library judges the tree it is given and,
where it judges commits, the commits of the branch alone: `commits` takes an explicit range that
starts at the branch's base, per `design@check@check-reads-no-range-of-history`, and no check
compares a file with its content at a tag, a release or any commit before that base. A question to
git about the base itself is within the rule: the gate `rebased` of `path@gates@src/gates.rs`, which
`--require-rebased` runs, per `design@gates@rebase-checks-behind-a-flag`, asks whether the base the
project passes is an ancestor of `HEAD`, by `git merge-base --is-ancestor`, and a check that asks whether the range it lists is complete, as
`issue@git@a-shallow-clone-shortens-the-range-commits-judges` needs, asks the same kind of question.

A check that read past history would cost each run more with every commit the project makes, with
no bound the project controls, for every future run. `goal@every-target-project-can-adopt-it`
holds every target project as one that can adopt knowledge-architect, so a check is written for
the histories consumers have, with rewritten tags, shallow clones and imported squashes, each of
which would cost design and code of its own.

The nearest rival is a check that a released section of a changelog equals its content at the
version's tag. Its comparison with the tag reads history before the branch. The owner judged the
value of that check relatively low, believing that any review would flag a released section changed
in content easily, even without being asked to watch for that case: a judgement of expected use,
open to challenge. A narrower rival that
compares within the branch alone, and reports a released section the branch changes, cannot tell a
rewording that keeps the meaning from a change of the content that
`design@knowledge-architect@changelog-section-fixed-at-release` refuses: no comparison of bytes or
of sets tells the two apart.

### An ask of a target project is one the scope goal names, or a property an installed instruction or a tool of knowledge-architect relies on with no other mode shipped `##ask-by-reliance`

An ask of knowledge-architect has one of two sources:

- **the asks `goal@serves-one-kind-of-project` names**, which knowledge-architect's owner sets and
  changes, per `goal@the-owner-decides`;
- **every other ask**, a property of a target project that an instruction of the installed text, or
  a tool of knowledge-architect, needs, where knowledge-architect ships no other mode that serves
  its absence: in a project that lacks it, the instruction fails or the tool gives a wrong result.
  Whether to ship such a mode or to ask the property is decided by the head that creates the
  reliance, and that head states the ask and holds it on its argument.

Which asks wait on the owner's word is `goal@the-owner-decides`: an ask
`goal@serves-one-kind-of-project` names does, and neither the means a recorded decision gives that
ask nor an ask of the second source does. Those are added, changed or removed on their head's
argument, and the change reaches the owner as every decision of the agents does. Taking a tool in
ships it, offered or recommended, and asks
nothing by itself. How an ask is met in every target project, the part relied on, is
knowledge-architect's decision; how one project meets the rest is its own.

What the rule admits today:

- the asks the scope goal names: the project is a git repository, which the checker also runs; it
  uses both the workflow and the checker, the empty harness list keeping the checker's use without
  the workflow possible, per `design@check@agents-table`; and its agents run under the `claude`
  harness, which the installed text is written for. Their means are recorded decisions, not parts
  of the named asks: the repository found by git from the project's directory, per
  `design@git@repository-variables-dropped`, and git 2.36 or newer, per
  `design@git@git-floor-for-commit-trees`, are means of the git ask, and each rule of the checker
  is a means of using the checker;
- the maintenance crate, whose commands the installed text names, per
  `design@agent-skills@maintenance-crate-ask`, the hand mutation among them, per
  `design@agent-skills@hand-mutation-ask`;
- one gates command whose exit code says whether every gate the project owes passes, which
  `skill@knowledge-architect-development` runs before each commit, per
  `design@agent-skills@one-gates-command-ask`;
- the documentation lints of a published crate, turned into failures by that command's clippy gate
  with warnings denied, on which the code-claims axis relies, per
  `design@agent-skills@documentation-presence-is-linted`;
- the lint on `unsafe` code, and in a crate that denies it rather than forbidding it,
  `clippy::undocumented_unsafe_blocks`, turned into a failure by the same clippy gate, on which the
  review's lack of a security axis relies, per `design@agent-skills@no-security-axis`.

What it leaves unasked: the shape of the gates command, the library and `cargo x gates`,
recommended, per `design@agent-skills@gates-convention`; the `doc` gate, recommended, and `cross_clippy`, offered, per
`design@gates@recommended-gate-list` and `design@gates@cross-clippy-gate`; and the diff mutation
sweep, per `design@agent-skills@diff-mutation-sweep`, since nothing relies on them; and a state
that a head serves by a mode it ships, such as the by-hand line of
`design@agent-skills@standing-authorization-is-a-workflow-opt-in` and the report returned as text of
`design@agent-skills@refused-report-returned-as-text`. The setup skill lists every ask, per
`design@agent-skills@asks-stated-in-installed-text`. Whether the checker checks an ask is
`design@knowledge-architect@ask-checked-where-cheaper`, and when an ask it does not check is read is
`design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`.

The constraint derives from `goal@serves-one-kind-of-project`: knowledge-architect guarantees its
working only as far as a project follows what knowledge-architect asks, and builds nothing only to
serve a state that does not follow an ask, other than what helps a project follow what
knowledge-architect asks, so an ask bounds both the guarantee and what is built. For a property
nothing relies on, both bounds are empty: a project that lacks it loses nothing of
knowledge-architect's working, and nothing would be built only for its absence. Whether a property
is relied on is read in the shipped text and the tools.

The nearest rival makes a tool taken in that judges a project's quality, a gate or a check, an ask.
It makes every gate of the recommended list an ask, while a project edits its own list, removing a
gate that no ask needs included, per `design@gates@a-project-holds-its-gate-list`; and it makes
asks that no behaviour of knowledge-architect depends on, since nothing fails in a project without
them. `goal@the-workflow-leads-to-better-code` is served by the recommendation, which
`klarch init --rust` writes, per `design@create@rust-scaffold`: an ask would add only that a project
which removes a gate does not follow it. The rival also needed a definition of a tool that judges
quality, and that definition left the hand mutation and cargo-mutants to argument.

**Relies on:**

- `design@gates@a-project-holds-its-gate-list`

### An ask is a rule of the checker where a mechanical check of it costs less than an agent's reading and cannot be escaped `##ask-checked-where-cheaper`

An ask of `design@knowledge-architect@ask-by-reliance` becomes a rule of the checker where checking
it mechanically is easier than an agent's reading, and no shape a project can give the property
passes the check without meeting the ask. An ask the checker does not check is verified by reading,
on the occasions of `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`. A check
that costs more than a reading and gives a better result is neither required nor excluded here.

The constraint derives from `goal@tasks-a-tool-does-better-are-the-tool-s`: a recurring task goes
to a tool where the tool does it at a lower cost to the agent than the agent's own means, so a
complete check that costs less than a reading is the checker's.

The nearest rival makes every ask a rule of the checker. The hand mutation,
`design@agent-skills@hand-mutation-ask`, defeats it: a project can wire `cargo x mutate` in many
shapes, and a check of one shape is passed by another that does not run the mutation, so no
mechanical check of it is complete, while an agent verifies it by reading the maintenance crate's
main, one file.

**Relies on:**

- `design@knowledge-architect@ask-by-reliance`
- `design@agent-skills@hand-mutation-ask`

### An ask the checker does not check is read at adoption and at the pin move that adds it, by no standing audit `##ask-read-at-adoption-and-at-its-pin-move`

An ask that `design@knowledge-architect@ask-checked-where-cheaper` leaves to reading is verified at
adoption, by the setup skill, and at a pin move, through the Migration entry of the version that
adds it, which the pin move reads, per `design@knowledge-architect@changelog-the-pin-reads`. The two
occasions are the moments an ask enters a project: its adoption, and the version of
knowledge-architect that adds the ask.

The two occasions over a standing audit axis that verifies every ask again: the session ranked the
reading such an axis costs in every audit above the cost of an ask that lapses after adoption
unseen, which no goal ranks.

**Relies on:**

- `design@knowledge-architect@ask-checked-where-cheaper`
- `design@knowledge-architect@changelog-the-pin-reads`
