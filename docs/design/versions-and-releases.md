# knowledge-architect design: Versions and releases

## 3. Versions and releases

### Every crate carries one version, and so does the installed text `##version-lockstep`

`[workspace.package] version` is the version of every crate. The skills a checker installs are the
skills of that exact version, and `check` pins the agent-skills crate at it exactly. A project
therefore never runs a checker whose installed skills describe another version's commands, since a
binary of another version than its manifest pins refuses to run, per
`design@check@installed-binary-version-check`, which
is what lets a project pin one version and move when it chooses, per
`goal@every-target-project-can-adopt-it`. The gates library and the mutation library are in
the same lockstep: the setup skill that recommends the first and asks the second, which runs the
hand mutation, is the same version's, so a project pins
one version for all of it.

**No project knowledge-architect builds for depends on a crate of this workspace without pinning
the checker.** knowledge-architect asks every target project to use the checker, per
`goal@serves-one-kind-of-project`, which admits making what knowledge-architect provides usable
outside a target project or where a project does not follow an ask, and never owes it; the owner
reported no target project, known or planned, that depends on a
crate published today without the checker. One package of a project, such as a tool of its own, may
still depend on one crate alone, as `design@knowledge-architect@changelog-per-published-crate` says.
A target project's maintenance crate pins the checker, the gates library and the mutation library
together, per `design@agent-skills@xtask-pins-checker`, and moves them in one change, per
`skill@knowledge-architect-setup@moving-the-pin`, so a version with identical code costs it no step
beyond the edit of a number it makes anyway. **A change of the scope goal under which
knowledge-architect serves consumers of a crate who need not pin the checker, as the planned agent
bundler crate may, reopens this head**: the owner reported that crate as having consumers apart from
the usual target project, often the same projects but not necessarily. For such consumers, a
version with identical code is one they see with nothing in it for them. The scope goal's
admission of a use outside a target project leaves this head standing: that use is of the `klarch`
binary installed at user scope, which the owner reported running so, as `klarch init` needs; a
release that changes nothing of that use costs its user nothing, since the user skips it; and that
use reaches the crates of this workspace only inside the binary, the history crate among
them, while the consumers that link crates of this workspace as libraries, target projects'
maintenance crates, pin the checker, the gates library and the mutation library together, as
above. So versions per crate would save no consumer a step.

The costs accepted:

- a fix to one library alone is released as a version of every crate;
- at each release, crates.io receives a version with identical code of every crate the release did
  not change, which is contrary to good practice toward a shared registry: a registry where every
  publisher did so would hold mostly versions with nothing new. This cost grows as the crates
  stabilize; `grep -n '^## ' crates/*/CHANGELOG.md` takes it again over every version.
  `skill@klarch-release` shows, at each release, the crates with no section for the version being
  released; growth of that list is the evidence that reopens this head.

The nearest rival keeps the lockstep for every crate but the gates library and the mutation library,
on which no published package depends, so no exact pin carries a version to them;
the gates library depends on the git library,
pinned exactly, so under that rival its own versions would each still name one version of the git
library. What it saves,
the versions with identical code of the two libraries on crates.io, reaches no target project, since
each pins the three crates together, so no argument from the goals defeats either shape. That saving
is small now: the owner reported expecting every crate to change in most releases in the short
term, and the crates to stabilize in the longer term, a report open to challenge. The lockstep over
that rival: the session ranked the cost every target project meets at each pin move, a mapping from
the checker's version to the versions of the two libraries, above the versions with identical code
on crates.io, which no goal ranks. Versioning every crate on its own still gives a new version to
every crate that pins a changed one, and one
version line on which a crate with no entry is left unpublished breaks Cargo's reading of a later
patch, `rejected@knowledge-architect@sparse-version-line`.

**Relies on:**

- `design@check@installed-binary-version-check`
- `design@agent-skills@xtask-pins-checker`

### A version's bump is the class of what it changes in a consuming project `##versioning-policy`

The table classes what the consumer interface does in a consuming project, as
`design@knowledge-architect@this-repository-s-consumer-interface` lists it: the checks the checker
runs over its tree, its commands, with the printed forms
`design@knowledge-architect@printed-output-internal-unless-named` names, its manifest, the library
API of the crates of the consumer interface and the installed skills. A check, a command or an
addition in the table is one of those. A change internal to this repository, such as a test, a gate
or a subcommand of tools/xtask, is outside the table, and so is a change to an internal crate's API
that no consumer meets, and a file a crate ships for reading alone, such as its changelog: each is
at most a patch, since no consuming project meets it, and the version tells a consuming project what moving to it may change in it, as the last
paragraph says.

| bump | when |
| --- | --- |
| patch | skill changes; a check becomes looser; code changes that change no check and no command |
| minor | a check becomes stricter, or a check is added, even when a project must change its content to pass it; additions that change nothing existing; command and manifest changes that only add |
| major | a command change that breaks existing usage; a change to the documents and homes a project must carry; a manifest that was valid and stops being accepted; a breaking change to the library API of the consumer interface |

