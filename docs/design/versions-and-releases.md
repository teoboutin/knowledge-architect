# knowledge-architect design: Versions and releases

## Every crate carries one version, including the guidance `subject:version-lockstep`

`[workspace.package] version` is the version of every crate. The executable carries its
own guidance and checks the manifest pin, per `design@check@installed-binary-version-check`.
This lets each project choose when to adopt changed commands and their instructions
together under `design@knowledge-architect@adopter-upgrades`. The gates and mutation libraries
follow the same version so the setup instructions can name one pin for all three.

A project can depend on gates or mutate alone, or install the CLI to use
history without adopting the checker. A standalone library consumer can
skip releases with no relevant changes. A shared version still creates
irrelevant updates for those consumers. It also simplifies adoption for
projects using several tools, where independent versions would require
tracking which combinations have been checked together. Exact internal
pins already propagate some changes to dependent crates.

Keep lockstep releases while we change these interfaces together frequently.
Revisit the tradeoff if independent use grows or stable crates repeatedly
ship unchanged. We have verified that the libraries can run without the
checker. We have no measure of how common that use will become.

The costs accepted:

- a fix to one library alone is released as a version of every crate;
- at each release, crates.io receives a version with identical code of every crate the release did
  not change, which is contrary to good practice toward a shared registry: a registry where every
  publisher did so would hold mostly versions with nothing new. This cost grows as the crates
  stabilize; `git grep -n '^## ' -- 'crates/**/CHANGELOG.md'` takes it again over every version.
  `path@agent-config@release.md` shows, at each release, the crates with no section for the version being
  released; growth of that list is the evidence that reopens this head.

We could version gates and mutate independently. This would spare standalone
consumers unchanged releases but add a compatibility mapping for adopters using
the full toolchain. Gates would still have to account for its Git library pin.
Versioning every crate on its own still gives a new version to
every crate that pins a changed one, and one
version line on which a crate with no entry is left unpublished breaks Cargo's reading of a later
patch: a crate left unpublished at a version whose second number moved jumps that number at its
next patch, which Cargo reads as an incompatible version under 0.x, per
`design@knowledge-architect@zero-x-minor-takes-the-second-number`, so a patch reaches its consumers
as a break, against `design@knowledge-architect@versioning-policy`.

- `relies-on` `design@check@installed-binary-version-check`

## A version's bump is the class of what it changes in a consuming project `subject:versioning-policy`

The table classes what the consumer interface does in a consuming project, as
`design@knowledge-architect@this-repository-s-consumer-interface` lists it: the checks the checker
runs over its tree, its commands, with the printed forms
`design@knowledge-architect@printed-output-internal-unless-named` names, its manifest, the library
API of the crates of the consumer interface and the delivered instructions. A check, a command or an
addition in the table is one of those. A change internal to this repository, such as a test, a gate
or a subcommand of tools/xtask, is outside the table, and so is a change to an internal crate's API
that no consumer meets, and a file a crate ships for reading alone, such as its changelog: each is
at most a patch, since no consuming project meets it, and the version tells a consuming project what moving to it may change in it, as the last
paragraph says.

| bump | when |
| --- | --- |
| patch | guidance changes; a check becomes looser; code changes that change no check and no command |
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
  `testing`'s crate documentation advises against. For projects using an exact
  manifest pin, the command refuses a mismatched checker. Adopters can
  consult the Migration entry under `design@knowledge-architect@changelog-entries`
  before changing that pin.
- **The library API is a surface of its own**: the library at `knowledge_architect::…`, an
  extension's, with every item re-exported there, and the libraries of `gates`, `mutate` and
  `testing`. A breaking change there makes an extension, its tests or a project's maintenance binary
  fail to compile, which is worse than a new finding, so it is major, and never a patch. Which
  changes to the library are breaking is narrowed by `design@knowledge-architect@ne-minimal`.
- **The manifest test.** Under a minor release every manifest that was valid stays valid. Renaming
  a key is major, unless the old spelling stays accepted with a deprecation finding.
- **Size does not make a major.** A major that sometimes means "breaking" and sometimes means
  "large" stops being read as "breaking".
- **A patch can change instructions**, per `design@knowledge-architect@skill-change-is-a-patch`.
- Which change gets an entry in a crate's changelog, and with which category and which class, is
  `design@knowledge-architect@changelog-entries`, and in which crate,
  `design@knowledge-architect@entry-owning-component`.

