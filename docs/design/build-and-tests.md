# knowledge-architect design: How the workspace builds and is tested

## 5. How the workspace builds and is tested `group:5-how-the-workspace-builds-and-is-tested`

### The workspace builds, and its gates run, on Linux, Windows and macOS `##platforms-served`

The build of the workspace and the gates of `design@xtask@gates-list-primary-home` run on the three
systems: on each pull request, where Linux alone blocks its merge, per
`design@knowledge-architect@blocking-jobs`, and at each release before the owner's word, per
`design@knowledge-architect@release-platform-check`. Which tests a system leaves out is
`design@knowledge-architect@platform-skips`.

The matrix covers the workspace, tests and gates. A contributor can build
and deliver on Windows or macOS even when development orchestration runs
on Linux. Design agent orchestration for Linux. Check the actual capability
before promising a worker backend on another host. The owner wanted Windows
coverage for a consumer project and chose to test macOS as well. Extending
the matrix needs a reason to take on recurring verification.

The nearest rival, the gates on Linux alone, would publish to a project developed or delivered on
another system a crate that does not compile for that system: where it takes the shape that setup guidance
offers, its workspace links the checker, the gates library and the hand mutation, through its
maintenance crate. The release's run of the gates on the three systems refuses such a version.

#### Keep the cost of supporting another environment in view `principle:consider-portability`

When choosing a dependency or interface, ask which intended users it
would exclude and what would need to change to serve them later. Prefer
a portable alternative when it meets the same needs at comparable cost.
Otherwise isolate the dependency where its guarantees matter. Linux
worker supervision, for example, need not limit where a project can run
its verification gates. Set actual support and release commitments in
design so this preference creates no implicit promise to every platform.

### A test is left out on a system only where it covers development workflow on Windows, or a behaviour the system lacks by nature `##platform-skips`

Every other test of the workspace runs on the three systems of
`design@knowledge-architect@platforms-served`, and one that fails on a system is repaired, in the test
or in what it tests.

- **Development workflow** is what a person or an agent does while developing a project, such as the
  hand mutation, the transcript reader, the work list of the record search and a pre-commit hook.
  Building a project, running its gates and what the gates run are not, but for the refusal of a pipe on
  stdout, per `design@gates@gates-refuse-a-pipe`: it holds only outside GitHub Actions, where it protects
  a person or an agent who pipes the output by hand, and a run on Windows outside Actions is a
  developer's. A test of it may be left out on
  Windows, and only there. The owner reported that development workflow would not happen on Windows yet,
  and that the owner wants it to be followable there later. So what such a test covers is outstanding, and its
  mark names the issue that holds it: `#[cfg_attr(windows, ignore = "...")]`, under which the test still
  compiles there, with the issue's reference, and this head's, in a comment.
- **A behaviour lacked by nature** is one a system does not have at all. Five kinds are admitted: Unix
  mode bits, a named pipe, and a file name the system refuses; and,
  on Windows and macOS, the device /dev/full and a working directory that is removed. The test is under
  `cfg` for the systems that have it, with the reason and this head's reference in a comment, and no issue:
  running it elsewhere brings nothing, and no work could close the issue. A mark over which the product
  holds an open defect on that system names its issue too. Where one test holds several cases, the case
  lacked is left out alone.

The nearest rival leaves out a test wherever it fails on a system: the job of that system then passes
over a behaviour that a project meets there, and the coverage of the system shrinks with no sign.

**Relies on:**

- `design@knowledge-architect@platforms-served`

### A test that makes a symbolic link fails where the machine refuses links `##no-skip-where-links-are-refused`

A test that makes a link panics where the machine refuses it, and never skips, under
`KNOWLEDGE_ARCHITECT_CI` or without it. The nearest rival skips there, and fails under that variable.
`design@gates@ci-flag-for-ci-only-requirements` gives such a skip to a test that needs a tool a machine
may lack. The right to make a link is read here as no such tool: no system of
`design@knowledge-architect@platforms-served`, as CI runs it, lacks the right, and the skip's rule would
be a copy in each package of `design@knowledge-architect@symlink-helper-home`, for a machine that CI
does not hold. The other reading, under which the right is a tool that a machine may lack, is the rival's.
A Windows machine on which the tests are to run without that right reopens this.

