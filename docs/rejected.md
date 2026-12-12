# Rejected designs — knowledge-architect

The designs this project did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@knowledge-architect@design` whose argument covers it. An entry stays `live` while its
reason holds, and is marked `void` when it no longer does.

### The checker's crate in crates/knowledge-architect `##crate-directory-named-after-project`

`live`. Refuted by a run, not by argument: in a scratch project named knowledge-architect with a
component at that path, the check stopped in phase 1, because the directory's basename and the
project's name are the same anchor. A crate directory is named by its role.

### One published package holding both the checker and the installed text `##single-published-package`

`live`. cargo packages only the files under a package directory, so a single package holding both
components must be rooted at crates/. That makes crates/ a package holding two components, which
mixes a crate with the directories around it, and a third crate could not live under it. Users name
one crate either way, because cargo fetches a dependency without being asked.

### The agent workflow as a plugin published on a marketplace `##workflow-as-marketplace-plugin`

`live`. A Claude Code plugin is how the harness distributes skills, and it was designed in full: a
marketplace in this repository, the plugin pinned to each release's tag and sha, a hook printing the
primer and warning on a version mismatch. It loses on three facts. Two artifacts, the crate and the
plugin, had to be released in step, and a release had to edit the marketplace after tagging. The
harness's plugin cache is per user, so two projects on one machine needing two versions was never
shown to work. And a version mismatch could only be warned about, where an installed file can be
checked. A custom marketplace gave no discoverability in exchange.

### Tying the build to `CARGO_MANIFEST_DIR`, which every crate already reads `##build-tied-to-cargo-manifest-dir`

`live`. Refuted by a run on cargo 1.98.0: in two copies of a one-crate workspace sharing one
`CARGO_TARGET_DIR`, a binary printing `env!("CARGO_MANIFEST_DIR")` was not rebuilt in the second
copy and printed the first copy's directory. Cargo does not track a variable it sets itself.

### One changelog shared by every crate, copied into each crate's package `##shared-changelog-in-every-crate`

`live`. It gives the reader of a crate consumed on its own the entries of every crate, most of them
about a surface that reader never meets, in a file that grows with every release, in every package;
and the changelog model the checker offers to adopting projects, most of which need to publish and
maintain changelogs, the owner reported, needs one file per published crate for that same reader.
It is kept as a starting point because a doubt remains on the design kept: an entry placed in a
crate whose consumers do not meet the change is seen by none of them, no check tells a misplaced
entry from a placed one, and the shared file put every entry before every reader.

### The gates library as the host of the hand mutation `##gates-library-hosts-the-mutation`

`live`. The gates library would have carried the mutation's run and restore, which a maintenance
crate already depends on. Every project that runs its gates through the library would then build
the mutation code, which no gate uses, and the library would hold a tool that judges nothing about
a branch's merge, against the purpose `design@knowledge-architect@gates-crate` gives it.

### The checker's git module made public, for the other tools that need git `##git-module-made-public`

`live`. A tool that needs git would depend on the whole checker to reach it, and build the
checker's parsers, tree-sitter, pulldown-cmark and toml, which no question to git needs; the
module's interface would change with every release of the checker.

### Cargo read by a module of the model `##cargo-read-in-model`

`live`. The model would take the decisions of a domain its purpose does not cover, what the tools
read of Cargo and how `cargo metadata` is run, beside those on the forms of a project's documents,
so a change of Cargo's manifest format would ship as a change of the library that reads a project's
record.

### The model left inside the checker `##model-inside-the-checker`

`live`. A tool over the record would then link every check, and a renderer of the site would read the
resolution through the lints, with a finding attached. It would change an interface others consume.

### The library and the binary as one crate `##single-crate`

`live`. The binary and the library as two targets of one package save a second package name to publish and to pin. It
holds while one crate contributes every command. Once the commands span crates, the binary's crate depends on them all,
so a commands module inside one of them forms a cycle with the others, and a binary crate that depends on them saves its
users no dependency it would otherwise be spared. It would change an interface others consume.

### The implementation's module tree as the public API, with only its visibility narrowed `##module-tree-as-public-api`

`live`. A consumer would learn the internal layout: thaum's rules extension at thaum's e98e296 named
13 of the 16 modules public at 465ff35: the distinct names `git grep -o "documentation::[a-z_]*"`
prints over its tools/rules-corpus, the function `component_dir` aside. Moving an item between files
would be a library break, and the public surface would be computed from the whole module tree rather
than read in one file.

