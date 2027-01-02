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

## A test name that matches nothing can pass `subject:cargo-test-passes-when-no-test-matches`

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

## Which of two configuration files does Cargo read? `subject:cargo-config-names`

### Tried with Cargo 1.99.1 on Linux, 24 December 2026

With both .cargo/config and .cargo/config.toml in a directory, Cargo reads the first, prints a warning and ignores the second. An
alias defined in the second is then "no such command". .cargo/config is the older name.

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

## Which source of rustdoc flags does Cargo use? `subject:rustdoc-flag-sources`

### The first one that is set, even if it is empty

Cargo looks at `CARGO_ENCODED_RUSTDOCFLAGS`, then `RUSTDOCFLAGS`, then the `rustdocflags` of the target in its configuration, then
`build.rustdocflags`. It uses one and ignores the rest without a word. The Cargo reference says so under `build.rustdocflags`.

We took a crate whose comment links to an item that does not exist and tried to deny the warning, with Cargo 1.98.0 on
24 December 2026.

| The denial is in | Also set | Exit code of `cargo doc` |
| --- | --- | --- |
| nothing | | 0, with a warning |
| `RUSTDOCFLAGS` | | 101 |
| `RUSTDOCFLAGS` | `CARGO_ENCODED_RUSTDOCFLAGS`, empty | 0, with a warning |
| `build.rustdocflags` | | 101 |
| `build.rustdocflags` | `RUSTDOCFLAGS` with another flag | 0, with a warning |
| `CARGO_ENCODED_RUSTDOCFLAGS` | both others, with other flags | 101 |
| `[lints.rustdoc]` in `Cargo.toml` | | 101 |

`cargo test --doc` says nothing about the link, whatever the flags.

`path@knowledge-architect@docs/grounding/material/rustdoc-flags.sh` tries all of them again.

### How to write the encoded variable

Its flags are separated by the byte 0x1f. In a shell, write `CARGO_ENCODED_RUSTDOCFLAGS="$(printf '%s\037%s' -D warnings)"`.
Changing the flags makes Cargo document the crates again.

## What Clippy needs for a system it does not run on `subject:clippy-for-another-system`

### The standard library of the target, and no linker

`cargo clippy --target <target>` needs what `rustup target add <target>` installs. It links nothing.

### Dependencies that compile C accept a program that does nothing

Their build scripts usually call a compiler through the `cc` crate. With `CC`, `CXX` and `AR` set to `true` for the target, the
script ends with success and has compiled nothing. On 25 November 2026 we ran `cargo check` for `x86_64-pc-windows-gnu` on Linux with Rust 1.98.0, for 16
crates that build C.

| With `true` | Without a compiler |
| --- | --- |
| 13 pass. `openssl`, with and without `vendored`, and `aws-lc-rs` fail. | Only `blake3` passes. |

The list of crates and the script are in the message of commit 22b52262c.

- `cc` reads `CC_x86_64-pc-windows-gnu` before `CC_x86_64_pc_windows_gnu`, as we read in version 1.5.1. Set both, or one that
  the caller exported can win.
- `sccache` refuses such a compiler with "Compiler not supported". An empty `RUSTC_WRAPPER` turns it off.
- An `-msvc` target fails, because `cc` then looks for the library it believes it has made.
- `cc` documents none of this.

## What `RUSTC_BOOTSTRAP` changes `subject:rustc-bootstrap`

### A stable compiler accepts unstable features

A documentation test begins with `#![feature(test)]`. On stable Rust 1.98.0 `cargo test --doc` fails. With `RUSTC_BOOTSTRAP=1` it
passes. We tried it again on 24 December 2026.

### The name of a crate limits it to that crate

rustc reads the value, which can name the crates it applies to. libtest only looks whether the variable exists. So a name that no crate has allows
unstable options of libtest, such as `--report-time`, and leaves the compiler strict. This was found in the project thaum with Rust 1.96.0 in
August 2026. We did not repeat it.

## What `cargo test` reports, and in which order `subject:what-cargo-test-reports`

### It stops at the first test binary with a failure

The binaries after it and the documentation tests do not run. With `--no-fail-fast` all of them do, and Cargo ends with a list of the
targets that failed. Tried with Cargo 1.99.1 and again with 1.98.0 in December 2026, on a package with two failing test files.

### The name of the binary and its failures are on different streams

Cargo writes `Running tests/a.rs` to stderr. The test binary writes the failures to stdout. A program that reads the two through separate
pipes cannot recover their order. We measured wrong names in 15 of 25 runs with twelve failing binaries. Give both streams the same pipe or
the same open file.