**Relies on:**

- `design@knowledge-architect@platforms-served`

### Each package whose tests make a symbolic link on every system holds its own copy of the helper that makes one `##symlink-helper-home`

`check`, `cli`, `git`, `mutate`, `testing` and `transcript` each hold, in their test code, the functions
they use of `link_file` and `link_dir`, which make a link on the three systems. A link made on Unix alone,
as that of `path@xtask@tests/gates_bin.rs`, which copies its program elsewhere, needs none. The nearest rival is
one copy, in a crate that the six depend on for their tests. It has no place to be: no crate depends on
`testing`, per `design@knowledge-architect@no-crate-depends-on-testing`; making a link is no operation
on a repository, so it is none of `git`'s, per
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`; and a crate of its own takes no decision, and
owes a Component's documents, for two short functions, against
components guidance. The cost is a copy in six packages,
which a change of one leaves behind in the others.

**Relies on:**

- `design@knowledge-architect@no-crate-depends-on-testing`
- `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

### Every text file of this repository is checked out with LF, and one added with CRLF is committed with LF `##line-endings-of-this-repository`

`path@knowledge-architect@.gitattributes` holds `* text=auto eol=lf`. Under `text=auto` git judges by its
content whether a file is text, and converts the line endings of one that is, unless git already holds it
with CRLF; `eol=lf` gives its working copy LF whatever `core.autocrlf` says, as gitattributes(5) says of
both. The test of `path@xtask@tests/line_endings.rs` asserts the two directions with that setting true
and false.

A file of this repository is compared, embedded or parsed as the bytes its commit holds, but for the
generated files, of `design@check@generated-text-compared-without-line-endings`. Git for
Windows checks out CRLF by default: in a clone made under `core.autocrlf=true` with that file emptied,
tests of `model`, `testing` and `xtask` fail, by the script in the message of the commit
"[knowledge-architect, mutate] The line endings of this repository and of the hand mutation's git, and the link helper's copies, are recorded".

The nearest rival, `* -text`, checks out every file as committed. It differs only for a file added later
with CRLF, which it takes in as it is, where a test file that needs its carriage returns is marked as an
exception under this one. `* text=auto eol=lf` over `* -text`: the session ranked the entry of CRLF into the
history, which a later development on Windows would meet, above that exception, which no goal ranks.

A project without such a file meets the conversion, and
`design@check@generated-text-compared-without-line-endings` is for it: its test clones under that setting a project that has none.

### Every component builds under one pinned toolchain `##toolchain-is-pinned`

rust-toolchain.toml at the root names one Rust release, with rustfmt and clippy, and the target of the
gate that runs clippy for Windows, whose reason is `design@xtask@gates-list-primary-home`, and rustup
applies it to every cargo invocation in the tree, locally and in CI. fmt and clippy are gates, and
their verdict is a property of the toolchain as much as of the tree: on floating stable, a release
adding a clippy lint fails CI on a tree that passes locally, or the reverse, with no change in the
diff. An upgrade is a one-line commit of that file, and the gates judge it like any other change.

### Every crate takes its lints from the workspace's one lint table, the maintenance tool included `##doc-lints-table`

The lint table of the root `path@knowledge-architect@Cargo.toml`, `[workspace.lints.rust]` and
`[workspace.lints.clippy]`, holds the lint on `unsafe` code, per
`design@methodology@no-security-axis`, the documentation lints, and the lint that refuses
`eprintln!`, per `design@knowledge-architect@stderr-written-with-its-error-ignored`. Every crate
takes the table whole with `[lints] workspace = true`. A separate
table for the unpublished maintenance tool could omit the documentation
lints. It would have to repeat our other choices, including the prohibition
on unsafe code, and could miss later additions to the shared table.

