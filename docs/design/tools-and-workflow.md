# knowledge-architect design: What the tools and the workflow hold to together

## 7. What the tools and the workflow hold to together

### A printed project-relative path is spelled where it is printed, not where it is joined `##a-printed-path-is-spelled-where-it-is-printed`

A project-relative path that `model`, `check`, `query`, `create` or `xtask` prints, or writes in a
repair it suggests, is spelled as `principle@printed-paths-with-slashes` has it through `model`'s
function `slashed`. `git` spells the paths it prints by a function of its own, per
`design@git@paths-to-git-with-slashes`. Other crates print a path too. Those of `transcript` are no
project's: they are absolute, or relative to the transcript directory, as `Corpus::name` of
`path@transcript@src/reader/corpus.rs` gives them, and under `show --redact` their private part is written
as a placeholder, per `design@transcript@home-paths-from-tilde`. The pool prints absolute worktree
and scratch paths as the system writes them. New allocations use the principal
checkout. Existing worktrees under the common Git directory remain discoverable
under `design@worktree-pool@pool-location`. The paths of the
repository that `history` reports are relative to the top level of the repository whose history it
reads, and printed as git names them, from git's own output, which spells them with `/` on every
system, so `history` needs no spelling function, and `git` publishes none: a public function of
`git` that spells a path for what is printed loses to
`principle@an-operation-in-git-s-terms-is-the-library-s`. The path of a message file `reword` cannot
read, printed as the caller gave it, and the working directory `cli` names in an error of
`klarch history`, printed as the system writes it, are no paths of the repository. `gates` prints a
gate's log path, written `target/gates/<gate>.log` with `/` in its own text, and the clean gate's
paths as git prints them, with `/` on every system, as `history` does; the log directory it names
when it cannot create it is the project's root as the system writes it, joined with `target/gates`
spelled with `/`, which Windows also reads as a separator. What `mutate` prints on Windows is outstanding, in
`issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`.

The nearest rival builds every `PathBuf` with `/`: its sites are each `join` and each `push`, more than
the sites that print, and each is one to forget. A change of `Finding` alone lost: other sites print a
path, and a finding's text can hold `\` as a character of its own.

**Relies on:**

- `principle@printed-paths-with-slashes`
- `principle@an-operation-in-git-s-terms-is-the-library-s`

### An ask the checker does not check is read at adoption and at each pin move, by no standing audit `##ask-read-at-adoption-and-at-its-pin-move`

Verify the prerequisites that `principle@ask-checked-where-cheaper` leaves to
reading at adoption and again at each pin move. Setup reads the configuration
and consumer record. Crossed Migration entries identify changed requirements
under `design@knowledge-architect@changelog-the-pin-reads`. An unchanged
requirement can also lapse while a project stays on one version.

The two occasions over a standing audit axis that verifies every ask again: the session ranked the
reading such an axis costs in every audit above the cost of an ask that lapses after adoption
unseen, which no goal ranks.

**Relies on:**

- `principle@ask-checked-where-cheaper`
- `design@knowledge-architect@changelog-the-pin-reads`

### No head of the root states an operating condition shared by every tool `##no-root-operating-condition`

Each Component states its own operating conditions, per
`principle@code-designed-for-its-operating-conditions`, and no head of the root states one that
every tool of this repository shares. The nearest rival, a root head with the condition "while a
command runs, no other process writes the refs, the index or the files it reads or writes", does not
hold for every tool as written: the worktree pool exists for concurrent agents of one clone, per
`design@worktree-pool@slot-lease`; `mutate` keeps an edit made to a file while a run is under way,
per `design@mutate@restore-by-comparison`, and a later run safe against a command a killed run left,
per `design@mutate@hard-kill-leaves-the-command`; and several agents may share one tree on disjoint
files, which `issue@methodology@how-parallel-work-is-partitioned-among-agents` records as safe. A
shared condition with one exception per tool is the per-Component statement written in one place,
and it states bounds for Components that no design or triage needed.

**Relies on:**

- `principle@code-designed-for-its-operating-conditions`

### An operating condition of a tool knowledge-architect ships is an ask of the second source, stated by the tool's operating conditions head and listed by the setup guidance and the tool's README `##shipped-tool-operating-condition-is-an-ask`

