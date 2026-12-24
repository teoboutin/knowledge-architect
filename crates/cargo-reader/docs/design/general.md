# Reading Cargo

The checker has to know which components are published crates and which version of our tools a project builds, and `klarch changelog` has to find
the changelogs of a project's dependencies. Both get their facts about Cargo here. Why this is a crate
of its own is in `design@knowledge-architect@when-to-make-a-crate`.

## What can a caller conclude from a Cargo.toml we read? `subject:a-manifest-is-read-as-written`

Only what the file says. What Cargo would make of it is a further question, and the caller
answers it.

The checker cannot ask Cargo instead. `check --staged` and `commits` judge trees that exist
only in Git, and `cargo metadata` needs files on disk.

### No default is filled in

A field is absent, set, or inherited from the workspace. Cargo's defaults depend on its version. A
manifest without `version` was refused before Cargo 1.75, and is now a package that is not published. Whoever decides
whether a crate is published also has to tell an absent `publish` from one that is set. See
`design@model@changelog-crates-are-listed-or-published`.

### A successful read does not mean that Cargo accepts the file

We refuse a field whose value has the wrong type, and judge nothing else. We tried 25 manifests in December
2026. Seven that Cargo refuses were read without error, for instance `publish = true` without a version. We found no
harm in it, since Cargo then refuses to build the project.

### Accept what Cargo accepts

The other direction does harm. Our first version refused `version = { workspace = true, other = 1 }`, which
Cargo takes with a warning. The checker looks for a second copy of itself by reading package names, and would
have missed one with such a line. Three reviewers found it before the merge. The old table name `[project]` is
read for the same reason. We know of no project that uses either.

### The caller finds the workspace

A crate can inherit fields from a manifest further up. The reader gets a text and touches no
file, so the caller looks for that manifest. That is easy to get wrong. Our first search took the nearest
workspace, while Cargo can be told of another one and skips a workspace that excludes the crate. A
reviewer noticed by reading Cargo's book. The search is in `model`, and
`design@model@changelog-crates-are-listed-or-published` describes it.

- `relies-on` `grounding@cargo-reader@package-fields`

## What happens when Cargo fails? `subject:failed-cargo-is-an-error`

`klarch changelog` would print that nothing changed if a failure looked like a project without
dependencies. So a failed run is an error that carries what Cargo wrote. A text or an output that we cannot read is an error
too. This is the rule of `design@check@failed-git-or-cargo-is-an-error`. It has not happened to anyone with Cargo, as far as we know.

### The message names the program that ran

Cargo sets the variable `CARGO` for the programs it starts, and we run the Cargo it names, so the answer comes
from the same toolchain. Without it we run `cargo`. The message first said `cargo` in both cases, which would have sent a reader to the
wrong program.

### The caller decides about the network and the lock

The options are the caller's. `design@query@changelog-runs-cargo-locked-and-offline` has the ones we use
and why.

- `relies-on` `design@check@failed-git-or-cargo-is-an-error`

## Why do we match Cargo's file patterns ourselves? `subject:package-patterns-matched-here`

One check needs it. A crate can leave its CHANGELOG.md out of its package by an `include` or `exclude`
pattern. Cargo says nothing, and `klarch changelog` then cannot show that crate's changes to anyone. We
know of no case where the check has caught this.

### It is the largest file here, for one file name

The patterns are those of a gitignore file, with exceptions. Our first version read 6 of 14 examples wrongly.
A reviewer found that with Cargo's book, and the matcher was rewritten against
`cargo package --list`. In December 2026 we compared the two on random lists of patterns. On 1,500 lists made of patterns that people
write there was no difference. On lists with odd fragments, four kinds are known:

| Pattern | What happens |
| --- | --- |
| An unclosed bracket with a bad range, such as `[a-*` | Cargo refuses it and we do not. `cargo package` then fails by itself. |
| `**/` twice at the start, as in `**/**/CHANGELOG.md` | Cargo matches the file and we do not. |
| A group with nothing in it, as in `CHANGELOG.md{}` | The same |
| A `*` beside a group that starts or ends with one, as in `*{*,x}/CHANGELOG.md` | We read `**` and match the file at the root. Cargo does not. |

With the second and third in `include`, `check` would say that a packaged changelog is missing. We left them as they are, since nobody is likely to write such
a pattern. The last three turned up only when others tried other fragments, so there may be more.

### Nobody weighed the alternatives

| Alternative | What we know |
| --- | --- |
| Ask `cargo package --list` | It needs a checkout, so it could not serve a staged or a committed tree. |
| Use the `ignore` crate, as Cargo does | It would bring dependencies into every project that uses `klarch`. We have not counted them. |
| Recognise a few patterns for this one name | It would be much shorter, and wrong for the rest. |

Look at them before extending the matcher.

- `relies-on` `grounding@cargo-reader@file-patterns`