The bullets below refine the table.

- **A stricter check is minor even when it requires a content change.** Every stricter check may
  require a content change in some project, so a major row that took every content change would
  leave the minor row with no check in it, and two rows that overlap give a changelog entry no
  single class. The major row keeps the changes a project meets as a refusal of its shape: a
  required document or home, and a manifest that stops being accepted.
- **A looser check is a patch.** A check that reports less fails no tree that passed, so it gives
  rise to no failure in a project that moves to the version. The one consumer it can fail is a
  test that pins findings of `check`'s own checks, which the section "Testing an extension" of
  `testing`'s crate documentation advises against. Every project pins the checker exactly, per
  `design@agent-skills@exact-pin`, so that consumer meets the change only at an explicit pin move,
  and the Migration entry of `design@knowledge-architect@changelog-entries` names the change for
  it.
- **The library API is a surface of its own**: the library at `knowledge_architect::…`, an
  extension's, with every item re-exported there, and the libraries of `gates`, `mutate` and
  `testing`. A breaking change there makes an extension, its tests or a project's maintenance binary
  fail to compile, which is worse than a new finding, so it is major, and never a patch. Which
  changes to the library are breaking is narrowed by `design@knowledge-architect@ne-minimal`.
- **The manifest test.** Under a minor release every manifest that was valid stays valid. Renaming
  a key is major, unless the old spelling stays accepted with a deprecation finding.
- **Size does not make a major.** A major that sometimes means "breaking" and sometimes means
  "large" stops being read as "breaking".
- **A patch can bring a finding**, per `design@knowledge-architect@skill-change-is-a-patch`.
- Which change gets an entry in a crate's changelog, and with which category and which class, is
  `design@knowledge-architect@changelog-entries`, and in which crate,
  `design@knowledge-architect@entry-owning-component`.

Which number of the version each class moves under 0.x is
`design@knowledge-architect@zero-x-minor-takes-the-second-number`. A release that changes only
skill text publishes every published crate with identical code. A project can therefore tell from
the version alone whether moving to it may make a check stricter, refuse its layout or its
manifest, or break its extension's build. The Migration entries of every version crossed, a
patch's included, say what else it must change, per `goal@every-target-project-can-adopt-it`.

**Relies on:**

- `design@agent-skills@exact-pin`
- `design@knowledge-architect@this-repository-s-consumer-interface`

### A skill change is a patch, though it can bring a finding `##skill-change-is-a-patch`

A skill change is a patch, and after it a project's installed files differ from the new text until
it runs the install. A project meets this only when it moves its pin, since every project pins the
checker exactly, per `design@agent-skills@exact-pin`. A skill change as a patch
over a minor, which no goal ranks: the owner's ranking.

**Relies on:**

- `design@agent-skills@exact-pin`

### Under 0.x, a minor or a major change bumps the second number of the version, and a patch the third `##zero-x-minor-takes-the-second-number`

Under 0.x, Cargo has two positions: a requirement "0.3" accepts 0.3.2 and refuses 0.4, as the
passages of the Cargo book quoted in `path@check@docs/grounding/cargo-semver.md` say. So while at
0.x, the classes major and minor of `design@knowledge-architect@versioning-policy` both bump
0.MINOR, and patch bumps 0.x.PATCH, and a version stricter than a patch never reaches a project
through a plain `cargo update`. A library break and a stricter check therefore get the same
version number, 0.MINOR; the class still keeps a library break out of a patch.

The nearest rival gives a minor change the third number, which the Cargo book admits: releases
under "0.y.z" "can treat changes in "y" as a major release, and "z" as a minor release", as the
grounding file quotes it. Every project pins the checker exactly, per
`design@agent-skills@exact-pin`, so under either numbering a version of the checker reaches a
project only when the project chooses to move its pin. Each numbering gives two classes one
number: this one a minor and a major change, as above, and the rival a patch and a minor change.
The second number over the third: the session ranked a minor change told apart from a patch above
a minor change told apart from a major one, which no goal ranks. The owner reported having taken
the second number as the usual practice, a report that the book's reading puts in question.
Whether to take the book's reading is `issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number`.

**Relies on:**

- `design@knowledge-architect@versioning-policy`
- `design@agent-skills@exact-pin`

### The changelog records what a consumer must plan for: one entry per change of the consumer interface that passes a test `##changelog-entries`

An entry of a crate's CHANGELOG.md is written for a consumer planning a move to the version, per
`goal@every-target-project-can-adopt-it`. It exists only for a change of the consumer interface, as
`design@knowledge-architect@this-repository-s-consumer-interface` lists it, since a change no
consumer meets tells a consumer nothing to plan for; and it exists when the change passes one of
three tests, and its category names that test:

- **Migration**: one entry per thing a consumer must change in its own files, saying what.
  Running the install of the agent skills again is never an entry; a change the consumer must make
  to its own files because of the new skills is one. An entry that adds a required document or
  home says it holds for every project the consumer's tests build, mock projects included: a
  consumer whose extension tests the checker over its own fixture projects otherwise meets the
  change as failing tests. A check made looser is an entry, a patch, naming the check that
  reports less: a consumer whose tests pin findings of `check`'s own checks must change them.
  An entry for a change of the rules a project's recorded content must meet names the section that
  brings that content to them by its title, verbatim: an audit axis's section of
  `skill@knowledge-architect-project-audit`, or the review of the whole goal set,
  `skill@knowledge-architect-goal-setting@whole-set-review`, except a change under which every
  record that met the old rules still meets the new ones, and a change to the default criteria of a
  Component, per `design@agent-skills@audit-triggers`. It cites none, since a changelog holds
  no reference, per `design@knowledge-architect@changelogs-hold-no-citation`, and the move of the pin
  lists each entry that names such a section and opens an issue that holds the audit until the
  owner schedules it. Why the title is verbatim, and why
  neither a category nor a field of its own carries the trigger, is
  `design@agent-skills@audit-triggers`.
  A change to where a consumer finds the entries it must act on is an entry, in the changelogs
  that `design@knowledge-architect@entry-owning-component` names for it.
- **New features**: something a consumer can start using, in one line; the documentation carries
  the detail.
- **Workflow**: a change to the installed skills that a person watching agent sessions would
  observe: a new or removed action, file, commit, pull-request shape, or question put to the owner.
  A rewording or a clarification is not one. The crate whose changelog takes it is
  `design@knowledge-architect@entry-owning-component`'s.

Each entry is one list item that tags its category and its class, `- <category>, <class>: <text>`,
per `design@model@changelog-entry-categories`, except in a version that `[changelog] unclassed`
lists, whose entries carry no tag, in the changelog of each crate that
`design@knowledge-architect@entry-owning-component` names, so the crate's file says which part of
the project the change touches, where the version number alone cannot; the class is the one
`design@knowledge-architect@versioning-policy` gives it. **A change with no entry is at most a
patch**: every minor or major change passes the migration or the new-feature test. So the
release's bump is the highest class among its entries, a patch at least, and a review of the
release can tell a missing entry from a change that owes none. An entry describes the release's net
effect: a change reversed before the release has none, and a change to something added since the
last release, a skill, a section, a check or a command, edits the entry that announces that addition
and writes none of its own.

**Relies on:**

- `design@knowledge-architect@versioning-policy`
- `design@knowledge-architect@this-repository-s-consumer-interface`

### A changelog entry goes to every crate whose interface a consumer meets the change through, wherever its code lands `##entry-owning-component`

An entry of `design@knowledge-architect@changelog-entries` is written in the changelog of the crate
whose interface the consumer meets the change through, wherever the change's code lands, by
`design@knowledge-architect@this-repository-s-consumer-interface`: a finding of a check in `cli`,
even where its code is in `check`, or phase 2, in `model`, reports it; a key of the manifest in
`cli`, the tool's interface, though `model` reads the manifest; a command or an option in `cli`; a
printed form `design@knowledge-architect@printed-output-internal-unless-named` names in the crate it
names it with, `cli` for what `klarch` prints, `gates` for what the gates runner prints and `mutate`
for what the hand mutation prints; a change of an item at `knowledge_architect::…`, or of a method a
consumer can call there on a re-exported type, in `cli`, wherever its code lands, in `check`,
`model` or `git`; an item of `testing`'s library, the items of `check`'s module `run` that it
re-exports included, in `testing`; an item of the gates library in `gates`, and of the mutation library in
`mutate`. An internal change that changes what a consumer meets, such as a change of `git` that
alters a check's verdict, is entered in the interface crate the consumer meets it through; an
internal change no consumer meets has no entry. A change that a consumer meets through several
crates is an entry in each of them, since a reader of one crate's package by hand reads that
crate's changelog alone, per `design@knowledge-architect@changelog-per-published-crate`, and the pin
move reads the changelogs of the crates in the project's graph alone, per
`design@query@changelog-selects-by-repository`. A change to where a consumer finds the entries it
must act on is met through the changelog or changelogs that the consumer's installed text reads,
since a consumer whose installed text predates the change reads those alone, so its entry is written
there. A change of the installed text goes to `agent-skills`, though that crate's library is
internal, per `design@agent-skills@installed-text-is-the-crate-s-consumer-interface`: the installed
skills are the text the crate agent-skills ships, so `[changelog.category-components]` in
knowledge-architect.toml admits the Workflow category in that crate's changelog alone.

The nearest rival places an entry in the crate whose code the change lands in. It is simpler for
the author, whose diff names that crate, and it shows the reader the internal layering of the
checker: the reader of a check's finding would have to know that phases 1 to 3 run in `model`, per
`design@knowledge-architect@model-crate`, to look for it there. An entry in the crate that defines a
re-exported item loses for the same reader: no consumer's build names `check` or `model`, per
`design@knowledge-architect@the-binary-crate-keeps-the-package-name`, so a consumer never reads
their changelogs. A source file at the root for the
entries of no single crate loses too: the reader of one crate alone never reads it, and the root's
name, `knowledge-architect`, is the binary's package's, so its heading would collide with the
binary's in the assembled file, which names each crate by its package.