Which number of the version each class moves under 0.x is
`design@knowledge-architect@zero-x-minor-takes-the-second-number`. A release that changes only
guidance publishes every published crate with identical code. A project can therefore tell from
the version alone whether moving to it may make a check stricter, refuse its layout or its
manifest, or break its extension's build. The Migration entries of every version crossed, a
patch's included, say what else it must change, per `design@knowledge-architect@adopter-upgrades`.

- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`
- `relies-on` `design@check@installed-binary-version-check`
  This limits when an adopter encounters changed findings.

## A guidance change alone is a patch `subject:skill-change-is-a-patch`

The owner ranked a wording change as a patch even when consumers had to refresh installed
copies. Projects choose when to adopt the changed wording by moving
their pin under `design@knowledge-architect@version-lockstep`. A new check or
change to a command takes its own class under `design@knowledge-architect@versioning-policy`.

## Under 0.x, a minor or a major change bumps the second number of the version, and a patch the third `subject:zero-x-minor-takes-the-second-number`

Under 0.x, Cargo has two positions: a requirement "0.3" accepts 0.3.2 and refuses 0.4, as the
passages of the Cargo book quoted in `grounding@check@version-compatibility` say. So while at
0.x, the classes major and minor of `design@knowledge-architect@versioning-policy` both bump
0.MINOR, and patch bumps 0.x.PATCH, and a version stricter than a patch never reaches a project
through a plain `cargo update`. A library break and a stricter check therefore get the same
version number, 0.MINOR; the class still keeps a library break out of a patch.

The nearest rival gives a minor change the third number, which the Cargo book admits: releases
under "0.y.z" "can treat changes in "y" as a major release, and "z" as a minor release", as the
grounding file quotes it. The Rust scaffold pins the dependency exactly. A plain
`cargo update` cannot move that dependency under either numbering.
The numbering matters to what the adopter can infer before moving it. Each numbering gives two classes one
number: this one a minor and a major change, as above, and the rival a patch and a minor change.
The second number over the third: the session ranked a minor change told apart from a patch above
a minor change told apart from a major one, which no goal ranks. The owner reported having taken
the second number as the usual practice, a report that the book's reading puts in question.
Whether to take the book's reading is `issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number`.

- `relies-on` `design@knowledge-architect@versioning-policy`
- `relies-on` `design@create@rust-scaffold`
  The dependency requirement determines what Cargo can update automatically.

## The changelog records what a consumer must plan for: one entry per change of the consumer interface that passes a test `subject:changelog-entries`

An entry of a crate's CHANGELOG.md is written for a consumer planning a move to the version, per
`design@knowledge-architect@adopter-upgrades`. It exists only for a change of the consumer interface, as
`design@knowledge-architect@this-repository-s-consumer-interface` lists it, since a change no
consumer meets tells a consumer nothing to plan for; and it exists when the change passes one of
three tests, and its category names that test:

- **Migration**: one entry per thing a consumer must change in its own files, saying what.
  A required edit to a project’s own files is one. An entry that adds a required document or
  home says it holds for every project the consumer's tests build, mock projects included: a
  consumer whose extension tests the checker over its own fixture projects otherwise meets the
  change as failing tests. A check made looser is an entry, a patch, naming the check that
  reports less: a consumer whose tests pin findings of `check`'s own checks must change them.
  When a new rule can invalidate existing records, say which records need
  examination and what to check, including when the whole goal collection needs
  review. This lets a project schedule the review
  when moving its pin. Default Component criteria apply prospectively. Write the name
  in words per `design@knowledge-architect@changelogs-hold-no-citation`.
  A change to where a consumer finds the entries it must act on is an entry, in the changelogs
  that `design@knowledge-architect@entry-owning-component` names for it.
- **New features**: something a consumer can start using, in one line; the documentation carries
  the detail.
- **Workflow**: a change to the delivered instructions that a person watching agent sessions would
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
last release, an activity, a section, a check or a command, edits the entry that announces that addition
and writes none of its own.

- `relies-on` `design@knowledge-architect@versioning-policy`
- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`