The nearest rival, a table of the documentation lints in the manifest of each crate that warns on
them, whatever set of crates that is, would repeat every lint of the table in each such manifest,
`unsafe_code` included, since cargo refuses a crate's `[lints]` that takes the workspace's table and
adds lints of its own, and the crates would stop sharing one table.
Observed on cargo 1.98.0, and re-taken by a workspace whose one member declares
`[lints] workspace = true` and, beside it, `[lints.rust] missing_docs = "warn"`: `cargo check` fails
to load the member's manifest, with "cannot override `workspace.lints` in `lints`".

### Why check documentation across the workspace? `##documentation-lints-on-every-crate`

#### Internal callers need contracts too

We enable documentation lints for every crate. For libraries, a
developer in another crate needs to know about
errors and panics even if the operation has no external callers.
A definition in an internal crate can also reach consumers through
a re-export. See `design@methodology@documentation-lints-asked-where-the-review-relies`.

#### Why include the maintenance tool?

The maintenance tool has binary targets only. It inherits the checks
to keep a single lint table. This gives no assurance that every public
function has documentation. For example, a function marked `pub`
inside a private module may still be inaccessible outside the crate.

Limiting the checks to the consumer interface and its re-exported
definitions would leave gaps for internal callers. It would also
require separate lint tables that could drift as shared policy changes.
This workspace chooses the broader coverage. Adopting projects decide
their own lint policy.

**Relies on:**

- `design@knowledge-architect@doc-lints-table`

### A test tells a finding's text, or a cause's, by a fragment, and compares the text whole only where its claim is that the text holds nothing of a kind `##cause-text-by-fragment-unless-absence`

A test that reads the texts a variant of a finding renders, per
`design@knowledge-architect@a-finding-is-an-enum-of-kinds`, or those of `Cause::texts`, beside
`issue@model@a-rust-item-named-in-prose-has-no-checked-form`, in the crate that holds the variant
or the cause or in a crate that prints them, such as `check`, `query` or `testing`, asserts a
fragment that the text the arm chooses holds and that the texts the rival arms would produce do
not, and the values the text carries, the span, the anchor or a listed set, where its claim is
about them. Such a fragment fails when an arm chooses the wrong text, as `show` printing a cause's
two texts out of their order does. Which finding a site raises, and which cause an arm returns, is
told by the value, the variant with its bricks and its source or the `Cause`, not by its text.

A test whose claim is that a text holds nothing of a kind, in any words, compares the text whole,
and its comment names the head that constrains the text, such as a repair that names no cause, per
`design@check@finding-names-the-repair`, one that offers no unchecked form, per
`design@knowledge-architect@plain-text-is-no-repair`, or one that names the path form and nothing else, per
`design@model@planned-path-form`. A fragment test passes on a text that keeps its
fragment and adds what the claim excludes, and only a whole comparison fails on every such wording.

Both serve `design@model@what-the-model-represents`, which asks that a tool say what is
wrong where it is not: a finding's reader acts on the text an arm chooses. The rival of testing no
text loses on it, since an arm that chooses the wrong text then fails no test. Beyond the claims of
absence, the fragment test over a golden test of every cause's two texts, which no goal ranks: the
session ranked a test edit at every rewording of any of the causes above a rewording that drops a
repair's meaning while keeping the fragment, which only the golden test fails on. A head that named
a cause's words whole as interface would reopen that choice. The choice stands under
`design@knowledge-architect@printed-output-internal-unless-named`, which names no word of a finding,
a cause's included: a fragment test holds a fragment and leaves the other words free to change.

**Relies on:**

- `design@knowledge-architect@printed-output-internal-unless-named`

### A test holds its scratch directory in a guard to attempt cleanup even on assertion failure `##scratch-removed-by-a-guard`

#### Give each test ownership of its scratch directories `principle:test-scratch-lifetime`