**Relies on:**

- `design@knowledge-architect@changelog-per-published-crate`
- `design@query@changelog-selects-by-repository`
- `design@knowledge-architect@this-repository-s-consumer-interface`

### A changelog section's content is fixed at its release `##changelog-section-fixed-at-release`

A crate's CHANGELOG.md has one section per version with an entry in that crate, and one working
section above them, `Next release`, which the release renames to its version. The working section
may be reworded, restructured or pruned at any time. A released section's content never changes;
its structure may.

**A released section is already published, unchangeable.** Every published crate ships its own
changelog, per `design@knowledge-architect@changelog-per-published-crate`, and a version once on
crates.io cannot be replaced: the Cargo Book's page on publishing says a publish is permanent and
its version can never be overwritten, so the section a consumer reads at the version it pins is
fixed there. A correction of a released section's content in the repository would make the
changelog say two things of one version, and a consumer that planned its move from the package it
fetched would never see the correction. The nearest rival, a released section corrected after its
release, loses on that fact. A change of structure changes nothing a consumer plans from, so it is
allowed: a heading; an entry moved into another crate's file under its category, with its version,
its class and its text; and a span rewritten in words that name what it named, the repair of a span
shaped as a reference, per `design@knowledge-architect@changelogs-hold-no-citation`.

A finding of the bump check, `design@check@changelog-bump-check`, on a released section has no
repair this head admits, since a version and the classes of its entries are content: it is a
question on this head or on that check, for `skill@knowledge-architect-design`.

**Relies on:**

- `design@knowledge-architect@changelog-per-published-crate`

### No changelog holds a reference: each crate's changelog is read at the citation-free level `all`, where no span resolves `##changelogs-hold-no-citation`

Each crate's CHANGELOG.md is in the walk, since this repository keeps its changelogs in the
changelog model that `[changelog]` declares in knowledge-architect.toml, and a changelog that a
`[walk]` row keeps out stops every writer of the assembled file, per
`design@model@assembled-file-not-overwritten`. It is matched by a glob of the level `all` of
`[walk.citation-free]` in knowledge-architect.toml, under which a span shaped as a reference is a
finding whether or not it resolves, and no span resolves, per `design@check@citation-free-paths`. A
span that names something of the project is written in words, or as a placeholder in angle brackets
where it illustrates the grammar, never with its backticks removed, per
`principle@plain-text-is-no-repair`. The assembled file at the root is a generated file,
outside the walk, per `design@model@every-declared-path-is-checkable`, so its spans, the crates' own, are
judged once, in the crates' files.

A changelog faces outward: it is read in a consumer's registry sources and in the
repository, where no reference resolves, so a span shaped as one names nothing to its reader, as on
a crate's page, per `design@knowledge-architect@crates-io-page-file`. And a released section's
content is fixed at its release, per
`design@knowledge-architect@changelog-section-fixed-at-release`: the copy a published package holds
is never replaced, so a citation in it of an entry later renamed or removed stays stale there, and
the repository's copy follows the rename only by a rewrite of the span, which that head admits as
structure. A span written in words asks for no such rewrite, since no check resolves it. So no text
of a changelog owes a reference, per `design@agent-skills@a-reference-claims-a-revisit`. The rival
level `entries`, under which a changelog could cite the installed text as the installed copies do,
loses on both facts: its citations resolve nowhere a consumer reads them, and the installed text
changes from release to release, so each rename of what a released section cites fails the check
until that released section is rewritten, while the published copies keep the stale span. Every
check reading the changelog and resolving its spans is
`rejected@knowledge-architect@changelog-read-by-every-check`.

The cost: a span of `Next release` that names, in words, an entry later renamed or removed is
reported by no check, against `goal@documentation-stays-consistent` for this project's own
changelogs; the release's review reads each entry, per
`design@knowledge-architect@changelog-reviewed-at-the-release`.

**Relies on:**

- `design@check@citation-free-paths`
- `design@knowledge-architect@changelog-section-fixed-at-release`
- `design@agent-skills@a-reference-claims-a-revisit`
- `design@model@assembled-file-not-overwritten`

### The branch that makes a change writes its changelog entries `##the-branch-writes-its-changelog-entries`

The branch that makes a change writes its entries, in the `Next release` section of the changelog
of each crate that `design@knowledge-architect@entry-owning-component` names; the assembled file
follows, written by `cargo klarch check --fix`. It writes them because its author
knows what changed and in which class at that moment; rebuilt at the release from commit messages,
an entry is lost when nothing asks for it, as one change to a shipped skill after 0.1.0 was.

### The changelog entries are reviewed once, at the release, rather than at every merge `##changelog-reviewed-at-the-release`