### The harness kept a role module of `check`, re-exported by `cli` at `knowledge_architect::testing`, with the shared test crate unpublished `##harness-kept-in-check`

`live`. It spares an extension's tests one change of import and one more dependency, and the project one first publish. It is the import path extension writers use. It loses on a ranking, per `design@knowledge-architect@testing-crate`: the owner ranked a harness that an extension's tests do not pull separately, which the owner reported believing less natural, above the costs it spares, which no goal ranks.

### A `gates` command of the checker's binary, with the gate list declared in the manifest `##gates-command-of-the-checker`

`live`. It would have changed the manifest's format and the checker's command line, and needed no
code in a project. It would make `klarch` run cargo, the linter and the tests, and `klarch` runs no
command in a checkout whose manifest is no TOML or whose pin the binary does not meet, `init` and
`history` running only where no manifest of the repository is found,
where the gates are what report it.

### A published gates binary configured by a file `##gates-binary-configured-by-file`

`live`. It would have added a configuration file format, which a gate list in Rust does not need,
and it leaves a project no binary of its own for its other repeated tasks.

### No gates code shipped: each project writes its own runner `##each-project-writes-its-runner`

`live`. Each project would keep the runner's logic and its tests, `path@gates@src/`, and refine it
alone. It is kept because a doubt remains: the library's interface may still carry assumptions of
the two projects it came from, and a project it does not fit falls back to writing its own.

### The changelog read by every check, each finding in a released section ruled by the owner case by case `##changelog-read-by-every-check`

`live`. Every span of the changelog that names an entry is checked, so a renamed or deleted entry
in the `Next release` section is reported. It loses because the changelog faces outward and holds no
reference to the project's content: it is read in a consumer's registry sources and in
the repository, where no reference resolves, so a span shaped like one is read there as a name or as
a syntax example. It is kept as a starting point because a doubt remains on the design kept: a
span of `Next release` that names in words an entry later renamed or removed is reported by no
check, against `goal@documentation-stays-consistent`, where this design reports it.

### A new crate's real first version, pinning a new version of an existing crate, published by hand before the tag `##first-versions-by-hand-before-the-tag`

`live`. Refuted by a run: the new version of an existing crate reaches crates.io only through the
release workflow, after the tag, since the existing crates accept trusted publishing alone, and
cargo refuses to publish a crate that pins a version crates.io does not hold. Under cargo 1.98.0, a
crate whose manifest holds `knowledge-architect-agent-skills = "=0.99.0"`, packaged with
`cargo publish --dry-run --no-verify` in a directory outside every repository, stops with "failed to
select a version for the requirement `knowledge-architect-agent-skills = "=0.99.0"`", exit 101.

### The session pushing a release's tag, and deleting a pushed one, where the owner did not ask it to `##session-pushes-the-release-tag`

`live`. Refuted by an observation of an outside tool: the harness's auto mode refused the tag push
to the session in the release of 0.10.0, before `git tag` ran, a push the release skill gave the
session as its own step, with no request of the owner that the report records. A push the owner
asked the session to run, in the release of 0.11.0, ran with no refusal; which condition separates
the two is not established, as
`design@knowledge-architect@owner-pushes-the-release-tag` says. The deletion pushes the same ref,
and its refusal is assumed from the push's, not seen.

### The session reading a new crate's trusted publisher itself `##session-reads-the-trusted-publisher`

`live`. Refuted by a measurement of an outside tool: crates.io answers 403 without login on the
endpoint of a crate's trusted-publisher configuration, so a session cannot read which publisher a
new crate names.

### A table of the documentation lints in the manifest of each crate that warns on them `##lint-table-per-published-crate`

`live`. cargo refuses a crate manifest that sets `[lints] workspace = true` beside lints of its own,
with "cannot override `workspace.lints` in `lints`", observed on cargo 1.98.0, so each crate that
warns on them would repeat every lint of the workspace's table, `unsafe_code` included, in its own
manifest, whatever set those crates are: every published crate, or the crates of the consumer
interface alone.
The run that shows it is the one `design@knowledge-architect@doc-lints-table` names.

### Narrowing an item of the consumer interface to `pub(crate)` instead of documenting it, where no crate of the workspace uses it `##narrowing-instead-of-documenting`

