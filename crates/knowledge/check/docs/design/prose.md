# Checking with the right source and the right binary

Which text of a file is prose is explained in `design-area@model@prose`. The
checker adds two difficulties of its own. Its tests are full of deliberately
broken citations, and contributors often run a copy they have just built. This
area covers what the checker does with its own source and how it makes sure that
the program judging a project is the one the project expects.

## Why does the checker ignore strings in its own source? `subject:checker-source-literals-are-data`

A test of the checker writes a citation to a missing subject and expects a
finding. When the checker examines its own repository, that string looks exactly
like a mistake in the record.

### Its strings are examples of what it checks

Under the directories of the checker's own source, no string is read as prose.
Comments there are still read. They point at real designs, and those pointers
can go stale like any other. Elsewhere the ordinary rule applies, under which a
string bound to a name is data. See `design@model@parsers-find-the-prose-in-source-files`.

Binding every example to a name would satisfy the ordinary rule. The tests would
become harder to read than the code they test.

### What the exemption costs

It covers all the source and not only the tests. A citation in one of the
checker's own messages is therefore checked by nothing. When we last looked,
those messages built their citations from parts and contained no fixed one.
Limiting the exemption to test modules would mean recognising them, to protect
a case we had not found. A contributor who wants a citation checked should put
it in a comment. `path@agent-config@guide.md` tells contributors so.

### Alternatives to a rule by directory

| Alternative | What it would mean |
| --- | --- |
| A macro that marks an example as data | It works anywhere and has to be written at each example. It remains the fallback if code outside the checker needs such strings and cannot bind them. |
| Strings are data in the test modules of every crate | A citation in another crate's test would go unchecked. |
| No string is prose anywhere | Two kinds of citation would go unchecked in another project: assertion messages that its extension checks, and strings that cite an entry of its record, most of them in tests that name an issue. The question is open in `issue@model@string-literals-in-code-may-not-need-reading-at-all`. |

The shared test projects in the `testing` component are a separate case. The
tool does not link that component, so this exemption cannot reach it, and the
manifest leaves its tests out of the walk altogether. See
`design@testing@test-files-outside-the-walk`.

- `relies-on` `design@model@a-citation-is-known-by-its-first-word`
- `relies-on` `design@model@parsers-find-the-prose-in-source-files`

## How does the checker recognise its own source? `subject:checker-directories-are-compiled-in`

The exemption for strings is useful to the checker and tempting to everybody
else. If the manifest could name the directories, a project could add its own
and stop checking citations there. That is the switch that
`design@check@no-switch-turns-off-a-rule` avoids.

### The build supplies the directories

Each library linked into the binary records the directory it was compiled from.
The program passes the list to the reader. Only files under one of those
directories qualify, so nothing written in a manifest can add one. A project that
builds its own binary, as extensions require, exempts the strings of that crate as
well.

An extension's crate can sit below the directory of the component it belongs to.
It then has to export the component's directory. Otherwise the tests and the
binary beside it would lose the exemption.

A project that uses a published version of the checker has none of this source in
its tree, and nothing is exempt. A mock project stored inside the checker's
directory is also read normally, because it is judged as a project of its own.

### Watch the summary when crates move

The line `checker source:` names each directory and counts the Rust files it
covered. A path printed in absolute form lies outside the project. For a
contributor to the checker that is a sign that the binary was built somewhere
else or that a crate moved after the build.

Old commits show the limit. They may hold the same crates under earlier paths.
Today's binary does not recognise those and reads the test strings as claims. It matters only when such a commit is the newest one
judged, as in `commits '<rev>^!'`. After a move on 21 December 2026 that gave 174 findings on the commit before. Build the
checker of that commit to judge it.

- `relies-on` `design@check@checker-source-literals-are-data`
- `relies-on` `design@check@no-switch-turns-off-a-rule`
- `relies-on` `design@check@a-foreign-build-is-refused`

## What if the binary was built from another checkout? `subject:a-foreign-build-is-refused`

Two checkouts of a repository share one build directory to save time. A
contributor changes a check in the first and builds it. They move to the second
and run the checker there. Cargo sees nothing to rebuild and starts the binary
from the first checkout.

We reproduced this. The second checkout was judged by the first one's code, and a
message changed only in the first appeared in the report. The paths compiled into
the binary were wrong too, so none of the tests were recognised as the checker's
own. See the reproduction in the commit titled “[knowledge] A binary built
from another checkout of the tool is refused before any command runs”.

### Refuse where the build decides the result

Each linked library knows its package name and the directory it was compiled
from. The binary looks in the project for the same package at the same relative
place. If it finds one in a different checkout from its own, a command that
depends on the build stops, names both directories and says how to rebuild.

