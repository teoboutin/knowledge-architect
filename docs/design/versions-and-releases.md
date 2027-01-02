# Versions and releases

Other projects pin an exact version of our tools and move to a newer one when they
choose. These subjects explain what a version number tells them, what a changelog owes them and how
a version gets published. The steps of a release are in `path@agent-config@release.md`.

## Why do all our crates share one version? `subject:version-lockstep`

A project that uses the checker, the gates and the mutation tool writes one number for all of
them. The methods it receives come with the checker, so it never follows instructions for another version than
its commands. The owner called this "critical" when the first release was planned.

### What it costs

A fix to one library releases every crate. crates.io then receives versions in which nothing
changed. The owner's worry was "flooding crates.io", since a registry where everyone did
this would mostly hold empty versions. They also expect the crates to stabilise, which makes
it worse. Someone who uses only one tool gets updates that do not concern them, and the owner expects
such uses of `mutate` and `history`.

In December 2026 the owner kept the shared version because they saw no "strong signal" for a change. That
is weaker than a preference for it. We found no other way that is clearly better.

| Alternative | What it would bring back |
| --- | --- |
| A version for each crate | Someone has to know which versions work together. A crate that pins a changed one needs a new version anyway. |
| Only `gates` and `mutate` on their own | The same question for projects that use all three |
| Leave an unchanged crate unpublished | Its next patch would skip a second number, and Cargo reads that as a break |

### What would reopen it

At each release `path@agent-config@release.md` lists the crates in which nothing changed. There was
one at 0.11.0, and at 0.12.0 two that were new. If the same crates keep appearing there, or people begin to use one
alone, look at this again. A project still writes the number once for each crate, and `check` reports one that was
forgotten, per `design@check@library-versions-compared`.

- `relies-on` `design@check@installed-binary-version-check`

## Which number does a change move? `subject:versioning-policy`

Before moving a pin, a project wants to know whether anything it has could stop working. The
number should answer that.

| Class | The change | Number under 0.x |
| --- | --- | --- |
| Patch | New wording of the methods. A check that reports less. Code that changes neither a check nor a command. | Third |
| Minor | A new or stricter check, even if a project has to change its documents to pass. Additions that leave everything else alone. | Second |
| Major | A command, a manifest or a use of the library that worked and stops working. A document that every project must now have. | Second |

It covers what a project can meet, as
`design@knowledge-architect@this-repository-s-consumer-interface` lists it. A change that nobody
outside can meet is at most a patch.

### Choices that surprised someone

- **A stricter check is minor, although it can demand work.** Any stricter check can. If that made it
  major, nothing would be left in the minor row.
- **A looser check is a patch.** In the owner's words it "cannot give rise to a failure in a project
  who bumps the version". A project whose own tests expect the old finding is the exception, and a
  Migration entry tells it.
- **Changed instructions are a patch.** They reach a project only when it moves its pin.
- **A large release is not major for its size.** The word would stop meaning "this can break".
- **A renamed manifest key is major**, unless the old one is still accepted.

### Why minor and major both move the second number

Cargo treats `0.3.2` as compatible with `0.3.1`, and `0.4.0` as incompatible. With the second
number for minor changes, a stricter check never arrives by `cargo update`. The cost is that a project cannot
tell a minor from a major release without reading the changelog.

This rests on less than it seems. The owner chose it believing it was the usual practice. The Cargo book also
allows the third number. New projects pin us exactly, per `design@cli@rust-scaffold`, so `cargo update` cannot move
them in either case. The owner
kept it for now and asked for a discussion, which
`issue@knowledge-architect@a-minor-change-under-zero-x-may-take-the-patch-number` prepares.

### We leave 0.x when the owner says so

While the tools are finding their shape, breaking changes are expected. No list of issues has to be finished
first. There was one once, and the owner dropped it.

- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`
- `relies-on` `design@cli@rust-scaffold`

## What do we write in a changelog, and for whom? `subject:changelog-entries`

Of the seven commits after 0.1.0 that touched what we ship, one had changed the instructions, and nothing
told the projects that used them. Since then a branch writes its own entries, while the author
still knows what changed.

Two readers use them. An agent that moves a pin needs to know what to change. An owner decides
from them "whether to bump and when". The second reader never opens our code.

### Which changes deserve an entry?

| Category | Write one when |
| --- | --- |
| Migration | A project has to change something of its own, or check something it wrote. Say what. |
| New features | A project can start using something. One line is enough. The documentation has the rest. |
| Workflow | Someone who watches agents work would see them act differently. New wording alone does not count. |

A change without an entry is at most a patch, so the highest class among the entries gives the version.
Describe what differs from the last release. Something added and removed since then
needs no entry, and a change to something new belongs in the entry that announces it.

For a Migration entry, imagine someone following it to the letter. An entry of 0.8.0 broke about a
dozen passages of a project that did. If a new rule can make old records wrong, say which records to look at. A new
required document also concerns the test projects that an extension keeps. If the change is about where to find these
very entries, announce it where people look today.

### In which crate?

Write it where the project meets the change, wherever our code for it is.

| The project meets | The changelog of |
| --- | --- |
| A finding, a command, an option, a manifest key, or the library as `knowledge_architect::…` | `cli` |
| The gates runner, the mutation tool or the test library | `gates`, `mutate` or `testing` |
| The methods agents read | `methodology` |

A change that no project can meet goes to no changelog. It would be easier for us to use the crate whose files changed. A reader would then have to know
that some findings come from `model`. If a change is met in two crates, write it in both. See
`design@knowledge-architect@package-include-whitelist`.

Name things in words, since a changelog holds no citation of our record. See
`design@knowledge-architect@changelog-section-fixed-at-release`.

### Who finds the mistakes?

`check` judges the form and compares the version with the classes. It cannot tell that an entry is
missing or untrue. Independent readers look for that once, before each release, with
`path@agent-config@changelog.md`. They earn it. At 0.10.0 they found three missing entries and five other
faults, and at 0.12.0 nine wrong ones, six of them false. We do it at the release because everything can still be repaired
there, and the entries of several branches can be read together.

- `relies-on` `design@knowledge-architect@versioning-policy`
- `relies-on` `design@knowledge-architect@this-repository-s-consumer-interface`
- `relies-on` `design@knowledge-architect@package-include-whitelist`

## What may still change in a changelog after a release? `subject:changelog-section-fixed-at-release`

A project reads the changelog inside the package it downloaded. That copy cannot be replaced. If
we corrected a released section here, the two would say different things about one version, and
the project would never see the correction.

### Keep what it says, arrange it as you like

Under `Next release` everything may change. In a released section the content stays, and the form may
change. Moving an entry to another crate's file or changing a heading is fine. If the bump check
objects to a released section, no edit there can repair it. Look at the check instead.

Nothing compares a released section with its tag. The owner expects a reviewer to notice, as
`design@knowledge-architect@no-history-beyond-the-branch` explains.

### Name things in words, without citations

The owner's reason is that a changelog "is public facing documentation". Its readers cannot open an
entry of our record. A citation would also go stale in a section that must not change. So
the changelogs are declared free of citations in knowledge-architect.toml, and `check` reports one
wherever it stands. See `design@check@citation-free-paths`.

The price is that nothing notices when an entry under `Next release` names something renamed since. The readers
before a release look for that. If a website ever shows the changelogs together with the record, reconsider.

- `relies-on` `design@check@citation-free-paths`

## How does a project move to a newer version? `subject:adopter-upgrades`

Projects pin an exact version and move when it suits them. Of the owner's own projects in December 2026,
one used 0.8.0, one 0.11.0 and one 0.12.0. So an upgrade often crosses several versions, and the project changes its commands,
its handbook and its documents together.

### Compare instructions as well as versions

The migration entries say what stops working. A rule of the project's own can also work against a method that changed, and nothing
refuses that. The Setup method asks for a comparison at each upgrade, `design@methodology@setup-starts-from-the-project`.

### Read every entry between the two versions

The entries are spread over one file per crate and one section per version. Reading them by hand,
it is easy to miss one. `cargo klarch changelog knowledge-architect --from <old pin>` collects them
from the packages Cargo has already downloaded, as `design@query@changelog-selects-by-repository`
describes. It needs no other host, which helps an agent in a sandbox. The owner saw that as a side benefit.
People who browse can read CHANGELOG.md at the root of the repository.

### An extension can stand in the way

The command is part of the project's own binary, which has to compile against the new version first. One
project moving to 0.12.0 had an extension that no longer compiled. The entry that explained the repair was in the changelog it could not
print, and the agent read the downloaded files instead. A `klarch` installed on the machine at the new version could have printed it, which
nobody has tried in that situation.

The binary that 0.12 scaffolded does not compile against 0.13 either, since functions it calls are gone. A change like that belongs with the
step that moves the pin, and its entry says where to find the changelog file without the tool.

### A retired setting must not hide the changelog

A manifest that the new version cannot read has the same effect. The command stops before it prints the entry that explains the
change. While we prepared 0.13.0, `[history] base` and `search-whole-for` did this. A reader found it before the release. When you retire a setting, keep reading it and
let `check` report it with its repair. Every other command then still runs.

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

### Justify compatibility and migration machinery by the problem it solves `principle:compatibility-and-converters-need-a-reason`

Agents tend to treat backward compatibility as a requirement even when the project made no such commitment. When a
break is accepted, the same concern can reappear as an expectation that
we supply an automatic migration for every case.

An adopter pays for a repair when upgrading. We maintain each additional
reader, fallback and conversion path across subsequent changes. Their
interactions can make failures harder to anticipate and diagnose. When
ordinary reads must distinguish successive formats, even projects that
have upgraded can pay in performance and reliability.

A fallback can also hide that nobody moved. When you keep
support for an old form, move the ordinary test projects to the new one first
and test the old one apart. Ask of any such setting which test project runs without it.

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

### Is a migration a recurring task?

Each project converts its records to a given form once. So this is no recurring task in the sense of
`goal@automate-recurring-tasks`. What does recur at each upgrade is comparing the instructions, which takes a reader, and reading the changelog, which says how to migrate, and
`klarch changelog` serves that.

### Where our own fallbacks hid that nobody had moved

Our mock projects kept a block in AGENTS.md that no release ever had, because the checker still accepted it. Their tests passed on a layout that new projects do not get.
The same mocks had also kept the old record format. When we removed the setting, 233 of the 491 tests of their crate failed.

That agents treat compatibility as a requirement is what the owner has repeatedly observed.

## How does a version get published, and what can still be undone? `subject:publish-after-merge`

A commit on main can be repaired by another commit. A version on crates.io can be marked as bad and
never replaced. The owner pointed this out when we planned to publish from a branch, so
the step that cannot be undone comes last.

### Each step can be stopped until the upload

| Step | Who | If it is wrong |
| --- | --- | --- |
| Merge the release branch | The session, after review | Another commit |
| Push the tag `v<version>` | The owner, or the session when the owner asks | Delete the tag |
| Check the tag, and run the gates on Linux and Windows, which must pass, and on macOS | GitHub | Repair, and tag again. If the failure is random and not new, the owner can have the jobs run again. |
| Approve the environment `release` | The owner | Decline |
| Upload each crate | GitHub | Too late |

A merge publishes nothing, and any number of them can wait for a release. When to release is for the
owner to say. "A release happens only on my initiative and approval anyway." Nothing in the
project makes one due.

Before tagging, compare the files on main with those of the reviewed branch. The merge gave them new
commits, so only the files show that they are the same.

### The approval is the owner's word

GitHub asks the owner to approve each run and keeps a record of it. With a word in the conversation
and a token in the agent's shell instead, the agent could publish at any time.

It is no barrier. A session usually holds the owner's login, and that login can approve. What protects us is
that agents here cooperate, as `assumption@cooperative-participants` says, and the instruction never
to approve. The owner knows this and wanted no warning recorded about it.

### No stored secret can publish

Each crate accepts new versions only from this repository, this workflow and this environment. GitHub proves which run is
asking and crates.io gives it a token for that run. The environment admits only runs of a tag `v*`, which
`gh api repos/teoboutin/knowledge-architect/environments/release/deployment-branch-policies` shows. A token kept in the repository would work too and could be used by any
workflow until someone withdrew it. See
`grounding@knowledge-architect@trusted-publishing`.

### Who pushes the tag

The procedure first gave this step to the session. At 0.10.0 the harness refused to let it push the tag, which
the owner had not asked for. At 0.11.0 and 0.12.0 the owner asked, and it worked. We do not know whether the
request made the difference. So the owner pushes the tag or asks for it. Afterwards look for the
tag on GitHub with `git ls-remote`, which exits 0 even when it finds none.

### If the upload stops halfway

The workflow uploads the crates one by one, each after those it needs, and skips one that crates.io
already has. Starting the failed job again then uploads the rest. `cargo publish --workspace` offers no
way to skip. None of our six releases by this workflow stopped, so this has never been used. A test in
`path@xtask@tests/workflows.rs` compares the list and its order with the workspace. A crate missing
from it was a likely way to stop halfway.

- `relies-on` `design@knowledge-architect@blocking-jobs`
- `relies-on` `assumption@cooperative-participants`
- `relies-on` `grounding@knowledge-architect@trusted-publishing`

## How does a crate get its name on crates.io, and how does it leave? `subject:new-crate-placeholder`

The workflow above cannot publish a crate that crates.io has never seen. The first version needs an
ordinary token. We met this at 0.10.0, with eight new crates.

### An empty first version, by hand

A new crate needs the new version of others, which only the workflow can upload. So its real first version
could be published by hand only in the middle of a release, and the workflow would stop and start
for each layer of new crates. Instead the owner publishes an empty version 0.0.0, which needs nothing. They then give the crate its
publisher and turn on the setting that refuses tokens. From then on it is like the others. This
is the same step for every later crate, and it also meets the limit on new crates
(`grounding@knowledge-architect@publish-limits`) before a release rather than during one.

The owner has a script for it outside this repository. `path@agent-config@release.md` gives the commands for doing it without.

### Publish it once the crate is on main

Its name is then settled and its README can point to real code. crates.io forbids a package that exists only to
reserve a name "for a prolonged period of time" and has no purpose or development behind it. A placeholder
whose README states its purpose is allowed. We once read the policy more strictly than it is written, and the owner corrected
it from the full sentence, which `grounding@knowledge-architect@crates-io-policy-on-reserving-a-name` quotes. Waiting
for the release would leave the name open to anyone meanwhile. A release that finds the
placeholder missing needs it before the tag.

The README of a placeholder says that the next release will publish the crate. That can turn out false.
Seven crates came and went between 17 and 23 December 2026 without a release. Their placeholders are still there. See
`issue@knowledge-architect@retired-crates-remain-on-crates-io`.

### Check the publisher and the setting

They are two questions. The public page of a crate shows whether tokens are refused, and the session reads it. Which workflow
may publish is visible only to the owner, so ask them. If either is wrong, the release stops at that crate.

### When a crate goes away

If crates.io has only its placeholder, the owner deletes it there. crates.io allows that while a crate is new or
little used (`grounding@knowledge-architect@crate-removal`).

A crate with real versions stays there. We publish nothing more under its name, and this page keeps the knowledge that it
was ours. Move its changelog entries to the crate that took its code, so that a project crossing those versions still finds them.

| Crate | Last version | Where its code went |
| --- | --- | --- |
| `knowledge-architect-agent-skills` | 0.12.0 | `methodology`, which assembles the handbook that replaced the skills |
| `knowledge-architect-create` | 0.12.0 | `cli`, in December 2026. Nothing else had used it. |

One last version pointing elsewhere would help a stranger who finds the old page. It would mean releasing a crate that is
no longer in the workspace, so we leave the pages as they are.

- `relies-on` `grounding@knowledge-architect@unpublished-dependency`
- `relies-on` `grounding@knowledge-architect@trusted-publishing`
- `relies-on` `grounding@knowledge-architect@crates-io-policy-on-reserving-a-name`