`live`. Narrowing an item of the consumer interface removes it from an interface its intended
consumers use, to answer a documentation lint. The scope is the item, wherever it is defined: an
item a crate of the consumer interface publishes or re-exports, at the path its consumer uses, and
each public field or method a consumer can call on it there, such as a type of `check`, `model` or
`git` that `cli` re-exports, per
`design@knowledge-architect@this-repository-s-consumer-interface`. Its test, that no crate of the
workspace uses the item, is the wrong one: an extension outside the workspace may use it, and no
search of the workspace sees that. Whether such an item stays public is the facade's decision, made
for an intended consumer, as `design@check@the-facade-publishes-what-a-consumer-needs` argues, not a
lint pass's. An internal item, in `git`, `check`, `model` or any other crate, is outside it: every
caller of an internal item is a crate of the workspace, which a search sees.

### The crate mod-tempdir in place of `tempfile`, for its sweep of a killed run's files `##mod-tempdir-for-its-sweep`

`live`. It loses to a ranking, which `design@knowledge-architect@nothing-sweeps-a-killed-run` states:
adopting it ties the tests to a crate that is young and little used, a cost that
`curl -s -A curl https://crates.io/api/v1/crates/mod-tempdir | jq '.crate | .created_at, .downloads'`
shows, and that falls as the crate ages and its use grows. No fact defeats it. The names it gives by
default carry the process id and need no prefix of ours, so its sweep is available to the project; a
directory under a caller's prefix is outside the sweep. That sweep is not complete: it decides by
process id, so an orphan whose id a live process has taken is kept until that process exits. Both are
read in its source,
`path@knowledge-architect@docs/grounding/temporary-directory-crates.md`.

### The crate testdir in place of `tempfile`, which removes by count `##testdir-for-test-directories`

`live`. Refuted by a survey of crates that read their sources,
`path@knowledge-architect@docs/grounding/temporary-directory-crates.md`. It keeps the directories of
the last runs, eight by default and at least one by the type of its count, and has no removal at the
drop, so a run that passes leaves its files, which
`design@knowledge-architect@scratch-removed-by-a-guard` excludes. Its default place is the target
directory, inside this worktree, where a test whose project must lie outside every worktree cannot
work. It brings `cargo_metadata` and `sysinfo` into each package's tests.

### One program per tool of knowledge-architect `##one-program-per-tool`

`live`. A tool beside `klarch` reaches a project only once that project adds a subcommand to the main
of its maintenance crate, or installs a second program, a change per tool in every project, where
a command of `klarch` reaches every project by its pin move alone; and each program repeats the
refusals of a foreign build and of a version other than the pin.

### The gates library and the mutation library versioned on their own, every other crate in the lockstep `##independent-leaf-crates`

`live`. What it saves is the versions with identical code of the two libraries on crates.io, which
no target project's act meets, since every project knowledge-architect builds for pins the checker
beside them and moves the three in one change. What it costs, every target project meets at each
pin move: a mapping from
the checker's version to the versions of the two libraries, which no installed text carries, since
no placeholder of the shipped text fills in a crate's version, and `klarch init --rust` writes the
checker's version into all three pins of the maintenance crate, per `design@create@rust-scaffold`.
The release workflow's check that the tag is the version of every crate, the root changelog
assembled over one version line, the bump check's lockstep reading of every crate's file,
`design@check@changelog-bump-check`, and the one range of the `changelog` command over every crate,
`design@query@changelog-range-excludes-the-old-pin`, each change with it. The lockstep over it: the
session ranked that mapping, met at each pin move, above the versions with identical code on
crates.io, which no goal ranks.

### Every published crate on a version of its own `##per-crate-versions`

`live`. Every normal dependency between the crates of this workspace is an exact pin, so a release
that changes the installed text, the agent-skills crate's, gives a new version to the check, create,
testing and cli crates too, which pin it directly or through `check`; and each crate's bump class
would have to carry the changes of its dependencies that cross its public API, which the lockstep's
highest class over every crate covers.

### One version line on which a crate with no entry in a version is left unpublished `##sparse-version-line`

`live`. A crate left unpublished at a version whose second number moved jumps that number at its
next patch, which Cargo reads as an incompatible version under 0.x, per
`design@knowledge-architect@zero-x-minor-takes-the-second-number`, so a patch reaches its consumers
as a break, against `design@knowledge-architect@versioning-policy`.