Leftover test directories once exhausted the temporary filesystem's
inodes and blocked unrelated builds. Cleanup at the end of a test
misses the runs that unwind through a failed assertion.

Keep a `tempfile::TempDir` in the test or fixture until the last use,
including for scratch space under `CARGO_TARGET_TMPDIR`. A static guard
never drops. Arrange for handles into the directory to close before
the guard drops.

Use a `klarch-` prefix so we can recognise leftovers if the process
is killed or removal fails. A familiar prefix alone does not establish
that an abandoned directory is safe to remove.

#### What the lint can establish

The lint in `path@knowledge-architect@clippy.toml` refuses calls to
`std::env::temp_dir`. It cannot see whether a fixture holds the guard
long enough, what name the directory has or how tests create scratch
space under another path. Inspect the fixture's lifetime and the
order in which handles close even when the lint passes.

The directory a guard is made in, where it is not the temporary directory, is no scratch directory: a
test makes it when it is absent and leaves it, inside a build directory that git ignores. Four test
files make one: `CARGO_TARGET_TMPDIR` in `path@testing@tests/checks_over_mocks.rs`,
`path@testing@tests/suffixed_references.rs` and `path@testing@tests/scaffold.rs`, and
`path@elsewhere@crates/cli/target` in `path@cli@tests/fixture_pin.rs`.

A failed assertion unwinds the test, which drops the guard and skips every statement after the
assertion, so a removal written at the end of the test, the nearest rival, is not run by the test
that fails. A guard in a `static` is never dropped, so a copy that the tests of one process share
through one stays after them, and a `static` holds computed results alone. The crate testdir, read
in `grounding@knowledge-architect@cleanup-guarantees`, holds no guard and keeps
the directories of the last runs, eight by default and at least one by the type of its count, so a
run that passes leaves its files; its default place is the target directory, and it brings
`cargo_metadata` and `sysinfo` into each package's tests. A killed process drops nothing: what it leaves is
`design@knowledge-architect@nothing-sweeps-a-killed-run`, and the prefix is how a directory its tests
made is found. The name `tempfile` gives by default says nothing of whose a directory is. A directory
`/tmp/klarch` shared by every run needs writing rights arranged between the users of a machine, and
gathers little once a guard removes the files, which the prefix gathers without it.

#### Limits of the evidence

Removal can fail silently. See
`issue@knowledge-architect@a-directory-a-test-holds-may-stay-on-windows`.

In a trial with a `TMPDIR` that names a new directory, `cargo test --workspace` leaves that
directory empty, and a run of the tests of `testing` in which some are made to fail leaves it empty
too. An entry left by either, or by a failed test of any package, reopens the decision.

A full temporary directory fails the builds and the tests of every session on the machine, and a
mutation run reads such a failure as `caught`, per
`issue@mutate@an-environment-failure-reads-as-caught`. Leaving the cleaning to the machine loses to
the failure met: directories of the suite's accumulated until the inode table of a temporary
directory was full, and builds failed there for lack of space. Every scratch directory in the target
directory, `CARGO_TARGET_TMPDIR`, fails for a test whose project must lie outside every worktree,
since that directory is inside this one.

### No normal dependency brings `tempfile` into the build of `testing` or of `mutate` `##tempfile-for-tests-alone`

The tests of an extension depend on `testing`, per `design@knowledge-architect@testing-crate`, and a
maintenance crate that carries the hand mutation depends on `mutate`, per
`design@knowledge-architect@mutation-command-host`, so a normal dependency of either, or of a crate in
the build of either, enters the build of each such project. `tempfile` is a dev-dependency of both, and
of the crates of this workspace in those builds that take it, such as `check`, and
`cargo tree -i tempfile -p knowledge-architect-testing -p knowledge-architect-mutate -e normal --target all`
prints no package, which checks the whole of each build.

