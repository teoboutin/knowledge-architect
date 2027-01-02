# Where the pool lives

`<pool>` below is `path@agent-config@worktrees/` in the principal checkout,
which is the clone's first working directory.

## Why does the pool sit in the principal checkout, and not under `.git`? `subject:pool-location`

It started under `.git/klarch/`, which needs no ignore rule. The owner had
preferred an ignored directory, and agreed on the condition that writing there had "no
unforeseen consequences". We tried it in one harness and found none.

### What went wrong under `.git`

| Date in 2026 | What happened |
| --- | --- |
| 6 December | A session had used Claude Code's `EnterWorktree`. Its reviewers were refused every path under `.git/`. |
| 14 December | A reviewer could not make a trial project in scratch, because `klarch init` refuses a path inside a Git directory. |
| 15 December | The owner had to approve every command of a Codex session. Part of the cause was that Codex protects `.git`. |

The owner then called the place poorly chosen, and an ignore rule "a relatively
cheap cost". Our trial had shown that an agent could write there that day, in one
harness, in one state. It could not show more.

A directory under `target/` would be deleted by `cargo clean`. One outside the
project is outside what a harness lets an agent edit.

### Every session finds the same pool

| Purpose | Path |
| --- | --- |
| A slot | `<pool>/slots/<n>` |
| A feature worktree | `<pool>/features/<name>` |
| An agent's files | `<pool>/scratch/<take id>/<agent>` |
| When a slot was last used | `<common>/klarch/slots/<n>` |
| What a take gave to whom | `<common>/klarch/takes/<take id>` |
| The lock of `design@worktree-pool@one-command-at-a-time` | `<common>/klarch-worktree-turn` |

`<common>` is the Git directory that all worktrees of a clone share. A session in a feature
worktree must take slots from the same pool as everyone else. Without that, the owner
said, "this whole reviewer slot thing no longer serves any purpose". So
the paths never depend on where the command runs.

Records stay in Git's directory. Agents have no need to edit them.

### Costs that remain

- Cargo reads configuration files in the directories above. A slot can pick up a key from
  the principal checkout that its own commit does not have. To test a claim about
  Cargo's configuration, use a repository outside the project.
- A harness can list a project's skills once for each slot. See
  `issue@worktree-pool@a-session-whose-agents-work-in-slots-lists-every-skill-again`.

### A pool made by an older version is not read

Version 0.12 kept its pool under `.git/klarch/`. For a while each new number was
also reserved there and both places were searched, for the case where two versions
worked in one clone. Nobody had met that. The code caused a failure on Windows and took up a
good part of the pool. The owner prefers that such conflicts be settled by the changelog, which
says how to clear the old slots first.

If the layout changes again, first ask who has slots in the old one, and whether they
could simply clear them.

- `relies-on` `grounding@harnesses@claude-worktree-entry`

## Why must a project ignore `target/`? `subject:build-output-is-ignored`

Agents build in slots and feature worktrees, so build output appears in
`target/`. `take` and `feature` ask whether the project ignores it, and refuse
with the rule to add if not. `klarch init` writes the rule in every new project, per
`design@cli@rust-scaffold`.

### Build output looks like work otherwise

- An agent could commit it with `git add -A`.
- Rewriting history and the gate `clean` would refuse, since both want a clean tree.
- Git would refuse to remove a feature worktree that holds a build.

### Your own ignore file does not count

Our tools leave a user's own ignore file out, per
`design@git@per-user-ignore-file-left-out`, so that a check gives the same answer on every
machine. The rule goes in the project's `.gitignore`, where everyone gets it, or in
`.git/info/exclude`.

### Ask in the place that was asked from

`take` asks this about the directory it runs in. It does not ask again in
the slot, because an old commit may date from before the rule, and someone may well want
to examine one. The build in the slot survives without the rule, since the clean
spares it by name.

The principal checkout's `.gitignore` also needs a rule for the pool itself. `take`
prints the line to add.

- `relies-on` `design@git@per-user-ignore-file-left-out`

## What happens to a pool command in a trial repository? `subject:the-pool-is-the-repository-s-own`

An agent makes a trial repository in its scratch directory and runs a pool command there. The
search for a manifest goes upwards, past the trial, and finds the project around it. In a trial,
`worktree prune --unused-for 0` then deleted the outer project's released reports. The person who typed
it meant a repository made to be thrown away.

### Compare the two repositories before anything runs

`cli` asks Git for the common directory of the working directory and of the project it found.
Where they differ it refuses and names both. A slot or a feature worktree shares that directory with
the principal checkout. It keeps its pool even at a commit from before the project had a manifest,
where the search goes past it. A submodule without a manifest is refused.

`design@cli@a-manifest-above-the-work-tree-is-another-repository-s` answers a similar
question for every other command and compares top levels. Those commands read the files of one worktree, and
the pool belongs to all of them.

A scratch directory is a repository of its own, so a pool command there is refused as well. See
`design@worktree-pool@git-stays-in-scratch`.

### What the pool does not serve

- Two projects in one repository share the slots. A take for one deletes the build of the
  other, since it keeps only its own `target/`.
- Submodules are not checked out in a slot. One that a holder checks out is not reset either, per
  `issue@worktree-pool@a-submodule-in-a-slot-is-not-reset`.
- A bare clone has no principal checkout, and so no pool.