### libtest does not report every failure

A stack overflow ends the process and prints its cause on stderr, outside any `failures:` block. A test with `harness = false` prints what
it likes. A test that itself runs `cargo test` can print lines that look like libtest's own, inside its block.

## An alias can rewrite `Cargo.lock` before the program starts `subject:lock-rewritten-by-an-alias`

### `cargo x` resolves the workspace first

`cargo x` is an alias for `cargo run -p xtask`. We removed the block of one package from `Cargo.lock`. `cargo x --help` exits 0 and puts the block
back. `cargo --locked x --help` exits 101 and changes nothing. An option given to the program comes too late, since Cargo has already
written the file.

Tried in this repository in November 2026, and again in a small project on 24 December.

## What `cargo run` may do on macOS and Windows while another runs `subject:cargo-run-elsewhere-than-linux`

Read in the source of Cargo 1.98.0 (commit 797e8a9bc) on 25 November 2026. We ran neither, and know of nobody who met them.

### On macOS a fresh program is copied again

`cargo run` puts the built program in place at each run, even when nothing changed. Linux uses a hard link, which Cargo leaves alone when it is
already there. On macOS Cargo copies, and removes the old file first. A second `cargo run` started at that moment could find no program,
or half of one. A loop of parallel `cargo klarch` calls would show it.

### On Windows another spelling of the directory may rebuild

`path@knowledge-architect@.cargo/config.toml` gives the build the path of the checkout, which Cargo derives from the path
where it found the file. `C:\x` and `c:\x` are one directory there. Whether Cargo makes them equal is not established. If it does not, each
change of spelling rebuilds the crates tied to the checkout, per `design@knowledge-architect@a-build-is-tied-to-its-checkout`.

## What happens when two checkouts share a target directory? `subject:shared-target-directory`

Tried with Cargo 1.98.0 and 1.99.1 on Linux on 24 December 2026, with two copies of a small package that print different texts.
`path@knowledge-architect@docs/grounding/material/shared-target-directory.sh` tries it again.

### The second checkout runs the program of the first

Its files were older than the build. Cargo compiled nothing and said nothing. The path in `CARGO_MANIFEST_DIR`, which the program had compiled in, was that of the first checkout
too, since Cargo does not track a variable that it sets itself. In September 2026 a project of the owner found the cause by looking into its target directory. Cargo records the
files of a workspace member by their path below the package, and compares only their times.

### A variable that the crate reads makes Cargo build again

With `[env] CHECKOUT = { value = ".", relative = true, force = true }` in the configuration and `option_env!("CHECKOUT")` in the source, each switch between the two
built again and ran the right program.

| Case | Result |
| --- | --- |
| Cargo started in the first checkout, with `--manifest-path` naming the second | Runs the first one's program. The value is that of the directory where Cargo was started. |
| Started outside both | The variable is not set |
| A program started by `cargo run` in one checkout starts Cargo in another, whose entry lacks `force` | The inner build gets the value of the outer checkout |
| A build script that does not name the variable in `rerun-if-env-changed` | It does not run again, and the second build contains what it wrote for the first |
| One that names it | Runs again, but its own code is not compiled again. A text in its source was still that of the first checkout. |

In a checkout below another one, Cargo merges both configurations key by key. We met that in October 2026 and did not repeat it.

### One build waits for the other

A build in the second checkout prints "Blocking waiting for file lock on build directory" while the first one builds.

## Why does a compiler cache miss in a second checkout? `subject:compiler-cache-key`

### A path in `CARGO_TARGET_DIR` changes the key

`sccache` includes the variables that begin with `CARGO_` in its key. We built a program that depends on `serde_json` in four fresh directories, with sccache 0.18.0 and
Cargo 1.98.0 on Linux on 24 December 2026.

| Directory | `CARGO_TARGET_DIR` | Hits | Misses |
| --- | --- | ---: | ---: |
| First | Not set | 0 | 5 |
| Second | Not set | 3 | 2 |
| Third | Its own target directory | 0 | 5 |
| Fourth | Its own target directory | 0 | 5 |

Without the variable Cargo builds in the same place, so setting it to that path only costs. On 2 December the checker of another project had 0 hits of
82 with the variable and 62 without. We did not look at which crates still miss.

`path@knowledge-architect@docs/grounding/material/sccache-key.sh` tries it again. It turns incremental compilation off, since `sccache` does not cache such builds.