The nearest rival is `tempfile` as a normal dependency of `mutate`, for the one site of our code in
those builds that could make a directory in the temporary directory: the scratch in which a `--patch`
run plans its mutant. The scratch is inside the recovery record that the run claims before it makes
one, `path@mutate@src/run.rs`, in the git directory, per
`design@mutate@record-lives-in-the-git-directory`, so a run killed there, or one that panics, leaves it in a claim that
`restore --discard` drops, per `design@mutate@discard-is-the-callers-word`. `tempfile` would remove its
directory on a panic and leave it in the temporary directory after a kill.

That argument covers that one site. Other code that needs a directory is not decided here, nor is a
package outside those builds: a site with no directory of its own to write in is argued when it is met.

**Relies on:**

- `design@knowledge-architect@testing-crate`
- `design@knowledge-architect@mutation-command-host`
- `design@mutate@record-lives-in-the-git-directory`

### Nothing of this repository sweeps what a killed test run leaves `##nothing-sweeps-a-killed-run`

A killed process drops no guard, per `design@knowledge-architect@scratch-removed-by-a-guard`. The
directories that the tests of a killed run made stay in the temporary directory, where their prefix
finds them, and are removed by hand or by the machine. No test looks for an earlier run's directories,
and no crate of this repository is made to remove them.

They are the directories its running tests held, so their number grows with the number of test
threads. Each holds a copy of a mock or a project that a test wrote. The scaffold test's build is in
`CARGO_TARGET_TMPDIR`, on disk, where a killed run leaves it until `cargo clean`. A toolchain that the
tests start, a linker or rustdoc, keeps files of its own in the temporary directory while it works, and
a kill can leave them there, under names that do not open with the prefix; no shape weighed here
removes them.

The command that re-takes it: start `TMPDIR=<a new directory> cargo test --workspace` in a process
group of its own, send the group `SIGKILL` with `kill -9 -- -<group>` while its tests run, then read
the directory with `ls` and `du`. A directory made by a test whose name does not open with the prefix,
or a test that holds a build there, reopens the decision.

The rivals that remove a killed run's files:

- the crate mod-tempdir in place of `tempfile`, for its sweep of a killed run's files, the nearest: it
  needs no code of ours, and ties the tests to a crate that is young and little used, as
  `curl -s -A curl https://crates.io/api/v1/crates/mod-tempdir | jq '.crate | .created_at, .downloads'`
  shows;
- a sweep by a lock file: each process holds a lock on a file for as long as it lives, and a later one
  that takes the lock removes that process's directory. It works on Linux, and needs code of ours:
  - about 100 lines, in a crate of ours around `tempfile`, published or not, since each package that
    makes such a directory needs it;
  - a race between the moment a process creates its lock file and the moment it locks it, when another
    process's sweep could take the lock and remove a directory in use, which needs a retry and a test;
- the crate testdir, which removes by count, and loses to
  `design@knowledge-architect@scratch-removed-by-a-guard`.

The sweep is all that a crate of ours would factor, so its cost falls on the sweep alone. `tempfile`
creates, names and removes a directory, and a test asks for one with one call, which
`grep -rnoE 'TempDir::(with_prefix_in|with_prefix)\(' --include=*.rs crates tools` lists. The helpers
around those calls build the fixtures of their own file's tests. The lines that some of them repeat
prepare a git repository, join a path or write a file, and neither make nor remove the directory. The
lines that make `CARGO_TARGET_TMPDIR` sit in one package, `testing`. So a crate with no sweep would hold a
function of one line, which writes the prefix, for the cost of a Component with its documents that takes
no decision, against components guidance. Code that several
packages repeat to make or to remove their directories would reopen that. The owner reported having no
need soon, for the owner's other projects, of a published crate of ours with a prefix and cleanup on drop.

No fact defeats mod-tempdir or the sweep by a lock file. `tempfile` alone over mod-tempdir: the session
ranked that crate's youth and low use above a killed run's files left, which no goal ranks. `tempfile`
alone over a sweep by a lock file: the owner ranked the hassle of implementing it above the files a killed
run leaves, which no goal ranks. The readings of the two crates are in
`grounding@knowledge-architect@cleanup-guarantees`.

