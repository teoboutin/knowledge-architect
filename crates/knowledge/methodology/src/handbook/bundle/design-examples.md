# Explain the choices a maintainer might question

%% See `design@methodology@explaining-design`.
Try changing the solution in thought. In the first example, keeping
every failed checkout would remove the need for cleanup. What would
still go wrong? In the second, clearing every inherited Git setting
would simplify repository selection. Which result would change?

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
