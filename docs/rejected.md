# Rejected designs — knowledge-architect

The designs this project did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@knowledge-architect@design` whose argument covers it. An entry stays `live` while its
reason holds, and is marked `void` when it no longer does.

### The checker's crate in crates/knowledge-architect `##crate-directory-named-after-project`

`live`. Refuted by a run, not by argument: in a scratch project named knowledge-architect with a
component at that path, the check stopped in phase 1, because the directory's basename and the
project's name are the same anchor. A crate directory is named by its role.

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

### The implementation's module tree as the public API, with only its visibility narrowed `##module-tree-as-public-api`

`live`. A consumer would learn the internal layout: thaum's rules extension at thaum's e98e296 named
13 of the 16 modules public at 465ff35: the distinct names `git grep -o "documentation::[a-z_]*"`
prints over its tools/rules-corpus, the function `component_dir` aside. Moving an item between files
would be a library break, and the public surface would be computed from the whole module tree rather
than read in one file.

### The harness kept a role module of `check`, re-exported by `cli` at `knowledge_architect::testing`, with the shared test crate unpublished `##harness-kept-in-check`

`live`. It spares an extension's tests one change of import and one more dependency, and the project one first publish. It is the import path extension writers use. It loses on a ranking, per `design@knowledge-architect@testing-crate`: the owner ranked a harness that an extension's tests do not pull separately, which the owner reported believing less natural, above the costs it spares, which no goal ranks.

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

### `#[non_exhaustive]` on every public enum expected to grow `##non-exhaustive-on-growing-enums`

`live`. It assumed the attribute prevents breakage. It relabels a break that hits only the consumers
who opted into an exhaustive match, and removes that option from every consumer. Under 0.x it buys
no version number, because major and minor both bump 0.MINOR.

### A finding's kind beside a text built at the site that raises it `##finding-kind-beside-its-text`

`live`. A finding would hold a kind, as a string `{ check, name }` or as an enum, and the two texts
its site formats. The site writes both, so the kind can disagree with the text, and a test that
compares the kind passes over a wrong text; a kind held as a string also fails silently when it is
renamed, as the classifiers that told a finding by its text did.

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
