# What users may rely on

Almost everything here is public in Rust's sense, because one program is built from many crates.
These subjects say which part we promise, how a contributor can tell and what a package contains.

## What do we promise to people who use our packages? `subject:this-repository-s-consumer-interface`

The owner found that agents "have a hard time judging what is public API which our consumers do use and
rely on, vs what is not". They built compatibility for interfaces nobody outside used, added near copies of functions to avoid
changing one, and filled the changelogs with changes no user could meet. The owner "regularly had to prevent" it.

### Only what a goal needs

| Package | What a project can rely on |
| --- | --- |
| `knowledge-architect` | The commands and options of `klarch`, the manifest, the output that `design@knowledge-architect@printed-output-internal-unless-named` names, and the library for extensions described below |
| `knowledge-architect-testing` | The library, to test an extension |
| `knowledge-architect-gates` and `knowledge-architect-mutate` | The library and its named output. Both can be used without the checker. |
| `knowledge-architect-methodology` | The guidance, the generated introduction and the format of project additions |

Every other crate is internal. It is on crates.io because `klarch` could not be installed otherwise. `git` is the owner's example of a crate
that no user of ours would ever name. An internal type becomes part of the promise at the path where one of the packages above
re-exports it, with the methods a user can call there. `Model`, `Manifest` and `Finding` are such types. Someone who edits them in `model` cannot
see that there. See `issue@methodology@re-exported-interface-items-are-hard-to-see-from-the-defining-crate`.

A goal says who needs something. It never lists the items, which change more often than a goal should.

### The library is a list that a test compiles

`path@cli@tests/public_paths.rs` names every path we promise of `knowledge-architect`, and stops building when one disappears. A public
item of that crate that is missing there is not promised. `testing` has a list of its own. For `gates` and `mutate` it is what
their documentation shows.

The types inside the variants of `cli::Command` are an example. Rust requires them to be public. They hold what clap parsed, and
every new option adds a field. That was a breaking change seven times, for callers nobody has found. The owner
called the promise "too harsh of a requirement" and dropped it in December 2026. An extension's program parses a
`Command` and passes it on whole.

### Why not promise everything that is public?

Rust itself treats every public item as stable and documents the exceptions. We document what is promised. The owner finds that
"more natural IMO when the project serves a specific purpose and use case, opposed to the Rust project which need to serve many
different users and shapes and environments", where keeping such a list would be the harder way. With this many crates the other rule would
also be "impossible to follow".

We know of one extension, so a missing caller proves little. The owner would rather retire Rust extensions one day, see
`issue@knowledge-architect@distribution-without-rust-extensions`. Until then they are promised. Before removing something from the list, ask how an author would do the
same thing without it.

### Making something public for a test

A crate's own test can sit inside the crate. That is no reason to export anything. A public method on a re-exported type is also
offered to every extension, even if no path names it.

## How do we keep the public part small and easy to find? `subject:api-facade`

At the first release the checker had 155 public items. The one extension used 61 of them, spread over 13 of 16 modules, and
nobody used 87. The internal layout had become the interface.

Each library crate now keeps its modules private, apart from those named after a use, and re-exports what its users need from lib.rs. Moving code between files
then changes no path. Each also asks the compiler to report a `pub` item that nobody can reach.

### One module for each use

The author of an extension reads `extension` and `document`. A binary uses `cli`, and hands a parsed command to
`Embedding::dispatch`. The types everyone meets are at the root. An agent proposed these
groups and nobody compared them with a flat list. They could merge if one of them came to hold almost everything. Which modules `check` has is in
`design@check@the-facade-publishes-what-a-consumer-needs`.

## Which printed text may a script rely on? `subject:printed-output-internal-unless-named`

| Program | What stays |
| --- | --- |
| `klarch` | The exit codes of `design@cli@exit-code-ladder`. The last line of `check` and `commits`: one that begins with `PASSED: no findings` and goes on with what was judged and what was left out, `FAILED: 1 finding above` or `FAILED: <n> findings above`. |
| A project's gates command | Its exit code, and the full output of each gate under target/gates/ |
| `mutate run` | The exit codes, the line `mutation applied to <file>, first changed line <n>`, and the line `<file>: <verdict>, <evidence>`. The verdict is `caught`, `SURVIVED`, `unmutatable here` or `no verdict`. The evidence can change. |

Everything else can change without notice, JSON included. The owner's rule is that we "build nothing for someone
relying on" our printed text. A finding says how to repair something, and that wording has to be free to improve.

