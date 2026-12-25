# What our Git tools depend on

## Require Git 2.43 or newer everywhere `subject:git-floor`

On 7 December 2026 our tests ran in a cloud container with Git 2.43.0, and 47
failed. One option we passed to `git checkout` was newer than that. Taking a pool slot
failed too, and the session made ten worktrees by hand. We had only ever tried the version
on our own machines.

### Ubuntu 24.04 sets the floor

The owner then said: "we need at least 2.43.0 support, because ubuntu 24 comes
with it. Earlier is not vital." So the floor stays at 2.43 while people use
that Ubuntu.

On 14 December they declined to make this a goal. That Ubuntu "is getting less and less used",
their other machines would be updated soon, and other goals already speak for a low
minimum. Before raising the floor, ask them which machines still need it.

### One floor, and no support below it

We used to keep several, from 2.30 to 2.40, one for each option we used.
Someone reading them had to work out which applied, and we maintained code and
arguments for versions nobody had asked for. A single one shuts out Debian 12.

Only the merge replay checks the version. An older Git may not know
`merge-tree --merge-base`, and would print its usage in place of a reason. Elsewhere
an older Git fails with its own message, or works.

### Try a new option on 2.43.0 before using it

Our own machines and CI have newer versions. An option that works there can be refused
by the floor, or do something else, as `git rebase --autosquash` does
in `grounding@version-control@rebase-behaviour`.

## Why do the Git tools not use the checker? `subject:git-tools-stand-alone`

The library, the history commands and the pool depend on no crate that reads
a project's documents. The checker depends on the library instead.

### The history commands run where there is no project

The owner uses them in repositories that have never seen our manifest. They get the
base and the function that writes generated files from their caller.

### Building one of them does not build the checker

That keeps their tests quick to build. It costs a few copied lines, such as the function that
prints. Nobody weighed this as a lasting rule. If the pool one day needs
something from a project's manifest, look at the need first.
