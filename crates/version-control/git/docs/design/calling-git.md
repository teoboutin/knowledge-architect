# Calling Git

## How do our tools use Git without each writing a wrapper? `subject:one-tested-way-to-use-git`

Several of our tools need to read or change a Git repository. The owner gave
that as the reason for this library. They described its purpose as flexible access from Rust
"in a safe and well tested manner".

### Reach Git through the shared library `principle:git-is-reached-through-the-shared-library`

When Rust code of our tools needs something from Git, use the library. If the operation
is missing and can be stated in Git's own terms, add it there. A private call can disagree with
the others about which repository and which index it works on, and nobody notices. The owner asked
for a principle here, so that future work follows it.

What to do with the answer stays with the tool. A shell script or a workflow can call Git. A test may do so too
when it checks the library or a command built on it, since a fault in the library could otherwise hide in both.

### A second wrapper repeats old mistakes

`mutate` runs Git by itself, and did so with whatever variables its caller had set. A
reviewer had Git start a mutation run in a linked worktree, in November 2026. The run
makes a repository to try a patch in. Git had set `GIT_DIR`, so its `git
init` acted on the real repository and left it with `core.bare = true`. `git status`
then failed there. The library removes those variables from every call. `mutate` now removes them too,
with a list of its own. Its calls are the only ones outside the library in what we
ship. See `issue@git@tools-run-git-past-the-wrapper`.

### One place starts Git

Every call goes through `Invocation` in `path@git@src/invocation.rs`. A setting that
every call needs is added there. No other module starts a process.

### Does an operation belong here?

It does if you can state it in Git's terms, however many commands it takes. "Fold
these fixups" belongs here. Choosing which commits to fold is the tool's
business. The owner rejected counting how many tools need an operation, since that
would move design and code after the fact. An operation none of our tools calls any more
can go, because this crate is internal and nobody else can rely on it.

### What we did not compare

We run the `git` program. Nobody weighed that against a library such as libgit2 or
gitoxide. It gives people the same behaviour as the Git they use by hand. If starting
a process per question becomes too slow somewhere, the comparison is still to be made.

## Which repository does Git answer about? `subject:repository-variables-dropped`

A check must judge the project it was run in. `GIT_DIR` and a few other
variables point Git somewhere else. Git sets some of them itself when it runs a hook.

### Remove the variables and search from the directory

Every call drops `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR` and the two
that name object directories. Git then finds the repository from the project's
directory. That gives the right answer in the hook of a linked worktree too,
where refusing to run would leave the hook without a checker.

A project whose repository can only be found through these variables is not
supported. The owner agreed to that.

The four variables that change how Git reads a path, such as `GIT_LITERAL_PATHSPECS`, are dropped too.
`git --literal-pathspecs commit` passes one to a hook, and our check there failed with a message about a path.

- `relies-on` `design@model@git-supplies-the-walk`

## Why is a user's own ignore file left out? `subject:per-user-ignore-file-pinned`

A developer can ignore files for all their projects in their home directory. One line
there would take a document out of every check on that machine, and on no
other.

### Every call runs without it

What a project ignores is then the same for everybody, except for one more file,
`.git/info/exclude`. It belongs to one clone and Git has no option to leave it out. If
two machines disagree about the number of files walked, compare it first. See
`issue@model@the-walk-does-not-report-what-the-per-clone-exclude-file-removes`.

It can surprise someone. A `.swp` file that their own settings ignore counts as
untracked, and stops a rewrite that wants a clean tree. The message explains it.

## Does letter case count in an ignore rule? `subject:ignore-rules-by-exact-case`

`git init` sets `core.ignorecase` on a disk that ignores case, as on most Macs and
Windows machines. A rule `build/` then covers `Build/out.txt` there and not on Linux. With
the variable set, a citation of that path passed, and the same tree failed without it.

### A verdict on the project asks for exact case

It has to follow from the tree and not from a machine, per
`design@model@git-supplies-the-walk`. So whether a rule covers a cited path or a tracked file is asked
with `-c core.ignorecase=false`.

### What Git will do in this clone follows its setting