## A changelog entry goes to every crate whose interface a consumer meets the change through, wherever its code lands `subject:entry-owning-component`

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
must act on is met through the changelog or changelogs that the consumer's shared guidance reads,
since a consumer whose shared guidance predates the change reads those alone, so its entry is written
there. Changes of delivered guidance go to `methodology`, whose library is internal
but whose guidance agents act on. Thus `[changelog.category-components]` in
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

- `relies-on` `design@knowledge-architect@changelog-per-published-crate`
- `relies-on` `design@query@changelog-selects-by-repository`
- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`

## A changelog section's content is fixed at its release `subject:changelog-section-fixed-at-release`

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
question on this head or on that check, for design guidance.

- `relies-on` `design@knowledge-architect@changelog-per-published-crate`

## No changelog holds a reference: each crate's changelog is read at the citation-free level `all`, where no span resolves `subject:changelogs-hold-no-citation`

Each crate's CHANGELOG.md is in the walk, since this repository keeps its changelogs in the
changelog model that `[changelog]` declares in knowledge-architect.toml, and a changelog that a
`[walk]` row keeps out stops every writer of the assembled file, per
`design@model@assembled-file-not-overwritten`. It is matched by a glob of the level `all` of
`[walk.citation-free]` in knowledge-architect.toml, under which a span shaped as a reference is a
finding whether or not it resolves, and no span resolves, per `design@check@citation-free-paths`. A
span that names something of the project is written in words, or as a placeholder in angle brackets
where it illustrates the grammar, never with its backticks removed, per
`design@knowledge@plain-text-is-no-repair`. The assembled file at the root is a generated file,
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
of a changelog owes a reference. The nearest rival, the changelog read by every check, each finding
in a released section ruled by the owner case by case, reports a renamed or deleted entry that a
span of `Next release` names, and loses on that outward reading, where a span shaped as a reference
is read as a name or as a syntax example. Revisit checking unreleased entries if stale pointers repeatedly
survive release review.

A release note can still name an entry that was renamed or removed.
The checker cannot follow a name in ordinary prose. When reviewing
each entry under `design@knowledge-architect@changelog-reviewed-at-the-release`,
verify that readers can still identify what it describes.

- `relies-on` `design@check@citation-free-paths`
- `relies-on` `design@knowledge-architect@changelog-section-fixed-at-release`
- `relies-on` `design@model@assembled-file-not-overwritten`

## The branch that makes a change writes its changelog entries `subject:the-branch-writes-its-changelog-entries`

The branch that makes a change writes its entries, in the `Next release` section of the changelog
of each crate that `design@knowledge-architect@entry-owning-component` names; the assembled file
follows, written by `cargo klarch check --fix`. It writes them because its author
knows what changed and in which class at that moment; rebuilt at the release from commit messages,
an entry is lost when nothing asks for it, as one change to a shipped skill after 0.1.0 was.

## The changelog entries are reviewed once, at the release, rather than at every merge `subject:changelog-reviewed-at-the-release`

The entries are reviewed once, at the release, for what no check asserts: whether a change owes an
entry, by the tests of `design@knowledge-architect@changelog-entries`; its category and its class;
its crate, by `design@knowledge-architect@entry-owning-component`; and the truth of what it says the
checker reports, refuses or accepts. The shape of each changelog, its sections, the grammar of its
entries, its preamble, the bump of each version and its spans, is checked at every run, per
`design@check@changelog-opt-in` and `design@knowledge-architect@changelogs-hold-no-citation`. The
entries are reviewed at the release rather than at every merge, because a release branch can repair
any gap before anything is published. The release review is where every entry is read against the
range, and no other axis reads an entry's claims about the checker's behaviour.

## A project moving its pin reads the changelogs of its dependencies in the sources cargo fetched, through `klarch changelog` `subject:changelog-the-pin-reads`

The pin move, setup guidance, fetches the new version, then runs
`cargo klarch changelog knowledge-architect --from <old pin>`, which reads the CHANGELOG.md of every
crate of the checker's project the consumer depends on, in the registry sources cargo unpacked, and
prints their entries for the versions crossed in the assembled layout, each version's Migration
entries under one heading. Which crates it reads, which versions it prints and how it runs Cargo
are `query`'s, from `design@query@changelog-selects-by-repository`. People read the assembled file
at its path in the repository, which each crate's preamble names in words, per
`design@check@category-order-in-preamble`, and links only by a URL the manifest declares, per
`design@check@category-order-in-preamble`.

The constraint derives from `design@knowledge-architect@adopter-upgrades`: each target project moves to a
new version when it chooses, and the Migration entries of every version crossed say what it must
change. With one changelog per crate, per
`design@knowledge-architect@changelog-per-published-crate`, those entries are spread over one file
per crate, each with a section per version. Reading by hand can silently
miss an entry. Collect them with the binary
the project pins, which links the changelog model. Once cargo has fetched the new version, the
registry sources hold every crate of the consumer's graph at the version it pins, so the reading
needs no host but the one cargo fetched from.

The nearest rival reads the assembled file in the checker's repository, on GitHub. Two facts defeat
it: a sandboxed session may reach the registry and no other host; and a GitHub address needs the
crate's `repository` and a tag scheme, where a path in the registry sources needs neither.

- `relies-on` `design@knowledge-architect@changelog-per-published-crate`

## The project stays at 0.x until the owner asks to leave it `subject:stays-at-zero-x`

Breaking changes are allowed, and expected, while the shape of the tool and of its workflow
converges. The project leaves 0.x when the owner asks for it, and on nothing else: no open issue,
plan document or other pending work gates the move. Whether the tool and its workflow have
converged is a weighing, and the weighing is the owner's, per
`goal@owner-direction-and-authority`.

## When should an upgrade preserve an earlier way of working? `subject:capability-cost-before-migration`

A consumer may have to update every reference in a project yet
keep using the same capability. A change to a default can leave
every file intact while removing a use the project depends on.
Identify what a consumer could no longer do and why it matters.
Account separately for the files and references an adopter must
change when moving the pin.

A possible break in a later version gives no reason by itself to keep a
worse design today. Documentation effort can affect scheduling. Keep
the opportunity visible when deferring a better solution. The owner
reserved the priority for stable releases until the project approaches
stability. See `issue@knowledge-architect@migration-cost-at-stability`.

### Justify compatibility and migration machinery by the problem it solves `principle:migration-by-hand`

The owner has repeatedly observed agents treating backward compatibility
as a requirement even when the project made no such commitment. When a
break is accepted, the same concern can reappear as an expectation that
we supply an automatic migration for every case.

An adopter pays for a repair when upgrading. We maintain each additional
reader, fallback and conversion path across subsequent changes. Their
interactions can make failures harder to anticipate and diagnose. When
ordinary reads must distinguish successive formats, even projects that
have upgraded can pay in performance and reliability.

A fallback can also hide that nobody moved. Our mock projects kept a block
in AGENTS.md that no release ever had, because the checker still accepted it.
Their tests passed on a layout that new projects do not get. When you keep
support for an old form, move the ordinary test projects to the new one first
and test the old one apart. The same mocks had also kept the old record
format. When we removed the setting, 233 of the 491 tests of their crate failed.
Ask of any such setting which test project runs without it.

#### What do adopters depend on?

Compare the proposal with the last release and any earlier versions
we still support. Check actual deployments and commitments, including
any made before release. A format introduced and replaced on a branch
may never have reached an adopter. Writing upgrade instructions from
the last development change alone could also miss the format adopters
still use.

#### Is compatibility worth maintaining?

Identify what someone would lose and estimate the work of adapting
a real project. Compare that with the recurring cost of supporting
both behaviours. During experimental 0.x releases the owner accepts
breaking changes and ranks the loss of a useful capability first
among costs. Measure and name the work of migrating, but rank it last.
Revisit that ranking as stability approaches.

#### Would an accepted break justify a converter?

Expect an adopting project's agents to handle ordinary repairs. Describe
the changes in the release notes. Where an old form could silently hide
knowledge, misdirect a reference or make exploration unreliable, give
the contributor a finding that locates the problem and explains the
repair. Leave lesser editorial improvements for the next visit.

Our records combine checked structure with prose. A converter can produce
a valid record while losing the very distinction the author meant to
preserve. For example, replacing a link to a particular heading with a
citation to the whole area can pass every reference check. Reporting a
successful migration can then discourage anyone from looking for the loss.

Reserve automation for a substantial gain. Name what the transformation
can preserve and how to verify it. A repetitive file move can justify
comparing subject bodies and incoming references before and after the
move. When preserving the intended destination requires interpreting
the surrounding argument, point the adopting contributor to the original
passage and leave that choice to them. State what remains to be examined.

## A version of the project's code is published from main, after its merge, on the owner's word `subject:publish-after-merge`

A merge to main publishes nothing, and any number of merges land between two releases. A release
is a branch like any other: reviewed, and merged once CI passes on its head. Then the version's tag
is pushed on main's head, and the tag starts the release workflow,
`path@knowledge-architect@.github/workflows/release.yml`, whose job `verify` checks that the tag
names a commit on main and the version every crate carries, and whose job `gates` runs the gates on
the three systems at the commit the tag names, per `design@knowledge-architect@release-platform-check`.
Before the tag is pushed, main's tree
is compared with the reviewed head's: the owner's word is given on a run of a tag, per
`design@knowledge-architect@owner-word-mechanism`, so that comparison is what ties the tag to the
tree the review judged. The owner gives a word because a publish is an irreversible commitment,
which `goal@owner-direction-and-authority` keeps in the owner's control. The word is given after
the review and the merge because the order follows what can be undone. A mistake on
main is repaired by a later commit, and a tag that no version follows is deleted, while a version
published on crates.io can be yanked and never deleted, so the irreversible step comes last, after
review and CI have judged exactly what it publishes. The cost: main states the new version from the
merge until the publish, and a declined approval or a failed publish leaves that statement false
until a repair lands. A new crate's placeholder holds none of the project's code, and its moment is
`design@knowledge-architect@placeholder-at-the-merge-of-its-crate`. The procedure is
`path@agent-config@release.md`.

- `relies-on` `design@knowledge-architect@owner-word-mechanism`

## A release publishes only after the gates passed on the three systems at the commit its tag names `subject:release-platform-check`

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

`path@agent-config@release.md` also has a run on the release branch before the merge, which finds a failure
while it is cheap to repair. It cannot replace this one. A step that looks for a successful run on the three
systems before the tag can be skipped, and finds no run on main's commit unless it starts one, or
a run of `design@knowledge-architect@weekly-cache-fill-on-main` happened to start at that commit. The
cost is one run on the three systems per release before the approval, longer while no macOS runner
is free.

- `relies-on` `design@knowledge-architect@rebase-merge-alone`

## The owner's word to publish through the release workflow is the approval of its deployment `subject:owner-word-mechanism`

The publish job of the release workflow runs in the GitHub environment `release`, whose required
reviewer is the owner, and waits for the owner's approval of its deployment. That approval is the
owner's word to publish, per `goal@owner-direction-and-authority`. The trusted publisher of
each crate names that environment, per `design@knowledge-architect@publish-credential`, so a run
outside it gets no token, and the environment admits only runs of a tag `v*`;
`gh api repos/teoboutin/knowledge-architect/environments/release` and its
`deployment-branch-policies` re-read both settings. The nearest rival,
the word given in the conversation and the publish then run by the agent with a token in its
shell, leaves no record of the word outside the transcript, and leaves the agent holding a
credential that publishes; the approval is recorded by GitHub against the run of one tag.

The approval is a separate act with its own record, not a barrier against an agent: an agent whose
`gh` holds the owner's token with the `repo` scope can approve a pending deployment through the API.
That the approval is the owner's alone is an instruction of `path@agent-config@release.md`.

- `relies-on` `design@knowledge-architect@publish-credential`
- `relies-on` `assumption@cooperative-participants`

## A release's tag is created, pushed and deleted on origin by the owner, or by the session where the owner asks it to, and each push read back on origin by the session `subject:owner-pushes-the-release-tag`

At the tag of a release, `path@agent-config@release.md` has the session run `git pull --ff-only` in the main
checkout, which holds main, since git refuses to check out main in a feature worktree while the main
checkout holds it, and the comparison of main's tree with the reviewed head's, per
`design@knowledge-architect@publish-after-merge`, and has the owner run the creation of the
annotated tag `v<version>` and its push to origin, which starts the release workflow, or run them
itself where the owner asks it to in the conversation. A pushed tag that is deleted, after a failed
`verify` job, a declined approval or a run that uploaded nothing, is deleted on origin
the same way, `git push origin :refs/tags/v<version>`. Once a push has run, the session reads
`git ls-remote origin refs/tags/v<version>` before it goes on: the tag must
be listed after its push, and absent after its deletion, and the session deletes the local tag,
`git tag -d v<version>`, only once it is absent. In the recorded trial the command exited
successfully for both `v0.10.0` (one matching line) and `v99.99.99`
(no matching line). Check the listing after a successful query. A failed
lookup leaves the remote state unknown. The listing establishes whether
the remote advertises the tag. Publication still needs approval of the deployment,
per `design@knowledge-architect@owner-word-mechanism`.

It stands on a behaviour of the harness: **its auto mode refused the tag push to the session**, in
the release of 0.10.0, by the retrospective report of that release, which the message of the commit
"[agent-config] The release's tag push and its deletion are the owner's, its changelog axis is
split at judgement, and its dry-run warnings are counted by name" carries out. It was seen once and
is not reproduced here. The push refused was one the release procedure gave the session as its own step, and
that report does not say that the owner had asked for it. In the release of 0.11.0 the owner asked
the session to create and push the tag, and the push ran with no refusal, by the retrospective
report of that release, which the analysis the commit "[intake] The analyses of seventy-nine
received retrospective files, nineteen outcomes for the owner" adds quotes. Whether the auto mode
weighs the owner's request, or the two pushes differ by some other condition, is not established: the
session assumes the request is the difference. A refusal of a push the owner asks for costs one
refused command, after which the owner runs it as before, and nothing else argues for refusing that
request: the push is no word to publish, and `design@knowledge-architect@owner-reservations` reserves no push to the owner.
The session runs no push the owner did not ask for, the one kind seen refused. The refusal came
before `git tag` ran, by the report of 0.10.0, so which of the creation and the push the harness
refuses alone is not established, and the two stay together, with the owner or with the session the
owner asks. The deletion pushes the same ref, and its refusal is assumed from the push's, not seen.

The read-back follows every push, the session's own included, so the step after the push reads
one fact, what origin lists, whoever ran the push, and the release procedure states one procedure where it would
otherwise state two. After the session's own push the read costs one command, and confirms what the
push's exit code already says.

The nearest rival, the session creating, pushing and deleting the tag unasked, loses on that
refusal. The other rival,
a permission rule of the project's settings under which the session pushes and deletes the tag,
spares the owner the two commands only at a release that adds no crate, since
`design@knowledge-architect@owner-confirms-the-trusted-publisher` brings the owner to the step
whenever a crate is new, and whether such a rule lifts the auto mode's refusal is not established.
The push can be undone, a tag deleted before the deployment is approved, so `design@knowledge-architect@owner-reservations`,
under which the owner decides every action that cannot be undone, does not rank the two. The owner's
push over the permission rule: the session ranked a rule whose effect on the auto mode's refusal is
not established above the owner's two commands at a release that adds no crate, which no goal
ranks.

- `relies-on` `design@knowledge-architect@owner-word-mechanism`

## Who can establish a new crate’s publisher configuration and enforcement policy? `subject:owner-confirms-the-trusted-publisher`

Before tagging a release, `path@agent-config@release.md` asks for two
checks on each new crate. Either can reveal a problem the other misses.

| Question | Evidence used for the release |
| --- | --- |
| Which publisher is configured? | The owner confirms the repository, workflow and environment in the crate's settings. |
| Does the crate require trusted publishing? | The session checks that `trustpub_only` is true in the crate response at `https://crates.io/api/v1/crates/<crate>`. |

