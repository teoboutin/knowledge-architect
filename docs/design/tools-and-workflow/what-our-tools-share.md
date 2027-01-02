# What our tools share

## How do our tools give the right answer in every project? `subject:agreement-across-tools`

The checker was written inside a game project of the owner and taken out of it in October 2026. Separating what belonged to that
game was a large part of making it useful elsewhere. Our own repository is one project too. A command that assumes
our Cargo alias works here even if it never reads the manifest.

Two commands can also read the same declaration and still disagree. On 21 December 2026 `show` and `check` answered
differently about some references. `design@query@show-a-path-of-every-component` has two of them.

Trying a project unlike ours exposes the first problem. Following one fact through several commands exposes the second.

### Derive project-specific answers from declared inputs `principle:declared-project-inputs`

Identify which facts vary between adopting projects. Trace each
to a declaration, an observation of the project or a documented
default. Try an adopter whose layout or command differs from ours.
Does the answer follow that project's inputs?

For generated material, identify the inputs needed to reproduce it.
A contributor using a different checkout should be able to tell why
their result differs. Check for incidental dependencies on the working
directory, local configuration or files outside the selected revision.

### Give each answer one authoritative computation `principle:one-computation-per-answer`

When two operations appear to answer the same question, compare
their inputs, scope and the meaning of the answer. Where these agree,
share the logic that determines it. Independent implementations can
drift each time one gains support for another case.

An independent check needs a different basis for its answer. An
oracle that repeats the production computation can reproduce the
same error and leave it undetected.

Where the questions differ, identify the facts both callers need.
A checker and an exploration tool should agree on which declarations
they found in the same tree. When an identity is missing, the lookup
refuses to answer and the checker reports the passage to repair. They
use what they found differently, and both have to notice the same gap.

Try changing one input that both use. Would each caller see the
change? Follow the result through selection and presentation. A
correctly resolved citation can still disappear from a reverse lookup.

### Where can the answers differ?

Whether generated instructions are current, and whether to repair them, need one comparison. Which exact bytes go into
Git's index is another question. See `design@check@generated-text-compared-without-line-endings`.

One answer can be offered through several interfaces. The principle is about computing it twice, not about showing it twice.

## How does a project say which branch its work merges into? `subject:the-branch-base-is-one-project-key`

With `base` under `[project]` in knowledge-architect.toml. The owner proposed one key for the whole project. A tool that takes something else for the base
gives a wrong answer without a sign. While `commits` took the start of the range it was given, a message that cited an
earlier commit of the branch by its SHA passed locally and was refused after the push.

### Who reads it

| Reader | What it does with the base |
| --- | --- |
| The history commands | Find the commits of the branch, per `design@history@range-and-base` |
| `commits` | Finds the branch whose SHAs it refuses, per `design@check@branch-shas-are-refused` |
| The gates that `init` sets up | Compare the branch with it. A manifest that cannot be read gives `main`, so that the gates still run and `check` can report it. |
| The generated handbook | Prints it in the commands of AGENTS.md and the methods |

`init` writes `main`, the branch on which its new repository starts. A project that merges elsewhere changes one line and runs `generate`.
`--base` replaces the key for one run. The program that runs this repository's own gates repeats `origin/main` in its source, since
`cargo x` starts without building the crates that read a manifest.

Nothing checks that the branch exists. The history commands and the gates fail with the name. `commits` goes on, since most of what it judges needs
no base, and says what it could not check.

### Name the remote too, and alike in every clone

A project that merges on a host writes `origin/main`. Such a ref resolves in every worktree of a clone, since they share
it. The owner calls it a "small requirement" that every clone name that remote the same. "origin is also the default name on a fresh
clone. Most people work with that afaik, and personnaly I always do."

They had first suggested to name only the branch and take the remote from the checkout. That fails where the base is
needed most. A new branch has no upstream before its first push, and CI checks out a commit with no branch at all.