### The whole workspace at opt-level 1 in the dev profile `##dev-profile-opt-level`

`live`. Measured by the iteration that `design@knowledge-architect@dev-deps-opt-level` re-takes, on
one machine: the build of the test binaries after an edit inside a function body took longer, in
the mean, than with the workspace's crates at 0, and the whole iteration, that build and one run of
the suite, took longer than with the dependencies alone at 1. In CI the workspace's crates are built
on every run, so the test build of every run, a warm cache included, took longer, in the runs that
the message of the commit "[agent-skills, cli, create, knowledge-architect] The dev profile builds
the dependencies at opt-level 1, here and in the workspace the setup skill shows" records with the
workflows that took them. Each release re-takes that iteration with the workspace's crates at 0 and
at 1, per `skill@klarch-release@release-branch`; the workspace at 1 measured shorter there reopens
this entry.

### The dependencies at opt-level 2 in the dev profile `##dependencies-at-opt-level-2`

`live`. Measured by the iteration that `design@knowledge-architect@dev-deps-opt-level` re-takes, on
one machine: with the dependencies at 2 the iteration was no shorter than at 1, and the clean build
of the tests took longer.

### A draft pull request at a branch's first push, which CI skips `##ci-skips-a-draft`

`live`. The design: a branch opens a draft pull request once it is pushed, and CI skips each run
while it is a draft. Among the 883 runs of `ci.yml` from 2026-10-15 to 2026-12-01, 776 were skipped
on a draft, and a skipped job reports `success`, which `gh pr checks` and a watch without
`--exit-status` take for a pass. The count is re-taken by the script in the message of the commit
"[plans, knowledge-architect, agent-skills, xtask] A spec: CI runs on a pull request opened when the
work is ready, Linux alone blocks a merge, and a release waits for the three systems".

### A run when a pull request is marked ready, and runs started by hand `##ready-and-dispatched-runs`

`live`. The design: CI starts when a pull request is marked ready, and otherwise on a run started by
hand with `workflow_dispatch`, to save a run on each push. The checks of a run started by
`workflow_dispatch` on a pull request's head branch satisfy no required status check of a branch
ruleset, even where they pass on its head commit, per `path@knowledge-architect@docs/grounding/github-actions.md`, so a pull request pushed to
after it was marked ready could not merge. What it saves is small once Linux alone is required: the
wait of a run on Linux, which `design@knowledge-architect@blocking-jobs` measures.

### Every system of the gates blocks a merge `##every-system-blocks-a-merge`

`live`. Its premise is that a state of main that fails on one system is one a target project on that
system cannot take. It does not hold here: a target project adopts a published version, and every
published version passes the gates on the three systems before the owner's word; a project that
takes knowledge-architect from anything but a published version, other than knowledge-architect's
own repository, is no target project, per `goal@serves-one-kind-of-project`; and
knowledge-architect itself is developed on Linux alone, as the owner reported at present. A merge then
waits for the slowest system, measured against Linux alone in the message of the commit "[plans,
knowledge-architect, agent-skills, xtask] A spec: CI runs on a pull request opened when the work is
ready, Linux alone blocks a merge, and a release waits for the three systems".

### Linux alone on each pull request, and the other systems on a schedule `##other-systems-weekly-on-main`

`live`. The design: each pull request runs the gates on Linux alone, and Windows and macOS run weekly
on main, near a release, and by hand on a branch judged sensitive to the platform. A defect that only
one of those systems shows is then found up to a week later, among every merge of that week, where a
run of each pull request shows it on the one that caused it, and the design needs a schedule and a
judgement of when to start a run by hand: over the 18 runs of `ci.yml` with the
three systems, from 2026-11-25 to 2026-12-01, one pull request had such a defect, run 46517048652 on
Windows, which clippy for Windows run on Linux had passed. A scheduled workflow runs on the default
branch alone, and is turned off after 60 days with no activity in a public repository, per
`path@knowledge-architect@docs/grounding/github-actions.md`.

### The pool of worktrees in one Component with the history tasks a session runs `##pool-shared-with-the-history-tasks`

`live`. One Component, "the git tasks a session runs", would hold the pool of worktrees beside a
command that rewrites a branch's history. It was not kept because that is a list of tasks, not one
purpose: a history edit and a pool of worktrees share no type, no invariant and no failure mode, so
neither's decisions would be read with the other's.