A true flag alone leaves the identity of the publisher open. Conversely,
confirming the expected configuration alone leaves open whether the
crate requires that publication mechanism.

The investigation behind this procedure received HTTP 403 with
“this action requires authentication” from
`https://crates.io/api/v1/trusted_publishing/github_configs?crate=<crate>`
without login. The public crate response exposed the enforcement field
for `knowledge-architect`. This explains why the procedure relies on
the owner's access for the configuration.

## Every version after a crate's first is published by the release workflow, with a token crates.io issues to its run `subject:publish-credential`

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

## A new crate's name is taken by a placeholder version, so the release workflow publishes every real version `subject:new-crate-placeholder`

For a crate that crates.io does not hold yet, the owner publishes by hand, after the merge of the
branch that adds the crate, per `design@knowledge-architect@placeholder-at-the-merge-of-its-crate`,
with an API token, a version 0.0.0 whose library is empty and whose README names the crate's
directory in this repository, made from the template `path@agent-config@release.md` states, in a directory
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
  match: 0.9.0, 0.8.0, 0.7.0, ...", exit 101.
- **A placeholder pins nothing**, so it can go before the tag; once crates.io holds the name, the
  workflow publishes the real version like any other. What it publishes is the template the reviewed
  release procedure states.
- **The rate limit on new crates is met before the tag.** crates.io limits how many new crates one
  account publishes in a short time with an API token, per
  `grounding@knowledge-architect@publish-limits`. A placeholder it refuses waits
  for the time the refusal names, while no version of the release is published yet.