In a clone of a fork, `origin` is the fork, which can be behind the repository that receives the work. Pass `--base` there. We reasoned this
out, and know of nobody who met it.

## Which project does a command work on? `subject:project-a-command-works-on`

An agent makes a trial repository inside its scratch directory, which lies in the project. It runs a command
there. The search for a manifest goes upwards and finds the real project.

### The nearest one, if it belongs to the same place

| Command | Which project |
| --- | --- |
| Most commands | The one with the nearest manifest at or above the current directory. They refuse if it belongs to another Git work tree. |
| `cargo x gates` | The one whose Cargo configuration defines `cargo x`. In a repository inside it, the gates run on the outer project. |
| `worktree` | The same, except that any work tree of the repository will do. A trial had deleted the reports of the real project, per `design@worktree-pool@the-pool-is-the-repository-s-own`. |
| `history` | The repository of the current directory. It uses a manifest only if that lies inside. |
| `transcript` | The one of its manifest, like most commands. In a Git work tree that has none, the repository, and outside Git the current directory. |
| `klarch mutate` | The nearest project inside the current work tree, or else the work tree. It needs no manifest. |

Until December 2026 `check --fix` and others changed the outer project in that situation. Whoever typed the command meant the
repository they were in. `design@cli@a-manifest-above-the-work-tree-is-another-repository-s` has the reasons for each case.

## How are paths printed, and from where are they read? `subject:printed-paths-with-slashes`

A path about the project is printed from the project's root, with `/`, on every system. It does not depend on where the command
runs. If you are in a subdirectory, open it from the root.

### Why `/` on Windows too

