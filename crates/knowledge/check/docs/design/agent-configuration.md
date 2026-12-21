# Check design: The agent configuration

## The agent configuration `group:the-agent-configuration`

### The `[agents]` table selects worker harnesses `##agents-table`

`[agents] harness` selects which workers a project enables. The recognised
names are `claude` and `codex`. Either can be enabled alone or both together.
Membership is independent of list order. An absent table preserves the
Claude default of existing projects. An explicit empty list disables all
workers. An unknown value leaves the list and produces a phase 1 finding.
Reading prior sessions stays independent of this choice, per
`design@transcript@transcript-runs-whatever-the-declared-harness`.

The shared root entry applies to every selection, including an empty
list. It lets the main session discover commands even when dispatch is
disabled. For a commit without the managed opening line, the Claude
selection identifies historical copies for reading and activates the
four section kinds per `design@model@harness-kinds`.

An empty selection lets a project run checks independently of worker
execution. It does not remove any current documentation requirement,
per `design@knowledge-architect@development-scope`.

A CLAUDE.md required in every Component, whatever the project declares, would give each
Component a place for its contracts but split the authority for them. Implementation
constraints stay with the code, and rationale with the records that grounding selects,
including on bounded work. A local constraint that escapes both paths reopens it.

### Judge a shared root entry and its project additions in the last phase `##shared-entry`

The entry and additions do not supply documentation entities. Their
absence or invalidity leaves the model usable. Check the managed block
with `design@methodology@root-introduction` on disk and in the index.
For a commit the exact first line `<!-- knowledge-architect:begin -->`
in its own AGENTS.md identifies adoption. The filename alone can describe pre-existing project
prose. Preserve installed definitions in that case. An absent marker
cannot establish adoption from that snapshot alone. Never compare the
historical prose with the current template. Parse the optional project source from the
same tree, including for a staged check. Never load a working copy as
a substitute for a missing or invalid blob.

Require literal /.knowledge-architect/local.md, /.knowledge-architect/state/
and /.knowledge-architect/worktrees/ rules in the judged tree’s root
.gitignore. Also ask Git for effective coverage on disk and verify that
.knowledge-architect/methodology.toml remains visible even if absent. As for other
path checks, Git answers effective coverage from the working tree.
Refuse listed private paths even in historical trees with no index.
Repairs need judgements about ownership. Keep them out of automatic
fixes and direct the main session to `design@create@setup-ownership`.
No session-start hook delivers the introduction. A project can configure
its own, but a hook needs client-specific configuration and startup
behaviour for each harness, and one on a single client cannot deliver a
shared obligation reliably; the same tracked introduction reached Claude
Code and Codex without a hook. A session that cannot discover the
required workflow reopens this.

Only the exact first line identifies adoption, and no line below it is
read as an active instruction. A line below the first counts only where
the harness evaluates it, outside every fence, indented code block and
comment, so the check would have to read the file as the harness's
parser does, which is not documented as CommonMark. A hand-written
scanner of fences and comments passed three shapes the harness does not
evaluate: a four-backtick fence holding a three-backtick line, a
three-backtick line with an info string read as a close, and a comment
opened mid-line. A CommonMark parser is right only as far as it matches
the harness's, and the last line is no exception, since an unclosed
fence runs to the end of the document.

### Every project declares and ignores the pool directory `##worktree-pool-ignored`

The last phase reports a finding on the project's `.gitignore` unless that regular file
contains the exact line /.knowledge-architect/worktrees/ and Git confirms that the
repository's ignore files cover the directory. This holds even with `harness = []`.
A project can run `worktree` without installing any harness files. The pool keeps
checkouts of the project and scratch files below the principal checkout, per
`design@worktree-pool@pool-location`. A walk into those files can take a second copy
of the record for project documents.

The literal line makes the project carry its own rule when copied out of a larger
repository. An ancestor's rules or a clone's excludes alone would leave the copy
unprotected. Checking the line alone would miss a later negation. The two questions
are joined in `path@git@src/listing.rs`. As for
`design@check@local-file-asked-of-gitignore-files`, the rules on disk answer even
for a staged tree or a commit. A project under a subdirectory cannot decide coverage
at the principal checkout root. Allocation checks that destination separately.

`init` writes the line, per `design@create@init-command`. The repair for an existing
project is to append the rule by hand. The order of patterns can change what a project
tracks, so `check --fix` leaves the file alone, per `design@check@safe-fix-definition`.

**Relies on:**

- `design@worktree-pool@pool-location`
- `design@check@safe-fix-definition`

### Require coverage before local facts exist `##local-file-ignored`