The entries are reviewed once, at the release, for what no check asserts: whether a change owes an
entry, by the tests of `design@knowledge-architect@changelog-entries`; its category and its class;
its crate, by `design@knowledge-architect@entry-owning-component`; and the truth of what it says the
checker reports, refuses or accepts. The shape of each changelog, its sections, the grammar of its
entries, its preamble, the bump of each version and its spans, is checked at every run, per
`design@check@changelog-opt-in` and `design@knowledge-architect@changelogs-hold-no-citation`. The
entries are reviewed at the release rather than at every merge, because a release branch can repair
any gap before anything is published. The release review is where every entry is read against the
range, and no other axis reads an entry's claims about the checker's behaviour.

### A project moving its pin reads the changelogs of its dependencies in the sources cargo fetched, through `klarch changelog` `##changelog-the-pin-reads`

The pin move, `skill@knowledge-architect-setup@moving-the-pin`, fetches the new version, then runs
`cargo klarch changelog knowledge-architect --from <old pin>`, which reads the CHANGELOG.md of every
crate of the checker's project the consumer depends on, in the registry sources cargo unpacked, and
prints their entries for the versions crossed in the assembled layout, each version's Migration
entries under one heading. Which crates it reads, which versions it prints and how it runs Cargo
are `query`'s, from `design@query@changelog-selects-by-repository`. People read the assembled file
at its path in the repository, which each crate's preamble names in words, per
`design@check@category-order-in-preamble`, and links only by a URL the manifest declares, per
`design@check@preamble-links-only-the-declared-url`.

The constraint derives from `goal@every-target-project-can-adopt-it`: each target project moves to a
new version when it chooses, and the Migration entries of every version crossed say what it must
change. With one changelog per crate, per
`design@knowledge-architect@changelog-per-published-crate`, those entries are spread over one file
per crate, each with a section per version; read by hand, an entry is missed with no sign, so the
reading is a tool's, per `goal@tasks-a-tool-does-better-are-the-tool-s`, and the tool is the binary
the project pins, which links the changelog model. Once cargo has fetched the new version, the
registry sources hold every crate of the consumer's graph at the version it pins, so the reading
needs no host but the one cargo fetched from.

The nearest rival reads the assembled file in the checker's repository, on GitHub. Two facts defeat
it: a sandboxed session may reach the registry and no other host; and a GitHub address needs the
crate's `repository` and a tag scheme, where a path in the registry sources needs neither.

**Relies on:**

- `design@knowledge-architect@changelog-per-published-crate`

### The project stays at 0.x until the owner asks to leave it `##stays-at-zero-x`

Breaking changes are allowed, and expected, while the shape of the tool and of its workflow
converges. The project leaves 0.x when the owner asks for it, and on nothing else: no open issue,
plan document or other pending work gates the move. Whether the tool and its workflow have
converged is a weighing, and the weighing is the owner's, per
`goal@the-owner-decides`.

### A change's cost is first what a consumer could no longer do, and a migration is the lowest cost `##capability-cost-before-migration`

An argument that a change is expensive names its costs in this order:

- **What a consumer could no longer do** once the change lands, and why a consumer would want to
  do it: a use the change removes, named with the use it served. This is the cost to measure and
  to weigh.
- **The migration** the change asks of a consumer that moves its pin: the files it rewrites and
  the references it renames, which the changelog's Migration entries name. A migration is measured
  and named, and it is the lowest kind of cost: a mechanical rename argues against nothing that a
  lost use does not.

The ranking is the owner's: the owner set the test, what a future consumer would no longer be able
to do and why they would want to, weighed a migration as one of the lowest arguments to take into
account, and ruled that it ranks as the lowest cost.

### A version of the project's code is published from main, after its merge, on the owner's word `##publish-after-merge`

A merge to main publishes nothing, and any number of merges land between two releases. A release
is a branch like any other: reviewed, and merged once CI passes on its head. Then the version's tag
is pushed on main's head, and the tag starts the release workflow,
`path@knowledge-architect@.github/workflows/release.yml`, whose job `verify` checks that the tag
names a commit on main and the version every crate carries, and whose job `gates` runs the gates on
the three systems at the commit the tag names, per `design@knowledge-architect@release-platform-check`.
Before the tag is pushed, main's tree
is compared with the reviewed head's: the owner's word is given on a run of a tag, per
`design@knowledge-architect@owner-word-mechanism`, so that comparison is what ties the tag to the
tree the review judged. The word is given after the review and the merge, per
`goal@the-owner-decides`. The order follows what can be undone. A mistake on
main is repaired by a later commit, and a tag that no version follows is deleted, while a version
published on crates.io can be yanked and never deleted, so the irreversible step comes last, after
review and CI have judged exactly what it publishes. The cost: main states the new version from the
merge until the publish, and a declined approval or a failed publish leaves that statement false
until a repair lands. A new crate's placeholder holds none of the project's code, and its moment is
`design@knowledge-architect@placeholder-at-the-merge-of-its-crate`. The procedure is
`skill@klarch-release`.