**Relies on:**

- `design@knowledge-architect@scratch-removed-by-a-guard`

### Every build that cargo starts inside a checkout is tied to that checkout `##a-build-is-tied-to-its-checkout`

The `[env]` table of the cargo configuration sets `KNOWLEDGE_ARCHITECT_CHECKOUT` to the checkout's
root, with `relative` and `force`. Every library root reads it with `option_env!`. A target of a
package with no library reads it itself. Every build script names it in `rerun-if-env-changed`.
`path@xtask@tests/checkout.rs` asserts that the compiled value is the checkout's root, that the
entry is relative and forced, and that every target `cargo metadata` lists is tied.

The standing argument, each point observed on cargo 1.98.0. Each is re-taken by copying a one-crate
workspace twice, building both copies into one `CARGO_TARGET_DIR`, and reading what the second
build compiles and what its binary prints:

- **Cargo reuses another checkout's build.** In the two copies, the second compiled nothing and ran
  the first's binary. `CARGO_MANIFEST_DIR` does not help: cargo does not track a variable it sets
  itself. It tracks the value of one a crate reads, so with the tie each switch between the copies
  rebuilds. The cause, from thaum's inspection of its target directory and not re-taken here: a
  workspace member's fingerprint records paths relative to its package, its path hash leaves out
  where the checkout sits, and freshness compares the current checkout's source times with the
  build's.
- **A build script's run is a unit of its own.** A library that reads the variable recompiles over
  the output of a build script run from the other checkout. The former agent-skills build script rendered each content file from the checkout it runs in, so without its own line a tied library included the other checkout's text.
- **The value follows cargo's working directory, not the manifest it builds.** Cargo finds its
  configuration from where it is started, as it finds the aliases. Started in one checkout with
  `--manifest-path` naming another, it builds the other with the first one's value; started
  outside every checkout, it sets none. So the tie holds for a cargo started inside the checkout it
  builds, which is how the aliases run.
- **`force` is required.** `cargo run` exports the `[env]` table to the program it starts, and
  without `force` a cargo that program starts keeps the inherited value over its own.

The nearest rival is a separate `CARGO_TARGET_DIR` per checkout. It is an instruction, and nothing
checks that a session followed it: thaum's rejected alternatives list three runs of another
checkout's build, from two review checkouts and one probe, and thaum's own issue on the second says
whether that reviewer set the directory is not established. The tie is the prevention, and it holds
whatever target directory the session sets. The separate directory stays an instruction of the
review guidance, for the rebuilds it saves and for the build lock two checkouts would otherwise wait
on. `design@check@a-foreign-build-is-refused` stays the detector. The cost is a rebuild at each
switch between checkouts that share a target directory. A single checkout pays nothing.

Tying the build to `CARGO_MANIFEST_DIR`, which every crate already reads, was refuted by the same
run: a binary printing `env!("CARGO_MANIFEST_DIR")` was not rebuilt in the second copy and printed
the first copy's directory.

### The dev profile builds every dependency at opt-level 1 `##dev-deps-opt-level`

The root Cargo.toml sets `opt-level = 1` in `[profile.dev.package."*"]`, which cargo applies to
every package outside the workspace. Every crate keeps its debug assertions and overflow checks, on
by the dev profile's default. The setting reaches every dev build: `cargo test`, `cargo clippy`,
`cargo doc`, and the build of `klarch` that a test asks of the cargo running it, per
`design@testing@nested-cargo-builds-the-binary`. The aliases build in release, `cargo x` per
the release build required for maintenance commands and `cargo klarch` for the reason the comment of
`path@knowledge-architect@.cargo/config.toml` gives, so it reaches neither. CI builds under the same
profile as a local run, with no variable of its own, per `design@xtask@ci-differs-by-flags`. The
level of the workspace's own crates is `design@knowledge-architect@workspace-crates-at-opt-level-0`.