| Command | With a build of another checkout | Why |
| --- | --- | --- |
| `check`, `commits`, `model` | Refuses | They judge the project, or show what the checker read in it, by the rules of the build. |
| `generate`, `check --fix`, `setup`, `migration`, `new-component`, `init` | Refuses | They write texts and templates that the build contains. |
| `history move-commits` and `squash-scattered`, in a project | Refuses | They write the generated files of each commit again. |
| `show`, `id`, `list`, `search`, `partition`, `changelog` | Runs | They read. A build that parses differently can give an incomplete answer, which `check` would not. In this repository all of them but `changelog` still refuse, because the text of the checker's own sources then counts as citations. |
| `transcript`, `worktree`, `mutate`, the other `history` commands | Runs | What they work on does not belong to one checkout, or is named by the caller. |

Until December 2026 every command refused. The owner doubted that this was "truly useful" and wondered whether
it guarded "an unlikely failure mode", after it had stopped an agent that used the
binary of another checkout on purpose. The failure is real, as the reproduction shows. It does most
harm where a command judges the project by the rules of the build, or writes the build's texts into it. So the
refusal stays for those two. A foreign `generate` would put the other checkout's handbook into this one.

Finding the directories at run time instead would recognise the tests and silence
the false findings. The other checkout's code would still be running, so we
refuse.

### Prevention and detection cover different cases

Cargo can be told that a build belongs to its checkout. It then rebuilds on
each move between the two, and the situation above no longer arises. This
repository does so, per
`design@knowledge-architect@a-build-is-tied-to-its-checkout`. The refusal
remains for projects that do not, and for a binary started directly or built
under another configuration. We have seen neither since October 2026. The gates have no such
refusal. They start through a Cargo alias, inside the checkout, and rely on the tie alone.

### When it can be wrong

| Situation | Result |
| --- | --- |
| The other checkout moved the crate to a different relative path | Not detected |
| The crate is the root of its checkout | Not detected, since the comparison would then match by name alone and refuse unrelated projects |
| The binary was built before this check existed, or from a branch that changed it | Not detected, since the check is part of the binary |
| An unrelated package has the same name at the same place | Refused by mistake |

Someone can also run a known binary over another checkout on purpose, for example
to try an older version. The commands that judge refuse that too.
Try it on a copy of the project that does not contain our crates.

### Extensions have to take part

A project's own binary passes the list of libraries it links. One missing from
the list is not compared. An extension should therefore test both sides in its
own suite, since only its binary links its library. Its directory should appear
in the `checker source:` line, and a copy of its crate in another checkout should
be refused.

## How does a project keep everyone on one version of the checker? `subject:installed-binary-version-check`

Two contributors have different versions installed. One adds a check that the
other lacks. The same commit passes for the first and fails for the second, and
regenerating the handbook replaces pages back and forth. Nothing in the documents
says which of them is right.

### The project states the version

The manifest carries `[project] checker-version` with an exact version. The tool
compares it with its own before a command that works on the project. If they
differ it stops, names both and says which is older. The project decides when to
upgrade, as `design@knowledge-architect@adopter-upgrades` describes.

A version recorded in the shared introduction would not do. That text can be
identical in two versions whose checks differ. The key is required because a
project that forgot it is the one that would need it.

### One place makes the comparison

Programs that offer these commands hand them to one entry point, which compares
before it dispatches. An extension's binary gets the comparison without having to
remember it. Code that calls the function behind a command directly, as a test
does, bypasses it. A program that only borrows the library to find a project's
root applies none of the rules to the documents and makes no comparison.

Some commands have nothing to compare. `init` writes the first manifest. The
history commands also work in a repository that has none. `mutate` changes code
and runs tests without judging the record.

### What the comparison does not cover

It compares the program that runs. The other tools a project builds are the subject of
`design@check@library-versions-compared`.

It reads the manifest on disk. `check --staged` and `commits` do not compare a
version stored in the tree they judge, so changing the pin does not invalidate
earlier commits. See `design@check@only-the-newest-files-are-judged`.

Two different builds can carry the same version, as happens throughout the
development of the tool. `design@check@a-foreign-build-is-refused` addresses
that case in part.

This lets a project try a change of ours before its release, since main keeps the
number of the last release until the next one. On 25 December 2026 a new project on
0.13.0 named a commit of main under `[patch.crates-io]`, for `knowledge-architect` and for
`knowledge-architect-gates`. `check` and the gates ran from that commit. The handbook comes
from the build too, so `check` asks for `generate` on the way there and back. If the commit already
carries another number, Cargo builds the released version instead. `cargo klarch` and `cargo x` do not
show its warning that the patch was not used, because their aliases pass `-q`.
`cargo build -p xtask --release` shows it, and Cargo.lock then lists the patch under `[[patch.unused]]`. To use such a
commit, the project has to name its number in the pin and in xtask/Cargo.toml. No page we ship describes this yet.

