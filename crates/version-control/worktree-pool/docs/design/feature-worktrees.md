# Feature worktrees

## Why does each session work in a worktree of its own? `subject:sessions-share-one-checkout`

The owner runs two or three sessions at a time, sometimes five. With one clone
for each, every clone had slots of its own, and starting a session meant
choosing a clone. On 6 December 2026 the owner asked for "multiple sessions
working in parallel from a single checkout directory", which still share the
slots that reviewers use.

### Sessions share the clone, and each has its own files

A session makes a worktree on a new branch and works there. The principal
checkout stays on the main branch for everyone. Every project works this way.
The owner preferred that to an option, since it "simplifies how we write instructions".

### Enter it with `cd`

A session changes into the directory that the command prints. The pool sits
inside the project, so Claude Code keeps the change. It takes back a change to a
directory outside, per `grounding@harnesses@claude-worktree-entry`.

We tried the harness's own `EnterWorktree` tool for one night. Reviewers
launched from such a session were then refused every path under `.git/`, where the slots
were. The slots have moved since, and we have not tried again. The owner also considered having the
harness call our command when it makes a worktree by itself. That was measured to work, and dropped because "it serves no intended use case".

### Each branch builds for itself

One cold build for a branch is small beside what the reviews used to cost. The owner called it
"nothing". Copying a build from a slot would save little, since crates that
depend on their checkout are built again.

- `relies-on` `grounding@harnesses@claude-worktree-entry`

## What does `worktree feature` do that `git worktree add` does not? `subject:feature-worktree-verb`

One Git command makes a worktree on a new branch. We first planned to put that
command in the instructions, and the owner agreed that it did "not look like this needs
much of a command at all".

### It knows where the worktree goes

Every project's instructions would otherwise repeat the location. On 17 December
the location changed, and no instruction had to. The branch `feat/x` goes in
`features/feat+x`, since a nested directory would stay behind empty. Two names can still
give one directory, per
`issue@worktree-pool@two-branch-names-share-one-feature-worktree-directory-once-the-first-is-removed`.

### It leaves nothing behind when it fails

`git worktree add -b` creates the branch before it finds out whether the path will
do, per `grounding@version-control@what-a-new-worktree-copies`. A failing `post-checkout` hook, such as a missing
`git-lfs`, stops it after everything is made. The next try under the same name would then be
refused. So the command removes the worktree and the branch it just made, if
nothing has changed in them. Otherwise it leaves them and says so.

### It refuses where `target/` is not ignored

Git will not remove a worktree that holds untracked files, so a build would keep
it from being removed later. See `design@worktree-pool@build-output-is-ignored`.

### It starts from where you are

Without `--at` the branch starts at the HEAD of the directory the command runs in. A
session in one feature worktree that ran it there started its new branch on the
old one, and had to reset it. Give `--at` when you are not in the principal checkout.

### Nothing of ours removes one

`git worktree remove` and `git branch -D` do, once the work has landed. The owner
preferred the session's judgement and one instruction to a command. A check could not rely
on `git cherry`, which reports a commit as missing once a conflict was
resolved in it, per `grounding@version-control@patch-ids`. Removing a worktree deletes
its ignored files, such as a `.env`, and edits hidden by `skip-worktree`, without a word. Contribute asks to look
first. Nobody has reported a loss, so there is no command for it.