### Our own guidance can quote any of it

The methods ship in the same version as `klarch`, so both change together. A project's CI and its own instructions
do not, and they read exit codes and the last line. `gates` and `mutate` are pinned separately from the
checker, and nothing compares the versions.

If different text makes agents act differently, it still gets a changelog entry, as
`design@knowledge-architect@changelog-entries` explains.

### Why no stable JSON for findings?

It would only serve programs in other languages. Rust programs already get every finding as data. The owner raised the
idea and concluded that it "serves little to no purpose".

## When may a public type grow without breaking anyone? `subject:few-public-types-are-non-exhaustive`

Four types are marked `#[non_exhaustive]`: `cli::Command`, `extension::Inputs`, `extension::ExtensionReport` and
`extension::Resolution`. Nobody can usefully match on them or build them field by field. A program passes a command on, the checker fills the
inputs, and an extension starts the two reports from their default.

### Elsewhere a compile error is what we want

Suppose the checker learned to judge a third kind of tree. An extension that did not know it would go on reading the working tree, and
could pass a tree it never looked at. Without the attribute its `match` stops compiling, and the author has to
decide. With it, Rust would have forced them to write the wildcard that hides the new case.

Only someone who wrote a full `match` is affected. That has not happened yet.

### Look again before 1.0

Today a new variant costs us nothing extra, since minor and major both move the second number. After 1.0 it would
force a major version.

- `relies-on` `design@knowledge-architect@versioning-policy`

## How is a finding represented? `subject:a-finding-is-an-enum-of-kinds`

Code once recognised a certain finding by searching its message. Rewording the message would have broken it without an error.

A finding is now an enum with a variant for each kind. A variant holds the facts, such as the citation and the file. The crate that
defines it builds the text from them. So the kind and the text cannot disagree, and a test can compare facts. The owner
proposed this over a kind written as a string, at the cost of "a bit of flexibility on messages".

The words stay in the crate that knows the cause, since `show` explains an unresolved citation without the checker. See
`design@model@model-explains-the-problems-it-detects`.

### An extension uses one variant, `Custom`

It holds the check's name, the kind, the place, two texts and a fix. Extensions build and match only this one. The owner
chose that over letting them build ours too, which would have let an extension reuse our repair texts and made every field of a variant part of the interface. Our
own variants are public so that our tests can reach them, and are documented as internal. A user reads any finding through its methods
or prints it. Then we can remove a check or change what a variant holds without breaking anyone. We know one project whose
tests match on one of ours.

- `relies-on` `design@model@model-explains-the-problems-it-detects`

## What does a published package contain? `subject:package-include-whitelist`

Users get what they need to build and use the crate, and nothing about how this repository works. Each Cargo.toml lists the files, so a new
directory stays out until someone adds it. A test fails for a crate without a list.

| In the package | Notes |
| --- | --- |
| Sources and Cargo.toml | Tests and mock projects are left out, so `cargo test` does not work in a downloaded package. |
| Both licences | Copies, since a package cannot include a file above its own directory |
| README.md and CRATES-IO.md | See below |
| CHANGELOG.md | This crate's entries alone |

`cargo package --list -p <crate>` shows the result, with the files Cargo adds.

### The page on crates.io is a separate file

Our READMEs cite the record. crates.io shows a citation as code that leads nowhere, and there were 33 of them. So there is a
short CRATES-IO.md beside each README. It says what the crate is and links to the rest. `check` refuses a citation in it.
Nothing compares it with what the crate does. In December 2026 one page still presented a feature we had removed, so read them before a release.

### One changelog for each crate

A shared file grew in every package with every release and showed the users of one crate the changes of all the others. The
owner called separate files "the only shape that makes sense ultimately", since a project that adopts our format may publish crates that
are used alone. The file at the root is generated from them. An entry in the wrong crate is seen by nobody, and no check can notice.

## Which names are fixed, and why? `subject:which-names-are-fixed`

### Names that others type or depend on

- **The package with the program is `knowledge-architect`,** in crates/cli. Projects name it in their dependency and extensions import it.
  It kept the name when the checks moved to `knowledge-architect-check`, so nobody had to edit anything.
- **The command is `klarch`,** which is shorter to type. The owner chose it.
- **`worktree-pool` is the crate and `klarch worktree` the command.** The owner chose both without giving a reason.

### A directory name we cannot use

No directory is called `knowledge-architect`. A component is named after its directory and the root after the project. We tried, and the checker
stopped because one name meant two things.