- **The lockstep of versions holds.** The reason of `design@knowledge-architect@version-lockstep` is
  that a checker's delivered instructions are those of its own version; the placeholder holds no checker,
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

- `relies-on` `design@knowledge-architect@version-lockstep`
- `relies-on` `design@knowledge-architect@publish-credential`

## A new crate's placeholder is published at the merge of the branch that adds the crate, and names its development `subject:placeholder-at-the-merge-of-its-crate`

The placeholder of a new crate is published after the merge of the branch that adds the crate to
main, and its README names the crate's directory there and says that the next release of the project
publishes its first real version. A crate removed from main while its only version is its
placeholder has that crate deleted on crates.io. A release that finds a new crate without its
placeholder publishes it before its tag.

crates.io's usage policy forbids a package that "exists only to reserve a name for a prolonged
period of time (often called "name squatting") without having any genuine functionality, purpose,
or significant development activity on the corresponding repository", per
`grounding@knowledge-architect@name-policy`. A placeholder whose README states
its purpose and points to its crate's code on main has a purpose and development activity on its
repository, so it is not such a package; and the README's statement holds by construction, since a
crate on main is published by the next release, per `design@knowledge-architect@version-lockstep`.
A crate removed from main would leave its placeholder with neither, so its crate is deleted, which
crates.io allows while it has one owner, few downloads and no dependents, per
`grounding@knowledge-architect@crate-removal`. The
merge, not the start of the crate's work, is the moment: the review fixes the crate's name, so no
placeholder is left by a rename, and the README points to a directory main holds. The placeholder
also comes after the review, as `design@knowledge-architect@publish-after-merge` orders what cannot
be undone: crates.io deletes no version alone, and undoes a placeholder only by deleting its crate,
under the conditions in `grounding@knowledge-architect@crate-removal`. It pins nothing,
so it can come before any tag.

