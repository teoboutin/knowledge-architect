# Rust and Cargo across several packages

What we ran into while building one program from many crates. Findings about manifests are in
`grounding-area@cargo-reader@cargo-manifest` and
`grounding-area@model@cargo-packages`.

## What a Rust program does when its reader has gone `subject:writing-to-a-closed-pipe`

A program writes 200,000 lines into `head -1`. We ran three variants with Rust 1.99.1 on Linux on 24 December 2026.

| The program | Result |
| --- | --- |
| `println!` | Panics with "failed printing to stdout: Broken pipe", exit code 101 |
| `writeln!` that looks at the result | Gets an error of the kind `BrokenPipe` and can choose its exit code |
| The same with output to `/dev/full` | Gets an error of the kind `StorageFull` |

### Why it survives the write

The Rust runtime ignores `SIGPIPE` before `main`. Most programs in C are ended by that signal and never see an error. The
same applies when we write to a Git process that has already exited, so the program can still read what Git said.

### On another system

We did not try macOS or Windows. Windows has no such signal.

## How a test can run a program from another package `subject:program-of-another-package`

### Cargo does not provide it

Cargo sets `CARGO_BIN_EXE_<name>` only for the package that owns the program. A dev-dependency on that package builds its library
and leaves the program out.

### Ask Cargo to build it, and use the path it reports

Run `cargo build --message-format=json` with the program named in the variable `CARGO`, and read the path from the output.
We once worked the path out by hand. A test then ran an old program that was still there. Cargo reuses what
is already built, so a second build costs little.

This comes from our work of November 2026. `path@testing@tests/support/mod.rs` does it. We did not repeat the failure for this page.

## What Cargo puts in a package, and what it leaves out `subject:files-in-a-package`

### Observed with Cargo 1.98 on 24 December 2026

- The file named by `readme` is shipped even if `include` leaves it out.
- A dev-dependency given by path alone is dropped. So a crate can test itself against crates that depend on it.
- `cargo package --workspace` can build packages that depend on each other before any of them is published.
- A package cannot include a file above its own directory, so each needs its own copy of a licence. That one is from October 2026.

## A test name that matches nothing can pass `subject:test-selection`

### Observed on Linux on 24 December 2026

| Command, with a name that no test has | Exit code | What it prints |
| --- | --- | --- |
| `cargo test`, Cargo 1.98.0 | 0 | `running 0 tests`, then `0 passed` for each test binary |
| `cargo nextest run`, version 0.9.154 | 4 | `error: no tests to run` |
| The same with `--no-tests=pass` | 0 | `0 tests run` in its summary |

`cargo test` does the same with `--exact`, which we saw in November 2026. When a test binary ends by a signal, it prints no
summary at all. Cargo then exits with 101 and names the signal. A test harness of a project's own may print
no summary either.

## Cargo goes by the time of a file, not its content `subject:rebuild-by-time`

### Observed with Cargo 1.98.0 on 24 December 2026

We copied a source file with `cp -p`, which keeps the time, changed the original, ran `cargo run`, and moved the copy
back. The source was right again and `cargo run` still ran the changed program. After `touch` it built again. A
file written anew has a new time and causes no such problem.

A build script can name the files it depends on with `rerun-if-changed`. If it reads another file, a change to
that one causes no build.

## Lints that watch a public interface `subject:lints-on-a-facade`

### Which mistakes they notice

- `unreachable_pub` reports a `pub` item that no path reaches. It is silent on a public method of a type that is
  re-exported, which users can call.
- Documentation lints report an item in the crate that defines it, never where it is re-exported. We saw that with Cargo 1.99.1 in
  November 2026.
- The lint that would report a new variant hidden by a wildcard, `non_exhaustive_omitted_patterns`, was unstable in Rust 1.98.

## When clap ignores a rule between options `subject:clap-waives-requires`

### `requires` gives way to a conflict

Say that `--bodies` requires `--tag`, and that `--tag` conflicts with `--whole`. Then `--bodies --whole` is accepted, although `--tag`
is missing. clap does not ask for an option that could not be given beside the others. We met it twice with
clap 4 in December 2026. In both cases one option was silently ignored.

### Declare the conflict on both

Give `--bodies` a conflict with `--whole` too. A test that tries each pair of options finds such a case, and a test of the declared rules alone does not.
A reader found ours by running 5,390 command lines through the program before and after a change.

## What does `cargo init` do in a directory that is not empty? `subject:cargo-init-behaviour`

### Tried with Cargo 1.99.1 and Git 2.53.0 on Linux, 24 December 2026

It never asked a question, with its input closed.

| Where | Result |
| --- | --- |
| A directory with a file, outside every repository | Creates `.git` and a package, keeps the file. `git status` then lists the old file and the new ones alike as untracked. |
| The same with a .gitignore | Appends `/target` below the line `# Added by cargo` |
| A new path `new/deep` | Creates both directories and a repository in the second |
| A subdirectory of a repository | Creates neither a repository nor a .gitignore |
| Its own package, a second time | Refuses, exit code 101 |

`cargo init --help` lists `git`, `hg`, `pijul`, `fossil` and `none` for `--vcs`.

### Two workspace roots

A workspace whose `members` glob covers a directory with a workspace of its own breaks. Cargo reports "multiple workspace
roots found in the same workspace".

### A path through a symbolic link

`cargo init --vcs none link/../x`, where `link` points to a directory elsewhere, creates `x` beside the directory that the link
points to. It then writes Cargo.toml beside the link and fails with exit code 101. Cargo 1.99.1 did this in an earlier trial, and Cargo 1.98.0 on 24 December 2026.

## Which crate can edit a TOML file that people write? `subject:editing-toml`

### Tried with toml 1.1.6 and toml_edit 0.25.15 on 24 December 2026

| Crate | What happens to a file that is read and written again |
| --- | --- |
| `toml` | Loses its comments. A table holds values alone. |
| `toml_edit` | Keeps comments and spacing. Turns `\r\n` into `\n` and drops a byte order mark. |

To keep every byte outside an edit, take the position of the value from `toml_edit::Document` and replace that part of
the text.

## How clap lays out a help page `subject:clap-help-layout`

Tried with clap 4.6 on Linux on 24 December 2026.

### Lines are broken only with the feature `wrap_help`

Without it a description stays one line, however long, and a terminal breaks it anywhere. We saw 677 characters.

| Where the help is printed, with the feature | Width |
| --- | --- |
| A terminal | That of the terminal, tried at 60, 100 and 180 columns |
| A pipe | `COLUMNS` if it is set, otherwise 100 |

`max_term_width` sets a limit for wide terminals. Version 4 has none unless you ask. Usage lines are never broken. Cargo builds a crate once with all requested features, so a program that uses a library with
`wrap_help` gets it as well.

### The list of commands shows the first paragraph

clap takes a doc comment up to the first empty line as the short description, and the list uses that. A comment with
one paragraph appears whole. When a command has a longer description, `-h` and `--help` differ, and `--help` puts each
option's text on a line of its own below the option.

### A mistake in a declaration waits for a command line that reaches it

Two options with one name, or a conflict with an option that does not exist, panic only when someone types that command, and only
in a development build. `Command::debug_assert` in a test checks the whole declaration.
