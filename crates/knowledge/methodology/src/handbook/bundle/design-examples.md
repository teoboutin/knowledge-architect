# Explain the choices a maintainer might question

%% See `design@methodology@explaining-design`.
This page has six ways to open an explanation, two worked examples and a first subject for a new project.

To find what an explanation still lacks, try changing the solution in thought. In the example of the worktree pool, keeping
every failed checkout would remove the need for cleanup. What would
still go wrong? In the one of the pre-commit check, clearing every inherited Git setting
would simplify repository selection. Which result would change?

## Where an explanation can begin

Choose the opening that gives your reader a reason to follow the rest.

| Starting point | When it helps | Possible opening |
| --- | --- | --- |
| Concrete failure | The difficulty is surprising. | Retrying a failed checkout can hide the original error. |
| Desired capability | Readers need to imagine a new use. | An experimenter wants to compare two runs on one time axis. |
| Conflict | Two desirable properties compete. | Keeping failed imports helps diagnosis but can expose incomplete results to readers. |
| Distinction | Similar cases call for different treatment. | A checkout that nobody has used and a checkout someone has released can both look idle. |
| Common question | Several choices make sense together. | Which tree should a pre-commit check examine? |
| Principle or observation | The reasoning transfers to several situations. | A successful build tells us little about which inputs it used unless we can identify them. |

## A failure that survives a change of solution

Consider a pool of Git worktrees. Each worker borrows a checkout
called a slot and releases it after use. The headings in this excerpt
follow the questions a maintainer might ask after seeing a retry fail.

> **What can we discard after a checkout fails?**
>
> Retrying a failed checkout can report that the directory already
> exists. That message hides the first error. Handing the directory
> to another worker risks giving them an incomplete checkout.
>
> **Failure can follow registration**
>
> Git can register a worktree before its checkout hook fails. After
> a failed add, check what the operation left behind before retrying.
> Preserve the first diagnostic even if cleanup also fails.
>
> **A new checkout has never been relinquished**
>
> A worker releasing a slot gives us permission to discard its edits.
> No such release covers changes a failing hook made during creation.
> Some index flags can hide edits from Git's usual checks. We look
> for those flags and check that HEAD still points directly to the
> requested commit before asking Git for ordinary removal. We accept
> that a failed checkout may occupy space and need investigation.
> If removal is unsafe or fails, we report where the checkout remains.

Try replacing the cleanup policy. Even a team that keeps every failed
checkout for inspection must still distinguish it from a usable one.
That is a reason to keep the explanation of partial failure when
rewriting the account of cleanup.

## Several choices that answer one question

Put apparently inconsistent choices beside each other. Look for an
example that would break a simpler rule. This excerpt draws on
knowledge-architect's own Git commands. It brings two explanations
together for teaching. Repository selection also matters to people
who have no interest in commit hooks, so it can deserve its own
address in the record.

> **Which tree should a pre-commit check examine?**
>
> A developer can fix a defect in the working tree and commit only
> part of the fix. The check needs to judge what will be committed.
>
> **Even the usual index can describe the wrong tree**
>
> In a trial with Git 2.53.0, a file named `tracked` had an unstaged edit.
> During `git commit -a`, the pre-commit hook read the file with
> `git show :tracked`. It saw the edit through the index named by
> `GIT_INDEX_FILE`. Running the same command with that variable
> removed showed the previous content. The commit included the edit.
>
> **Which settings should follow the caller?**
>
> Our checker discovers the repository from the project directory.
> It clears inherited settings such as `GIT_DIR` that could redirect
> the check to another repository. Clearing the hook's index variable
> too would defeat the check in the trial above. We keep it.
> A separate operation that resets a worktree refuses an explicit
> index because that operation needs the worktree's own index.

The trial explains why the index matters once we support hooks. A
reader weighing whether to keep hook support needs a further argument.
Here a commit message reports that the owner required the checker
to work from a pre-commit hook. That is a requirement, so keep to it within its scope.
If the reason matters to a change, ask why checking the resulting
commit later would be inadequate. A missing explanation alone gives
no authority to drop the capability.

## A first design subject

Once a project has reviewed subjects of its own, they show the form better than this page. A new project has none yet.
Here an opportunity to do something new calls for a design.

To add a design area for comparisons, put this bullet in the
component's docs/design/README.md. It can start the navigation
list after the introduction. Replace `<component>` with the
component anchor.

```markdown
- `design-area@<component>@comparing` covers comparisons between runs.
```

Save the area in the component's docs/design/comparing.md. The
filename supplies the area name. The level-two heading gives the
subject its own stable identifier.

```markdown
# Comparing runs

## Compare runs from the moment a load is applied `subject:compare-loading-runs`

An experimenter wants to compare how quickly two samples respond
to a load. Recording can begin several seconds before loading, and
that delay varies between runs. Aligning the first readings would
make identical responses appear to start at different times.

### Align the display on the load and keep the original timestamps

The comparison view takes the recorded load event in each run as
time zero. We calculate offsets for display so an investigator can
still match the original timestamps to an instrument log. A run
without a load marker remains available on its own clock. We leave
it out of the comparison and say which marker is missing.
```

The reason for keeping the clock gives a future designer room to
change how offsets are stored while preserving the link to the log.