The rival, a placeholder published only in the release that publishes the crate's real version,
keeps the placeholder clear of any reading of the policy, and leaves the name open to another
publisher, under crates.io's first-come rule in `grounding@knowledge-architect@name-policy`, until that release. A
placeholder taken once the crate's work is under way over it: the owner ranked the name left open to
another publisher until that release above a placeholder that rests on a reading of the policy,
which no goal ranks; a README naming the crate's development shows that development under way. The
moment, the merge rather than the start of the crate's work, is the session's ranking, which no goal
ranks.

- `relies-on` `design@knowledge-architect@version-lockstep`
- `relies-on` `design@knowledge-architect@publish-after-merge`

## A publish that stopped part-way is completed by re-running the job, which skips a version crates.io already holds `subject:partial-publish-rerun`

The publish job publishes the crates one at a time, each before the crates that depend on it and
every crate before `cli`, in the order its loop in `path@knowledge-architect@.github/workflows/release.yml`
lists, and skips a crate when crates.io's API already returns the version. A re-run of the failed job runs on the same commit and tag, so it publishes
only what is missing, and a release that stopped part-way completes with no change to the code
and no new tag. The nearest rival, one `cargo publish --workspace`, cannot be re-run that way: its `--help` under the pinned toolchain
lists no option that skips a version crates.io already holds, and `--exclude` names crates, which
a re-run cannot change.

## Let adopters choose when to move their pin `subject:adopter-upgrades`

Publish identifiable versions and describe required adaptations in
Migration entries. An adopter can then coordinate the command, guidance
and record changes in one upgrade instead of tracking development commits.
Check release platforms at the published revision. An intermediate branch
passing its merge checks has a narrower guarantee.