**Relies on:**

- `design@knowledge-architect@owner-word-mechanism`

### A release publishes only after the gates passed on the three systems at the commit its tag names `##release-platform-check`

The job `gates` of `path@knowledge-architect@.github/workflows/release.yml` calls
`path@knowledge-architect@.github/workflows/gates.yml` on the three systems of
`design@knowledge-architect@platforms-served`, at `github.sha`, the commit the tag names, once the
job `verify` has passed, so a tag that `verify` refuses runs no system. The job `publish`, which
waits for the owner's approval, per `design@knowledge-architect@owner-word-mechanism`, needs `verify`
and `gates`, so the owner is asked to approve only a tag whose tree passed the gates on each system.
The run passes no `--merge-ready`, per `design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready`. It checks the commit
that is published: the rebase merge of `design@knowledge-architect@rebase-merge-alone` gives main new
SHAs, so no pull request's run checked the commit main holds. A test of
`path@xtask@tests/workflows.rs` compares the workflow whole.

The nearest rival, a step of `skill@klarch-release` that looks for a successful run on the three
systems before the tag, can be skipped, and finds no run on main's commit unless it starts one, or
a run of `design@knowledge-architect@weekly-cache-fill-on-main` happened to start at that commit. The
cost is one run on the three systems per release before the approval, longer while no macOS runner
is free.

**Relies on:**

- `design@knowledge-architect@rebase-merge-alone`

### The owner's word to publish through the release workflow is the approval of its deployment `##owner-word-mechanism`

The publish job of the release workflow runs in the GitHub environment `release`, whose required
reviewer is the owner, and waits for the owner's approval of its deployment. That approval is the
owner's word to publish, per `goal@the-owner-decides`. The trusted publisher of
each crate names that environment, per `design@knowledge-architect@publish-credential`, so a run
outside it gets no token, and the environment admits only runs of a tag `v*`;
`gh api repos/teoboutin/knowledge-architect/environments/release` and its
`deployment-branch-policies` re-read both settings. The nearest rival,
the word given in the conversation and the publish then run by the agent with a token in its
shell, leaves no record of the word outside the transcript, and leaves the agent holding a
credential that publishes; the approval is recorded by GitHub against the run of one tag.

The approval is a separate act with its own record, not a barrier against an agent: an agent whose
`gh` holds the owner's token with the `repo` scope can approve a pending deployment through the API.
That the approval is the owner's alone is an instruction of `skill@klarch-release`.

**Relies on:**

- `design@knowledge-architect@publish-credential`

### A release's tag is created, pushed and deleted on origin by the owner, or by the session where the owner asks it to, and each push read back on origin by the session `##owner-pushes-the-release-tag`

At the tag of a release, `skill@klarch-release` has the session run `git pull --ff-only` in the main
checkout, which holds main, since git refuses to check out main in a feature worktree while the main
checkout holds it, and the comparison of main's tree with the reviewed head's, per
`design@knowledge-architect@publish-after-merge`, and has the owner run the creation of the
annotated tag `v<version>` and its push to origin, which starts the release workflow, or run them
itself where the owner asks it to in the conversation. A pushed tag that is deleted, after a failed
`verify` job, a declined approval or a run that uploaded nothing, is deleted on origin
the same way, `git push origin :refs/tags/v<version>`. Once a push has run, the session reads
`git ls-remote origin refs/tags/v<version>` before it goes on: the tag must
be listed after its push, and absent after its deletion, and the session deletes the local tag,
`git tag -d v<version>`, only once it is absent. The command exits 0 in both cases, and prints one
line for a tag origin holds and nothing for one it does not, as it does for `v0.10.0`, which origin
holds, and for `v99.99.99`, which it does not. That check serves
`goal@the-owner-s-word-is-verified`: the session checks what it can read of a fact the owner
reports. The push is not the owner's word to publish, which stays the approval of the deployment,
per `design@knowledge-architect@owner-word-mechanism`.

It stands on a behaviour of the harness: **its auto mode refused the tag push to the session**, in
the release of 0.10.0, by the retrospective report of that release, which the message of the commit
"[agent-config] The release's tag push and its deletion are the owner's, its changelog axis is
split at judgement, and its dry-run warnings are counted by name" carries out. It was seen once and
is not reproduced here. The push refused was one the skill gave the session as its own step, and
that report does not say that the owner had asked for it. In the release of 0.11.0 the owner asked
the session to create and push the tag, and the push ran with no refusal, by the retrospective
report of that release, which the analysis the commit "[intake] The analyses of seventy-nine
received retrospective files, nineteen outcomes for the owner" adds quotes. Whether the auto mode
weighs the owner's request, or the two pushes differ by some other condition, is not established: the
session assumes the request is the difference. A refusal of a push the owner asks for costs one
refused command, after which the owner runs it as before, and nothing else argues for refusing that
request: the push is no word to publish, and `goal@the-owner-decides` reserves no push to the owner.
The session runs no push the owner did not ask for, the one kind seen refused. The refusal came
before `git tag` ran, by the report of 0.10.0, so which of the creation and the push the harness
refuses alone is not established, and the two stay together, with the owner or with the session the
owner asks. The deletion pushes the same ref, and its refusal is assumed from the push's, not seen.