An operating condition of a shipped tool, a command or a library of knowledge-architect that a
target project runs, meets the second source of `principle@ask-by-reliance`: a property of a target
project that the tool needs, where knowledge-architect ships no other mode that serves its absence,
and without which the tool gives a wrong result. The tool's operating conditions head states it and
holds it on its argument; setup guidance lists it among the asks; the tool's README lists it among what a user
must respect.

What sets it apart from an expectation of `principle@workflow-designed-within-expectations`: an expectation is how the owner drives the agents, or the shape of the project,
which no agent can bring about; an operating condition of a shipped tool is how an agent uses that
tool in a target project, which the agents doing the work can follow. So that principle's sentence
on asks, which speaks of an expectation, does not reach it.

It reads `goal@serves-one-kind-of-project` so: knowledge-architect guarantees its working as far as a
project follows its asks, and an operating condition of a shipped tool is one of them, listed to
the adopter. The rival reading, an operating condition that is no ask and bounds the guarantee
unlisted, loses: a project that follows every ask would lose the guarantee without being told at
adoption. The intended use that bounds such a condition, per
`principle@code-designed-for-its-operating-conditions`, is every use a target project may make of
the tool under the conditions and the asks of that goal; that no current target project makes a use
is no ground to hold it outside, per the goal's last paragraph.

The rival that reserves each such condition to the owner's word, as an addition to the asks
`goal@serves-one-kind-of-project` names, needs a change of `goal@the-owner-decides` or a reversal of
`principle@ask-by-reliance`, which no argument for this case supports.

For a condition that only the caller can satisfy at run time, setup explains
how to provide it and what remains unchecked. Deliver the action again at
the point where that caller controls it. For example, setup can explain
process isolation, but cannot check that a future investigation has finished.
The brief asks each worker to finish its commands or report unfinished activity
under `design@agents@worker-conditions`. Grounding and review tell the caller
how to inspect a retained lease before release. The risks and cost are visible
before dispatch under `design@cli@launching-routes-say-so`.

**Relies on:**

- `principle@ask-by-reliance`
- `principle@code-designed-for-its-operating-conditions`

### The base of a project's branches is one manifest key, `[project] base`, which every tool that needs it reads `##the-branch-base-is-one-project-key`

The revision a project's branches are cut from and merge into is one key of the manifest,
`[project] base`, which `model` parses and refuses where it is empty, opens with `-` or holds
whitespace, and which every tool that needs the base reads: the history commands, per
`design@history@range-and-base`, and `commits`, for the branch whose SHAs it refuses, per
`design@check@branch-shas-are-refused`. One key states one fact of the project; a key in the table
of each tool that reads it would leave a project to keep them equal by hand.

### The base key names a whole revision, and a project names its remote alike in every clone `##the-base-key-names-a-whole-revision`

The value of `[project] base`, per `design@knowledge-architect@the-branch-base-is-one-project-key`,
is a whole revision, such as `origin/main`, and a project names the remote alike in every clone.
A remote-tracking ref lies in git's common directory, so it resolves alike in every worktree of a
clone, a feature worktree's included. The owner reported that `origin`, the name `git clone` gives the remote, is the name most people
work with, as far as the owner knows, and judged that naming it alike in every clone is a small
requirement for an adopting project. The rival, a key naming the branch alone with its remote read
from the checkout's configuration, finds none where the base is needed: a branch has no upstream
before its first push, since `cargo klarch worktree feature` starts it from a commit; a checkout of
one commit, as `path@knowledge-architect@.github/workflows/ci.yml` makes, leaves HEAD on no
branch; and in a fork the branch's remote is the fork, not the repository it merges into. The
local main branch's remote, read instead, needs a local main branch that a checkout of one commit
need not hold. The cost: in a clone whose merge target is another remote's, as a fork's clone whose
`origin` is the fork, the key names a base that lags the merge target, which shows as findings
whose repair names a fetch, or names nothing, which refuses the run; such a clone passes `--base`
to the command.

**Relies on:**

- `design@knowledge-architect@the-branch-base-is-one-project-key`
