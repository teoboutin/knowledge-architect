# The changelogs of a project's dependencies

## `changelog` reads every package of the consumer's resolved graph that shares the named package's `repository`, or the named set alone `subject:changelog-selects-by-repository`

`klarch changelog <package> --from <version>` reads the changelog of each package of the graph
`cargo metadata` resolves in the project, `--package` absent: every package whose `repository` equals
the named package's, and the named package alone where it sets none; with `--package`, the named
package and those names, and no other.

It serves `goal@usable-development-methods`, which spares every adopting project inventing a method
for itself: here, one tool does the reading a pin move needs for every target project. The rule
reads no name of this project, and
reaches every crate a project publishes from one repository, which a project's maintenance crate
depends on apart, as setup guidance pins the checker, the gates library
and the mutation library. The nearest rival, the named package's dependency closure, misses the
crates a project depends on beside it:
`path@cli@Cargo.toml` depends on neither `knowledge-architect-gates` nor
`knowledge-architect-mutate`.

## `changelog` prints the versions above `--from` up to `--to` included, and every one above `--from` where `--to` is absent `subject:changelog-range-excludes-the-old-pin`

`--from` is the version a pin move leaves, whose entries the project has already acted on, so the
range opens above it; `--to`, the version the pin reaches, closes it, and its absence runs the range
to the newest version the files hold. `Next release` is in no range, since no pin crosses it. One
range serves every selected crate while every crate of a project takes one version, per
`design@knowledge-architect@version-lockstep`: a project whose crates take versions of their own
would need a range per crate.

- `relies-on` `design@knowledge-architect@version-lockstep`

## `changelog` places each crate's entries by the table its own preamble states `subject:changelog-places-each-crate-by-its-own-preamble`

Each selected file is read by the model's parse, and its table, its categories and its `unclassed`
versions, by the read of its own preamble, per `design@check@category-order-in-preamble`, since a
consumer holds no manifest of the publisher, and each crate's entries are placed by its own table.
The nearest rival, every crate placed by one table merged from all the
preambles, prints an entry of a category its own preamble does not list wherever another selected
crate's preamble lists it, and reports it nowhere: `--package` selects crates of two projects
together, whose preambles differ.

- `relies-on` `design@check@category-order-in-preamble`

## `changelog` reports after its output whatever of the selected files it cannot print, and then exits 1 `subject:changelog-reports-what-it-cannot-print`

What the output cannot hold is listed after it, by file, and by line where it has one, and the
exit is 1, the ladder's negative answer, per `design@cli@exit-code-ladder`: a selected file missing,
or holding a carriage return with no line feed after it; a preamble line of no shape the read takes;
every unread line of a selected file, whatever its section; and an entry with no place in a
section of the range. A pin move reads the output as the whole list of what it must act on, so a
line dropped in silence is an entry missed. An unread line is reported outside the range too, since
one may be a version heading the parse did not take, whose entries then sit in the section above
it, outside a range bounded by `--to`; an entry with no place outside the range is not, since
nothing of its section is printed.

- `relies-on` `design@cli@exit-code-ladder`

## `changelog` runs `cargo metadata` under `--locked` and `--offline`, so a run writes nothing of the project and reaches no network `subject:changelog-runs-cargo-locked-and-offline`

The command runs `cargo metadata --format-version 1 --locked --offline`, and Cargo's failure is a
could-not-run, with Cargo's message and a repair naming `cargo fetch` after the pin's edit, since
Cargo's own help names `--offline` alone, under which the run writes the lock. Measured, as
`grounding@cargo-reader@metadata-resolution` records with the commands that take it again:
without `--locked`, the run writes `Cargo.lock` where it is missing or stale; without `--offline`,
it updates the index and downloads crates; with both, a lock the pin's edit left stale fails, and a
run after `cargo fetch` passes and writes nothing of the project. A command that reads the
changelogs of a pin move so stays a read, which a run in a sandbox that reaches the registry and no
other host can make. Where the binary is built by Cargo first, as the alias of a project's
maintenance crate builds it with `cargo run`, that build resolves the edited pin and writes the
lock before the command runs, so the command's own run passes. See
`grounding@cargo-reader@pin-change`.

## `changelog` reads the graph of the `Cargo.toml` at the project's root, and refuses a root with none `subject:changelog-reads-the-root-s-graph`

The run names the root's `Cargo.toml` by `--manifest-path`, and a root with no `Cargo.toml` is a
could-not-run, per `design@cli@exit-code-ladder`. Measured, as
`grounding@cargo-reader@manifest-selection` records: run in a directory with no
`Cargo.toml` inside a package, `cargo metadata` reads the enclosing package's graph, which would
print the changelogs of another project's dependencies with exit 0.

- `relies-on` `design@cli@exit-code-ladder`