The read-back follows every push, the session's own included, so the step after the push reads
one fact, what origin lists, whoever ran the push, and the skill states one procedure where it would
otherwise state two. After the session's own push the read costs one command, and confirms what the
push's exit code already says.

The nearest rival, the session creating, pushing and deleting the tag unasked, loses on that
refusal, as `rejected@knowledge-architect@session-pushes-the-release-tag` records. The other rival,
a permission rule of the project's settings under which the session pushes and deletes the tag,
spares the owner the two commands only at a release that adds no crate, since
`design@knowledge-architect@owner-confirms-the-trusted-publisher` brings the owner to the step
whenever a crate is new, and whether such a rule lifts the auto mode's refusal is not established.
The push can be undone, a tag deleted before the deployment is approved, so `goal@the-owner-decides`,
under which the owner decides every action that cannot be undone, does not rank the two. The owner's
push over the permission rule: the session ranked a rule whose effect on the auto mode's refusal is
not established above the owner's two commands at a release that adds no crate, which no goal
ranks.

**Relies on:**

- `design@knowledge-architect@owner-word-mechanism`

### A new crate's trusted publisher is confirmed by the owner, and checked by the session against the crate's `trustpub_only` `##owner-confirms-the-trusted-publisher`

At the tag of a release, `skill@klarch-release` has the owner confirm the trusted publisher of each
crate the release adds, and has the session check that confirmation, before the tag, against the
crate's `trustpub_only` field at `https://crates.io/api/v1/crates/<crate>`, which must be `true`.
The field verifies that the crate requires trusted publishing, so that a publish with no configured
publisher fails; it does not verify the configuration itself. It serves
`goal@the-owner-s-word-is-verified`: the session checks what it can read of a fact the owner
reports.

It stands on a behaviour of crates.io: **it serves a crate's trusted-publisher configuration only
to a logged-in request**.
`https://crates.io/api/v1/trusted_publishing/github_configs?crate=<crate>` answers 403, "this
action requires authentication", without login, while `trustpub_only` answers, on the crate
`knowledge-architect`, with
`curl -s -o /dev/null -w '%{http_code}' -A 'knowledge-architect release check' '<address>'`. So the
session reads whether a crate requires trusted publishing, and not which publisher it names.

The nearest rival, the session reading the publisher's configuration itself, loses on that answer,
as `rejected@knowledge-architect@session-reads-the-trusted-publisher` records. The other rival, the
session tagging on the owner's confirmation alone, loses to `goal@the-owner-s-word-is-verified`,
since `trustpub_only` is readable without login.

### Every version after a crate's first is published by the release workflow, with a token crates.io issues to its run `##publish-credential`

Each published crate names, on crates.io, a trusted publisher: this repository, the workflow
file release.yml and the environment `release`. The publish job exchanges the run's OpenID Connect
token for a crates.io token through `rust-lang/crates-io-auth-action`. crates.io's documentation of
Trusted Publishing states that the token expires after 30 minutes, and the action revokes it when
the job ends. Each crate also has "Require trusted publishing for all new versions" turned on, under
which crates.io rejects a publish with an API token; the crate's `trustpub_only` field in
`https://crates.io/api/v1/crates/<crate>` re-reads it. So no stored credential can publish a version
of these crates. The nearest rival, an API token held in a repository secret, runs the same job with
a credential that lives until it is revoked or expires, readable by any workflow of the repository
that names the secret. Trusted Publishing covers every publish such a token covers, except the first
version of a crate: crates.io's documentation states that the initial publish requires an API token.
A new crate's first version is therefore a placeholder the owner publishes by hand, per
`design@knowledge-architect@new-crate-placeholder`, and every version after it goes through the
release workflow.

### A new crate's name is taken by a placeholder version, so the release workflow publishes every real version `##new-crate-placeholder`

For a crate that crates.io does not hold yet, the owner publishes by hand, after the merge of the
branch that adds the crate, per `design@knowledge-architect@placeholder-at-the-merge-of-its-crate`,
with an API token, a version 0.0.0 whose library is empty and whose README names the crate's
directory in this repository, made from the template `skill@klarch-release` states, in a directory
outside every repository. The owner then gives the crate its trusted publisher and turns on
"Require trusted publishing for all new versions", per `design@knowledge-architect@publish-credential`,
and the release workflow publishes the crate's real version with every other crate's, in one run the
owner approves, per `design@knowledge-architect@owner-word-mechanism`.

The argument:

- **A real first version that pins an existing crate cannot go before the tag.** A new crate pins
  the crates it depends on at the release's version, per `design@knowledge-architect@version-lockstep`,
  and the new version of an existing crate reaches crates.io only through the release workflow,
  after the tag, per `design@knowledge-architect@publish-credential`. cargo refuses to publish a crate
  that pins a version crates.io does not hold: under cargo 1.98.0, a crate whose manifest holds
  `knowledge-architect-agent-skills = "=0.99.0"`, packaged with `cargo publish --dry-run --no-verify`
  in a directory outside every repository, stops with "failed to select a version for the
  requirement `knowledge-architect-agent-skills = "=0.99.0"`", "candidate versions found which didn't
  match: 0.9.0, 0.8.0, 0.7.0, ...", exit 101, as
  `rejected@knowledge-architect@first-versions-by-hand-before-the-tag` records.
- **A placeholder pins nothing**, so it can go before the tag; once crates.io holds the name, the
  workflow publishes the real version like any other. What it publishes is the template the reviewed
  skill states.
- **The rate limit on new crates is met before the tag.** crates.io limits how many new crates one
  account publishes in a short time with an API token, per
  `path@knowledge-architect@docs/grounding/crates-io-publishing.md`. A placeholder it refuses waits
  for the time the refusal names, while no version of the release is published yet.
- **The lockstep of versions holds.** The reason of `design@knowledge-architect@version-lockstep` is
  that a checker's installed skills are those of its own version; the placeholder holds no checker,
  and every real version is the workspace's.

The rival, the real first versions published by hand between runs of the release workflow, each once
the crates it pins are on crates.io, keeps crates.io free of any version that holds no code, and
costs, at each release that adds a crate pinning an existing one, real versions published outside an
approved run and a stop of the workflow with a re-run for each layer of new crates. The placeholder
over it: the owner ranked real versions published outside an approved run, and a stop of the
workflow with a re-run for each layer of new crates, above a version on crates.io that holds no
code, which no goal ranks. The placeholder is the same step for every later new crate. Lifting
"Require trusted publishing" on an existing crate for one release loses to
`design@knowledge-architect@publish-credential`, under which no stored credential can publish a
version of these crates.

**Relies on:**

- `design@knowledge-architect@version-lockstep`
- `design@knowledge-architect@publish-credential`

### A new crate's placeholder is published at the merge of the branch that adds the crate, and names its development `##placeholder-at-the-merge-of-its-crate`

The placeholder of a new crate is published after the merge of the branch that adds the crate to
main, and its README names the crate's directory there and says that the next release of the project
publishes its first real version. A crate removed from main while its only version is its
placeholder has that crate deleted on crates.io. A release that finds a new crate without its
placeholder publishes it before its tag.

crates.io's usage policy forbids a package that "exists only to reserve a name for a prolonged
period of time (often called "name squatting") without having any genuine functionality, purpose,
or significant development activity on the corresponding repository", per
`path@knowledge-architect@docs/grounding/crates-io-publishing.md`. A placeholder whose README states
its purpose and points to its crate's code on main has a purpose and development activity on its
repository, so it is not such a package; and the README's statement holds by construction, since a
crate on main is published by the next release, per `design@knowledge-architect@version-lockstep`.
A crate removed from main would leave its placeholder with neither, so its crate is deleted, which
crates.io allows while it has one owner, few downloads and no dependents, per the same file. The
merge, not the start of the crate's work, is the moment: the review fixes the crate's name, so no
placeholder is left by a rename, and the README points to a directory main holds. The placeholder
also comes after the review, as `design@knowledge-architect@publish-after-merge` orders what cannot
be undone: crates.io deletes no version alone, and undoes a placeholder only by deleting its crate,
within 72 hours of its publication or while it is barely used, per the same file. It pins nothing,
so it can come before any tag.

The rival, a placeholder published only in the release that publishes the crate's real version,
keeps the placeholder clear of any reading of the policy, and leaves the name open to another
publisher, under crates.io's first-come rule read in the same file, until that release. A
placeholder taken once the crate's work is under way over it: the owner ranked the name left open to
another publisher until that release above a placeholder that rests on a reading of the policy,
which no goal ranks; a README naming the crate's development shows that development under way. The
moment, the merge rather than the start of the crate's work, is the session's ranking, which no goal
ranks.

**Relies on:**

- `design@knowledge-architect@version-lockstep`
- `design@knowledge-architect@publish-after-merge`

### A publish that stopped part-way is completed by re-running the job, which skips a version crates.io already holds `##partial-publish-rerun`

The publish job publishes the crates one at a time, each before the crates that depend on it and
every crate before `cli`, in the order its loop in `path@knowledge-architect@.github/workflows/release.yml`
lists, and skips a crate when crates.io's API already returns the version. A re-run of the failed job runs on the same commit and tag, so it publishes
only what is missing, and a release that stopped part-way completes with no change to the code
and no new tag. The nearest rival, one `cargo publish --workspace`, cannot be re-run that way: its `--help` under the pinned toolchain
lists no option that skips a version crates.io already holds, and `--exclude` names crates, which
a re-run cannot change.
