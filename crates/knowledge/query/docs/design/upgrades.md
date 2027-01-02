# The changelogs of a project's dependencies

A project that moves to a newer version of its tools has to find out which
changes require something of it. The published packages already contain the
answer. These subjects explain how `klarch changelog` collects it and when
the result can be trusted. For why an upgrade reads the packages at
all, see `design@knowledge-architect@adopter-upgrades`.

## Which changelogs does an upgrade need? `subject:changelog-selects-by-repository`

An adopter upgrades our checker together with the libraries it uses for
gates and mutation testing. A required change to the gates library is
described in that library's own changelog. The checker does not depend on
that library, so following the checker's dependencies would never lead
there.

### Use the repository the packages have in common

Given one package, the command looks through everything the project
depends on and reads each package that declares the same `repository`. This
finds crates that are released together whether or not they depend on each
other. It contains no knowledge of our own package names, so an adopter can
use it for any project that publishes changelogs in this form, in the spirit
of `goal@usable-development-methods`.

A package without a `repository` is read alone. A caller can also name the
packages with `--package`, and the command then reads those and the first
one only. A name the project does not depend on is refused.

### A different spelling goes unnoticed

The addresses are compared as text. A crate whose publisher wrote the
address differently is not selected, and the output does not mention it. Its
migration instructions are then missed by every adopter. Only the publisher
can see the whole set, which is why
`issue@check@no-check-holds-that-the-changelog-crates-share-one-repository`
looks for a check on that side.

### Read the newest copy of a package

A project can depend on two versions of one package. Each has its own
changelog. The newer file is used, because a release adds a section and
keeps the earlier ones. A correction published later for an older series
might be absent from it. We know of no such case in the packages this was
built for. A publisher who maintains two series at once would give a reason
to read both files.

## Which versions does the upgrade cross? `subject:changelog-range-excludes-the-old-pin`

A project moving from 0.9.0 to 0.11.0 has already dealt with the changes
in 0.9.0. It still has to act on those of 0.10.0, even though it never
used that version.

### Start after the version in use

`--from 0.9.0` begins with the next version. `--to 0.11.0` includes the
version the project is moving to. Without `--to` the range continues to the
newest version in the files. “Next release” is always left out, since
nobody can depend on it yet. An end that is not later than the start is
refused, because an empty answer would read as an upgrade that needs no
work.

### One range assumes one version line

- `relies-on` `design@knowledge-architect@version-lockstep`

The same range applies to every package selected. That works while all the
crates of a project share their version numbers. If they moved separately,
0.9.0 would mean something different for each of them and the caller would
need a range per crate.

## Read each crate's entries by its own categories `subject:changelog-entries-read-by-their-own-crate-s-categories`

One project sorts its changelog entries under “Migration”. Another uses
“Breaking” and has never heard of “Migration”. An adopter can ask for both
in one run.

### Use the introduction inside the file

- `relies-on` `design@check@category-order-in-preamble`

The categories are declared in the publisher's manifest, which is not part
of the package. Each changelog repeats them in its opening lines, along with
the versions that have no categories. The command reads the entries of
a crate by those lines alone.

### A combined list would hide a mistake

We could have merged the categories of all the selected crates and used the
result for each. An entry misfiled under “Migration” in the second
project would then be accepted because the first project uses that word.
Read by its own file, the entry has no place and is reported.

The output does combine the headings, so that migrations from every crate
appear together. They follow the order in which the crates first mention
them, starting with the package the caller named. No file in the packages
gives an order for the whole project. See
`design@model@assembled-changelog-layout`.

For the same reason the package named comes first and the other crates follow
by name. Each changelog could state its publisher's order of the crates. That
would change every published file, and nobody would see an entry more.

## An entry that cannot be shown must be reported `subject:changelog-reports-what-it-cannot-print`

Someone performing an upgrade treats the output as the list of things to do.
If one entry is dropped, they learn of it when something fails, and perhaps
not even then.

### List the leftovers after the result

- `relies-on` `design@cli@exit-code-ladder`

The command prints what it could arrange, then names the file and, where
there is one, the line of everything it could not. It exits with 1 so that
a script notices as well.

| What could not be used | Why it matters |
| --- | --- |
| A changelog that is missing or unreadable | All its entries are unknown |
| A file with a carriage return and no line feed after it | The reader ends lines at line feeds, so entries could merge into the opening and vanish |
| An unexpected line in the opening | It may be where the file declares its categories |
| A line the parser does not understand | It may be the heading of a version |
| An entry in the range without a valid category | It has no place in the result |

If nothing could be arranged, the command says so. An empty range gets a
different sentence, because only then is there nothing to do.

### Look outside the range for damaged headings

Suppose the heading for 0.10.0 has a date added to it and is no longer
recognised. Its entries now appear to belong to 0.11.0, the section above.
Someone upgrading to 0.10.0 would see none of them. The unread heading is
therefore reported wherever it stands. A misfiled entry in a section outside
the range is not reported, since that whole section is irrelevant to this
upgrade.

## Read about an upgrade without carrying it out `subject:changelog-runs-cargo-locked-and-offline`

A contributor wants to know what an upgrade involves before committing to
it. A command that updated the lock file or downloaded packages on the way
would already have begun the change.

### Forbid both writes and downloads

- `relies-on` `grounding@cargo-reader@cargo-metadata-when-locked-or-offline`

The command gets the list of packages from `cargo metadata` and passes
`--locked` and `--offline`. Each flag prevents something the other allows.
Without `--locked`, Cargo writes a missing or outdated lock file. Without
`--offline`, it updates its index and fetches packages. With both, the
command also works in a sandbox that has no network once the packages are
there. Nothing in the project changes. Cargo may still unpack a package it
has already downloaded into its own cache.

### Fetch first after editing the version

Once the required version has been edited, the lock file is out of date and
Cargo refuses to continue. Its own advice is to use `--offline` without
`--locked`, which would rewrite the lock file. The command shows Cargo's
message and suggests `cargo fetch` instead. After that it runs normally.

Projects that start the tool through a `cargo run` alias may never see the
refusal. Cargo builds the tool first, and that build updates the lock file
before the command begins. The promise to write nothing covers the
command and not the build that precedes it. See
`grounding@cargo-reader@cargo-run-updates-the-lock-after-an-edited-pin`.

## Whose dependencies are being read? `subject:changelog-reads-the-root-s-graph`

A documentation project can sit in a directory of a larger Rust package
without being a Rust project itself. Asked there, Cargo looks upwards, finds
the enclosing package and answers for that. The result would be a
well-formed list of changes for somebody else's dependencies.

### Name the manifest and refuse when it is absent

- `relies-on` `grounding@cargo-reader@manifest-selection`
- `relies-on` `design@cli@exit-code-ladder`

The command passes the path of the Cargo.toml at the root of the project,
which stops the search. If there is none, it exits with 2 and says that
there is no Cargo project there. This is a question it could not ask. An
empty changelog would be an answer. The consequence is that a Rust
package kept in a subdirectory of the project is not found on its own.