The standing argument is a measurement of one development iteration: an edit inside a function body,
the build of the test binaries, then one run of the suite. With the dependencies at 1 the iteration
is shorter than with every crate at 0: the suite runs shorter, and the build after an edit takes as
long, since an edit inside the workspace rebuilds no dependency. The dependencies at 2 lose:
with them the iteration was no shorter than at 1, and the clean build of the tests took longer.
Building the tests in release instead
loses on the release build required for maintenance commands, since `cargo test --release` writes in the
directory of the running `cargo x`. The cost accepted is a longer clean build of the dependencies.

The measurement is re-taken in a checkout of its own, with sccache off, `CARGO_BUILD_RUSTC_WRAPPER=`,
and for each configuration a `CARGO_TARGET_DIR` of its own. The configurations are the profile as it
stands, and the dependencies at 0, and at 2, by editing the table's `opt-level` in the root
Cargo.toml. Each configuration times `cargo test --workspace --no-run` from an empty target
directory, the clean build, then adds a statement such as `std::hint::black_box(1);` inside the body
of the function `reference` of `path@model@src/resolver.rs`, and times `cargo test --workspace
--no-run` then `cargo test --workspace --no-fail-fast`. A `touch` of a file, or a function added to
it, measures nothing: the build after either takes as long at every opt-level. An iteration measured
so that is longer than with the dependencies at 0 reopens the decision.

A debugger stepping into a dependency meets optimised code. The comment at the table names the
override that builds the dependencies at 0 for such a session.

### The workspace's own crates build at opt-level 0 in the dev profile, the CI run outweighing a shorter local iteration `##workspace-crates-at-opt-level-0`

The root Cargo.toml sets no `opt-level` under `[profile.dev]`, so the workspace's crates keep the
dev profile's 0, in every dev build that `design@knowledge-architect@dev-deps-opt-level` names. The
level is chosen as the optimization measurement in setup guidance has every Rust project choose
it, by the development iteration and, since this repository uses automatic CI runs, by a run of
its gates in CI, at the occasion the measurement procedure gives, which for this
repository is each release, per `path@agent-config@release.md`.

The standing argument is the two measurements. The workspace at 1,
measured on one machine and in CI, gives the shorter local iteration, a suite
shorter by more than the build after each edit grows, and the longer CI run, the build of the tests
longer on each system, cold and warm, by more than the spread between samples, and so the Linux job: CI rebuilds the
workspace's crates on every run, warm or cold, since its cache holds the dependencies alone, so
every run pays their build with optimisation, while on Linux's runners the suite runs no shorter
beyond the spread between samples. The two point to different levels, so the choice is the owner's,
per that head: 0 over 1, the session ranked the wait for a pull request's CI run above the saving of
each local iteration, which no goal ranks, and the choice is given on the owner's word.

The iteration is re-taken as `design@knowledge-architect@dev-deps-opt-level` re-takes its own, with
the workspace at 1 set by `CARGO_PROFILE_DEV_OPT_LEVEL=1` in the environment: a test of the suite
builds `klarch` through a cargo of its own, which reads the manifest and inherits the environment,
while a `--config` given to the outer cargo does not reach it, and the nested build would then use
the profile as it stands, a mixed build in the same target directory. The CI run is re-taken by the
workflow that the message of the commit "[knowledge-architect, agent-skills] The workspace's crates
stay at opt-level 0 in the dev profile, for the CI run their optimised build lengthens" holds:
pushed on a scratch branch of its own, it runs `cargo --locked x gates --locked --full --ci` on
Linux, Windows and macOS with the profile as it stands and with `CARGO_PROFILE_DEV_OPT_LEVEL=1` in
the job's environment, each with a cache of its own, and a re-run of it gives a warm sample. Where
the workspace at 1 gives the shorter local iteration and a warm Linux job that takes no longer than
with the profile as it stands, beyond the spread between its samples, both measurements point to 1,
no choice is left to rank, and the decision reopens.

**Relies on:**

- `design@knowledge-architect@dev-deps-opt-level`