Require the local ignore rule of `design@check@shared-entry` even on
a machine with no local instructions. For an installed Claude snapshot
ask Git about CLAUDE.local.md at the root. One machine's facts belong
to that machine. The owner has needed to write such a file without
a branch in progress and seen agents commit every file without a
second look. A reminder when someone creates the file can come too late.
Checking one path is cheaper than asking a session to check it, per
`design@knowledge-architect@ask-checked-where-cheaper`. A missing rule leaves the model
usable, so it belongs in the last phase. Only setup or the project
writes these rules, per `design@check@safe-fix-definition`.

**Relies on:**

- `design@knowledge-architect@ask-checked-where-cheaper`
- `design@check@safe-fix-definition`

### Reject a local file in any judged commit `##local-file-committed-is-a-finding`

Apply `design@check@shared-entry` to each adopted tree. For a historical
Claude installation check for CLAUDE.local.md in the commit even when
Git ignores it. A commit has no index for
`design@model@tracked-and-ignored-is-a-finding`. A file forced into one
commit and removed in the next would pass at the tip and still reach
every clone through history.

### Whether the `.gitignore` files cover the machine-local instruction file is asked of those files alone, whatever the index, the clone or the disk says `##local-file-asked-of-gitignore-files`

Git is asked with `check-ignore --no-index --verbose`, under `core.ignorecase=false` and the per-user
excludes file pinned away, per `design@git@per-user-ignore-file-pinned`, and a match counts only
where its source is a `.gitignore` file and its pattern no negation: the clone's exclude file, one
developer's global file, a rule that matches only on a disk that folds case and the content of the
index each decide nothing, so the verdict is the same on every clone of the same files.
The check and `init` ask it alike, `init` of the rules it writes. The nearest rival, git's whole
ignore answer, loses on git's behaviour: a path the index holds is answered not ignored without `--no-index`, a line of the clone's
`.git/info/exclude` covers the file on that clone alone, and `core.ignorecase=true`, which `git init`
and `git clone` set on a disk that folds case, matches a line in another case, so the verdict varied
with the index, the clone and the disk, as the measurements in the message of the commit "Repair of
the review of the local instruction file: the question is asked of the `.gitignore` files alone,
`commits` refuses a commit that holds the file, and `init` asks the same question" show.

**Relies on:**

- `design@git@per-user-ignore-file-pinned`

### A project declares the command it runs the checker by `##declared-command`

`[project] command` names the command a project runs the checker by; when it is absent the command
is `klarch`, the binary's name. The checker prints it in its messages, in the header of every
generated file, and in the managed root introduction. No fixed name serves every project: a project with an extension runs its own binary,
as thaum runs its rules extension through a cargo alias, and `klarch` refuses a manifest
holding a table only an extension claims. An extension project therefore declares a command that
runs its own binary, preferably a cargo alias such as `cargo klarch`, and does not install its
binary under the plain name. A command that cannot be printed on one line in a code span, empty or
holding a line break or a backtick, is refused in phase 1, and the default stands. This serves
`goal@project-specific-capabilities`. Every project reads
instructions naming the command it actually runs.

### Historical installed files are outside the walk `##installed-files-outside-the-walk`

An installed snapshot excludes the shipped files by construction.
Their illustrations could refer to paths absent from the consuming
project and cause findings in text the consumer cannot repair.
Preserve definitions for historical citations under
`design@model@installed-entities-from-the-tree`. Current guidance
introduces no such paths into the walk. The root entry itself is a
project document.

### Apply a historical declaration of the level `entries` to its copies `##installed-copies-read-at-the-level-entries`

Under `design@check@installed-files-outside-the-walk`, a glob in an installed snapshot can select a shipped Markdown copy to
check its citations for portability. Read that copy's spans in
`path@check@src/check/citation_free.rs` under
`design@check@citation-free-paths`. Never resolve them or apply
other prose checks. A source comparison would need the producer's
fragments, substitutions and comment rules, absent in a consumer.
The level `all` reaches only walked documents.

**Relies on:**

- `design@check@installed-files-outside-the-walk`

### A historical namespace classifies files for reading alone `##owned-namespace-check`

Use the reserved prefix and directory of an installed Claude tree to
distinguish the copies excluded from its walk from its own definitions.
A filename supplies no proof of ownership for changing that file.
Migration separately requires `design@create@setup-ownership`.

### Compare current instructions only on disk and in the index `##only-check-compares-installed-files`

Apply the introduction comparison of `design@check@shared-entry` to
the working and staged trees. Under
`design@check@every-commit-judged-by-the-tip-checker`, a historical commit carries its own
evidence of the instructions and headings in force. Comparing it to
current text would fail a valid branch at every earlier revision
whenever the instructions change.

**Relies on:**

- `design@check@every-commit-judged-by-the-tip-checker`