### The history commands' queries hosted in `query` `##history-queries-hosted-in-query`

`live`. The read-only commands over a branch's history, such as `list-large-paths`, would be commands of `query`. It
was not kept because `query`'s purpose head covers a project's record and the changelogs of its dependencies, and the
blobs and commits of a branch are neither; and because the commands run in a repository no manifest governs, where
`query`, which reads a project's record through the model, has nothing to read. It would change an interface others
consume, the packages a consumer depends on for the commands.

### The history crate named `rewrite` `##history-crate-named-rewrite`

`live`. The crate and its command would be named after the rewrites, as the work's first lead had it. It was not kept
because the crate also holds queries that rewrite nothing, such as `list-large-paths`, which the name would misdescribe.
It would change an interface others consume, a package name and a command name.

### The pool's logic in `check`, `query`, `create` or `git` `##pool-in-an-existing-crate`

`live`. The pool would be a module of an existing crate. It was not kept because each one's purpose
head covers another domain: `check`, `query` and `create` take decisions about a project's
documents, and `git` holds operations stated in git's own terms, never a step that decides for a
tool's matter, such as which slot a take leases, per
`principle@an-operation-in-git-s-terms-is-the-library-s`.

### The findings on the installed agent files kept before the last phase `##installed-files-before-the-last-phase`

`live`. It would change what a command does over a stale install: every writer refused, and a run reporting no
reference beside the install finding. No check reads these findings, and the model is complete without them,
whichever crate held the check and whichever of the files was missing: over a missing one the model is built
of the tree as it is, and a reference to what it defined is reported as unresolved.

### `#[non_exhaustive]` on every public enum expected to grow `##non-exhaustive-on-growing-enums`

`live`. It assumed the attribute prevents breakage. It relabels a break that hits only the consumers
who opted into an exhaustive match, and removes that option from every consumer. Under 0.x it buys
no version number, because major and minor both bump 0.MINOR.

### A finding's kind beside a text built at the site that raises it `##finding-kind-beside-its-text`

`live`. A finding would hold a kind, as a string `{ check, name }` or as an enum, and the two texts
its site formats. The site writes both, so the kind can disagree with the text, and a test that
compares the kind passes over a wrong text; a kind held as a string also fails silently when it is
renamed, as the classifiers that told a finding by its text did.

### An extension that builds the checker's variants and gets their text `##extension-builds-the-checker-s-variants`

`live`. An extension would raise a kind of the checker, such as a dangling reference, and get the
checker's text for it. Every variant and its bricks would then be consumer interface, so a check
removed with its variant, or a variant reshaped, would be a breaking change of the library. It
stays live as a fork's choice: the session ranked internal variants above one text per kind for an
extension, which no goal ranks.

### Every form of `klarch` the installed text has an agent read made consumer interface `##forms-the-installed-text-reads-made-interface`

`live`. Each printed form of `klarch` that an installed skill or agent reads and acts on, such as a
finding's line, the notice naming the phases a stopped run did not judge, or a command's summary,
would be consumer interface of `cli`, so a change of its wording would take a changelog entry and a
bump, from `goal@agents-get-a-complete-workflow`: a change of such a form changes what a project's
agents do. The installed text and the binary ship in one version, at one exact pin, so a change of
the form reaches a project only with the text that reads it.

### A machine-readable form of the checker's output made consumer interface `##machine-readable-checker-output`

`live`. `klarch` would print its findings and its outcomes in a form such as JSON that a consumer
relies on. No goal names a consumer that reads the checker's output from another language, and the
Rust library at `knowledge_architect::` already gives a consumer every finding as data. The owner
reported, as a judgement of expected use, that such a form would serve little or no purpose. The JSON that `klarch transcript` and
`klarch worktree` print, which a saved workflow reads, stays internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, and is outside this alternative.

### Every exclusion from a Component's operating conditions put to the owner `##exclusion-put-to-the-owner`

`live`. It spends a ruling of the owner on each failure the admission test of
`principle@code-designed-for-its-operating-conditions` settles, where both limbs, a situation
outside the intended use and a cover needing more than one check at a site that already performs
the operation, are the session's to argue.
A doubt remains that the session's exclusions serve every goal: an exclusion that drops a case the
intended use meets is the failure this design would have caught before it was written.