Before we write a file, we ask whether Git would see it here. That answer has to be the one Git acts on.

### The list of untracked files follows the setting too

Git uses the same variable to find a tracked file whose name on disk differs in case. With
`false`, a file renamed from `README.md` to `Readme.md` would be listed as
untracked beside its tracked name, and everything in it would be defined twice. See V3 in
`grounding@version-control@configuration-changes-output`.

So a new document that only a rule in another case covers is
read on Linux and not where the variable is set, and a citation of it fails there. Once it is
tracked, both read it. We ran all this on Linux, by setting the variable, and never on a
disk that ignores case.

- `relies-on` `design@model@git-supplies-the-walk`
- `relies-on` `grounding@version-control@configuration-changes-output`

## Which index do we read? `subject:index-file-variable-kept`

`GIT_INDEX_FILE` names another index than the usual one. We keep it, unlike
the variables that name another repository.

### A pre-commit hook needs it

`check --staged` judges what the next commit will hold. A commit message of ours
reports that the owner wanted it to work from a pre-commit hook. With `git commit -a`, the usual index still holds
the old content there, and only the variable names the right one, per
`grounding@version-control@hook-environment`.

### Operations that belong to no commit refuse it

A worktree operation, a clean-tree check or a file update after a rewrite would act on the index of the
commit being made. These refuse to run while the variable is set, and so does `init`. We have not
seen this happen to anyone.

The owner limited the argument about hooks on 5 December 2026. The library "has no
reason to assume that the command must always work when used during a
precommit execution. It is something for callers to determine and control".
They suggested letting the caller choose the index. No tool has needed it so far. If one needs an index of
its own, give the operation that option rather than another rule about the
variable.

- `relies-on` `grounding@version-control@hook-environment`

## What if Git fails, or answers nothing? `subject:failed-git-is-an-error`

A listing that came back empty because Git failed would look like a project with no
documents, and the check would pass.

### An error carries Git's reason

Every function returns an error with what Git printed. Where Git answers a question by its exit code,
the function says which codes are answers. `merge_base` returns nothing for two unrelated
histories, and an error for anything else. Some codes mean two things, per
`grounding@version-control@exit-codes`. Then a second question tells them
apart, or Git's message with translation turned off.

### One exception

`rev_parse` answers nothing for every failure. It should not, per
`issue@git@rev-parse-answers-none-for-every-git-failure`.

- `relies-on` `design@check@failed-git-or-cargo-is-an-error`

## How do we name a file whose name is unusual? `subject:a-path-is-bytes`

On Linux a file name can hold any byte but `/` and NUL. We once decoded names as
UTF-8. A file named otherwise then matched nothing on disk and left every check, while the run said
that it had passed.

### Keep Git's bytes

Listings are asked for with NUL between names and kept as bytes. A name with a line
break also stays whole.

### Windows needs `/` on the way back

Rust joins paths with `\` there. Git takes `/` everywhere, and its source
for Windows rejects `\` in the index. We read that and did not run it. So a path is
written with `/` when it goes to Git on its input or in the name of an object. A file whose own name holds
`\`, which only another system can create, is then mistaken for a path. That and the
places that still decode names are in
`issue@git@paths-are-decoded-outside-the-listings`.

### A path given as an argument keeps the system's spelling

`git_tracks` in `check` and `refuse_ignored` in `cli` pass one that way. We once wrote that Git for
Windows accepts `\` there, without saying where we had read it. Try it on
Windows before you rely on it or change it.

- `relies-on` `design@model@git-supplies-the-walk`

## Can a user's settings change what we read? `subject:git-output-read-in-a-form-no-configuration-changes`

Git's text output depends on settings. With `log.showSignature` on, GPG's
lines come before a commit's record, and a program that reads records would
misread them.

### State the options the form depends on

A call that reads text passes the option that fixes each part it relies on.
`grounding@version-control@configuration-changes-output` lists those we know.
Prefer a command whose output takes no settings where there is one, such as
`cat-file` for a message or `diff-tree` for paths.

Settings have broken our tests on CI machines twice. We know of no user they
affected.

- `relies-on` `grounding@version-control@configuration-changes-output`