In November 2026 the tests ran on Windows for the first time. 118 failed, 60 of them because a printed path held `\`.
In a simulation, printing `/` everywhere brought the failures over separators from 98 to 7. The owner wanted projects to be able to build
and run their gates there.

A repair also has to work on every system. If someone on Windows copied a citation such as `path@<anchor>@<dir>\<file>`
from a message, the check would pass there and fail on Linux. Nobody has reported it.

### Which paths this concerns

| Path | How it is written |
| --- | --- |
| One of the project, in a report or in a suggested repair | From the root, with `/`. Use `slashed` of `model` at the place that prints it. |
| One that Git printed | As Git gave it, which has `/` everywhere |
| An absolute path, or one the user typed | As the system or the user wrote it |

`history list-large-paths` and the gate `clean` print from the top of the repository. In a project that lies in a
subdirectory, the same file then has two names. What `mutate` prints on Windows is
`issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`.

Paths are spelled when printed. Building each one with `/` from the start would touch many more places. We
compared them only by counting.

### Where a path you give is read from

From the current directory, as for `--message-file` or the directory of `new-component`. Two options count from
elsewhere. `mutate --file` starts at the root of the project, or at the top of the repository where `klarch` finds no
project. `init --component` starts at the project being made.

- `relies-on` `design@knowledge-architect@platforms-served`

## How far back does a check look? `subject:no-history-beyond-the-branch`

To the point where the branch left its base, and no further. The owner asked for this to be recorded when
someone proposed to compare each released section of a changelog with its tag.

### What it would cost to look further

The owner's reason is that "reading past history creates an infinetely scaling cost for all future piece of work, that we have no way to control".
They added "In this case it would be relatively light, but I don't want to invite these kind of ideas into the project".

It would also need much design and code for the unexpected cases in other projects, such as a missing tag or a
shallow clone. The owner finds the gain low. In the case at hand they believe any review would flag the change, "even without
specifically asking to watch this case". And a released text may be changed when its meaning stays, which no comparison can judge.

### What it allows

- `commits` judges the commits of the branch, or HEAD alone.
- Asking Git about the base itself is fine. The gate `rebased` asks whether the branch contains it, and `commits` asks where the
  branch started.
- `commits` may ask whether a branch or a tag still leads to a commit that a message names, per
  `design@check@lost-commits-in-messages`. It judges nothing that lies between, and a message that names no commit costs nothing.
- Someone who investigates can read as far back as they like. This is about what runs every time.

Which of their files it judges is a separate question, `design@check@only-the-newest-files-are-judged`.

## What may a tool replace in a project? `subject:tools-protect-work-outside-disposable-places`

In November 2026 `init` deleted a file that belonged to an older installation, and listed it as "fixed: removed". Asked whether avoiding
this should be a goal, the owner called it "more of a small, orthogonal design decision, because that happening would
arguably be bad ux".

Agents then made it a rule for every tool, under which nothing could ever be lost. It led to many guards against cases that only a
reviewer had met. `design@version-control@work-worth-protecting` tells what that cost. In December we narrowed the
rule for the tools that work on Git. They protect unsaved work against ordinary mistakes, give a quick way back after a rewrite, say
which places are disposable, and are otherwise no stricter than Git. We then extended that to all our tools.

### Protect project work when a tool changes state `principle:protect-project-work`

Protect unsaved work against ordinary mistakes. What is in the principal checkout, in a feature worktree or on a branch can
be the only copy. A tool of ours that would overwrite or delete what it did not make there refuses before its first write, or
keeps it and says so. Only the owner can make an exception to that. A file that Git ignores counts too. After a change that is hard to undo by hand, give a quick way back.

Say which places are disposable, and then treat them so.

| Disposable | Because |
| --- | --- |
| Generated files | The sources can make them again. Tell people so before they edit one. |
| Anything else in a directory that holds only generated files | The directory belongs to the generator, which removes what it does not know. Nothing can bring back a file of someone's put there, so `check` names it first. |
| What a run wrote itself, while nobody has changed it since | The run knows what was there before. |
| A slot of the pool after its release | Its holder gave it up. |

Beyond that, be no stricter than Git. Before adding a guard, ask who lost something this way, or how someone would in ordinary use. A
guard costs too. A place kept in case it holds something can no longer be used, and somebody has to go and look. For a guard that
exists and never stopped anyone, `design@methodology@lack-of-use-does-not-justify-removal` applies as well.

When a tool cannot tell whether something may go, it leaves it and names it. An agent can often find out. If it is someone else's and
cannot be made again, ask the owner. Tools do what is mechanical, agents judge, and the owner decides what cannot be undone.

### Where the division of work comes from

The owner put it as "mechanical to tools, judgement to agents, irreversible decisions to human owners".

### How each kind of command applies it

- **Starting or upgrading a project.** Documents that people wrote stay as they are, and `.gitignore` only gains lines. The text of an
  AGENTS.md moves to a source file before the generated one takes its place. See `design@cli@adoption-keeps-what-the-project-wrote`.
- **Generating.** `generate` and `check --fix` replace the files they own, and delete anything else in the directories they own, untracked files
  included. `check` warns first about the handbook. See
  `issue@check@regeneration-can-delete-handbook-edits`. A choice that belongs to a person is left to them, per `design@check@safe-fix-definition`.
- **Mutation testing.** It runs over unsaved work, and puts the original back only over its own mutant. See `design@mutate@restore-by-comparison`.
- **The pool.** A take resets a released slot, per `design@worktree-pool@release-relinquishes-the-slot`. Scratch directories stay until someone prunes
  them. `design@worktree-pool@prune-removes-old-slots-and-reports` says who may.
- **Rewriting history.** The old head is kept and one command goes back, per `design@history@old-head-kept`.

### An interrupted command can leave half of its work

For most commands, run it again. `init` says which files to remove first. `new-component` refuses a second time once the manifest
names the component. Run `check` then. After `mutate run`, use `mutate restore`, because the mutant is still in your file and no other command mentions it.
A rewrite killed late is `issue@history@a-rewrite-killed-before-its-files-are-updated-says-nothing`.

- `relies-on` `design@version-control@work-worth-protecting`