A later version can add a key that this one does not know. If the manifest is still
valid TOML, the refusal names the two versions first and the unknown key after them. Versions
up to 0.12 report the key alone. They stop safely, and the message does not explain
that an upgrade is needed.

- `relies-on` `design@knowledge-architect@adopter-upgrades`

## What if a project moves the checker and forgets the gates library? `subject:library-versions-compared`

xtask/Cargo.toml names several crates of ours, the checker, the gates library and in older projects the mutation
library. A crate with an extension can name the test library too. Each has its own line. In a trial in December 2026 the checker was at 0.12.0 and the gates library at
0.10.0, which has no gate `doc`. The project built and `cargo x gates` passed. Nobody had reported
such a drift. A missing gate prints nothing, so a project could have one without knowing.

### Compare what the lock file holds with the pin

`check` reads each Cargo.lock of the project and compares these four crates in it with
`checker-version`. The lock file says which version is built. A Cargo.toml may name a range or
inherit the version from the workspace. The finding is on the lock file and gives the `cargo tree` command
that names the Cargo.toml to change. Our first version found the line itself. That took about 350 more lines, tests included, and
a project usually has one such file.

Cargo ignores the lock file of a crate that belongs to a workspace above it, as
`grounding@cargo-reader@locked-packages` shows. To recognise one we would have to work out the members of the workspace as Cargo does.
A finding below the root says instead that the file may be one to delete.

Reading the file needs no build and no network. In December 2026 a lock file of 17,000 lines added about 10
milliseconds to a run.

| Alternative | Why not |
| --- | --- |
| Ask `cargo metadata` | It needs files on disk, and `check --staged` and `commits` judge trees in Git. |
| Let the libraries compare themselves | They read no manifest, and the gates have to run when it is broken. An older library would not have the comparison either. |
| Bring all in through one dependency | Only one line would be left to forget. Every project would have to change its xtask. We have not explored it further. |

### Each tree is compared with its own pin

`check --staged` and `commits` take both the lock file and the pin from the tree they judge. A commit made before an
upgrade holds an older pin and older tools that agree with it, so it passes. This differs from
`design@check@installed-binary-version-check`, which concerns the program that runs.

### When it says nothing

- The pin is `"self"` or `"fixture"`, so there is no version to compare with.
- No lock file is in the tree. Git may ignore it, or the workspace's root may be above the project.
- The lock file cannot be parsed, as during a merge conflict. Cargo then refuses to build.
- An earlier phase of `check` has findings. During an upgrade the comparison therefore comes late.

`versions` appears in the `checked:` line only if something was compared.

### A project that wants another version

One could need a repair in a newer gates library before it can move the checker. Nobody has asked for this. It can
list its Cargo.lock under `skip-files` in `[walk]`. The manifest then shows the choice, as
`design@check@no-switch-turns-off-a-rule` asks. The cost is that the other crates of that lock file are not
compared either, and that an extension no longer receives the file. If projects come to need this often, reconsider the finding.

- `relies-on` `design@knowledge-architect@version-lockstep`
- `relies-on` `design@check@model-then-checks`
- `relies-on` `grounding@cargo-reader@locked-packages`

## Which projects can leave out the version number? `subject:self-and-fixture-pins-are-confirmed-by-the-build`

The repository of the checker cannot usefully pin a version of itself. Every
build of the working copy is the right one for that copy. The small projects used
in tests have the same difficulty, since each release would require editing all
of them.

### Two words, each confirmed by the build

| Value | Accepted when |
| --- | --- |
| `"self"` | The checker was compiled from a directory of this project, and the project's Git repository tracks that crate's `Cargo.toml` |
| `"fixture"` | The project lies inside, and is not itself, one of the directories the binary was compiled from |

The tracking requirement excludes a project that merely keeps Cargo's downloads
in one of its own directories. A copy of a test project made elsewhere has to
carry a real version.

### Why the word alone is not enough

If any project could write `"fixture"`, copies of test projects would work
everywhere with no special case. The version check could then be switched off by a
contributor who was tired of its refusal. This is the reasoning of
`design@check@no-switch-turns-off-a-rule` applied to the pin.

### Doubt remains about the exact conditions

Review found two layouts that would have let an ordinary project use one of the
words. In one an extension's crate was the root of the project. In the other a
Cargo registry sat inside it. Each led to a condition above. If such
exceptions keep appearing, reconsider whether the location of the build is a good
way to recognise these projects.

A project that commits a copy of the checker's source and builds from it may also
write `"self"`. The reason for the word holds there too, since a build of the working
copy is the right one for that copy. A reviewer constructed this case, and we know of
no project that does it.

- `relies-on` `design@check@no-switch-turns-off-a-rule`
