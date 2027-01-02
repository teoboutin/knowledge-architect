# How this workspace builds and tests

What a contributor to this repository meets when they build it or run its tests. The gates run the same
commands, and `design-area@xtask@general` explains which. Before you add a test, see
`design@testing@where-a-new-test-goes`. What we advise other projects belongs to
`register@methodology@design`.

## On which systems do we build and test, and for whom? `subject:platforms-served`

On Linux, Windows and macOS. `design@knowledge-architect@blocking-jobs` says when each one runs.

### Projects of others have to build there

In November 2026 the owner wanted to start building a project of theirs on Windows. Our published libraries did not
compile there. The owner set the aim:

> The goal being that a consumer project can keep building on windows (to deliver its product, not for development purposes) even
> when depending on knowledge-architect, and use its gates command to test itself there too, without having to duplicate the
> logic that decides what to run there.

macOS came along because the work was similar. We know of nobody who uses it there. In December 2026 the owner
stopped requiring its runs for a release, per `design@knowledge-architect@blocking-jobs`. They added that they
"only need gates and check to function outside linux". We read this as a lower weight for the other
commands there, and no permission yet to skip their tests.

### Developing under our workflow is supported on Linux alone

In December the owner said that "we never claimed to be able to support "development under the workflow" anywhere outside of linux". They
would "ultimately" like to serve development on Windows more closely. So a tool that builds, tests or runs gates has to work on
the three systems. Advice such as how to find a process that an agent left behind can be written for Linux.

### Compiling is not enough

The tests on other systems found two real defects, both in the redaction of transcripts. On Windows a path to the home directory stayed
in the published text. On macOS a checkout was missed when its path was spelled another way. Clippy for Windows had passed over the first. Most other failures
there were in the tests themselves.

### What we do not promise

- **A given version of Rust.** No crate declares `rust-version`. We try them with the pinned toolchain alone, so someone with an older
  one gets a compile error.
- **That a green run on Linux covers Windows.** Some tests do not run there, as the next subject explains.

The aim serves `goal@accessible-adoption`.

## When may a test be left out on a system? `subject:platform-skips`

### Two reasons, and one that is none

| Why the test cannot run there | What to do |
| --- | --- |
| It covers development under our workflow, such as the transcript reader or `mutate`, fails there for a known reason, and the system is Windows | Leave it out, and open an issue for what does not work. The owner allowed it because such work "would not happen there (yet, but I want to aim for it later)". |
| The system has no such thing, such as Unix mode bits, a named pipe, /dev/full, a file name it refuses or the removal of the current directory | Leave it out with `cfg`. No issue, since running it there brings nothing. |
| It fails there and nobody knows why | Repair the test or the tool. A project would meet the failure there. |

Write the reason beside the mark. The mark is one line, which a reader takes for setup, so a review does not notice a missing one. In December
2026, 23 of 31 marks gave no reference to this page. When we read them all, 20 tests had no reason, and they now run everywhere.
A test that asks for a reason would only see that some text is there, so we have none. For development on
Windows prefer `#[cfg_attr(windows, ignore = "...")]`, under which the test still compiles.

### A Git hook or a script for `sh` is no reason

Git for Windows brings a shell, runs a hook with it and asks for no permission to execute the file. So a test that installs a hook sets
the mode bits under `#[cfg(unix)]` and runs everywhere. A script cannot stand for a program such as `git` or `cargo` there, since Windows starts
no script by its name.

### A test that makes a symbolic link runs everywhere

On Windows a link is made either to a file or to a directory, and it leads nowhere if its target is written with `/`. So we have
`link_file` and `link_dir`, two short functions that each package which needs them has in its tests. When you edit one, edit the others too.
`git grep -E 'symlink_(file|dir)'` finds every copy.
A crate for them would cost more than the copies, and `design@knowledge-architect@testing-crate` says why it cannot be `testing`.

Windows lets an ordinary user make links only in developer mode. Without it these tests fail and do not skip. GitHub's machines allow it, and we have
met no other.

- `relies-on` `design@knowledge-architect@platforms-served`

## Why does this repository check out LF on every system? `subject:line-endings-of-this-repository`

Git for Windows usually converts line endings to CRLF. Many files here are compared, embedded or parsed byte
for byte. In November 2026 a clone made with that setting on Linux gave 38 findings of `klarch check`, and later two tests
failed for it on the Windows runner. On 24 December nine tests failed with our attributes removed.

### One line in .gitattributes

`* text=auto eol=lf` gives every text file LF in a checkout, whatever the contributor's Git says, and turns a new file with CRLF into LF at
the commit. `path@xtask@tests/line_endings.rs` tries both. A file that needs its carriage returns would be marked
as an exception. None does.

`* -text` would leave every file as it was committed, a CRLF one included. We chose the first with later development on Windows in mind.

### Other projects are protected in another way

They may have no such file. `design@check@generated-text-compared-without-line-endings` is for them.

## Why is the toolchain pinned? `subject:toolchain-is-pinned`

`path@knowledge-architect@rust-toolchain.toml` names one version of Rust, which rustup uses for every command in this
tree, here and in CI.

### So that formatting and Clippy give one verdict

A new Rust release can add a lint. CI would then fail on a tree that passes on your machine, with nothing changed. We have never met it.
It is a common precaution that came with the first import of this repository.

### Moving the pin

Edit the one line. The gates judge the result. The measurements of `design@knowledge-architect@dev-builds-optimise-only-dependencies` can wait for the next
release, since until then a wrong level costs time and never correctness. Our findings about Cargo name the version they
were made with. A directory outside the repository does not get the pin, and one measurement was once made with the wrong version for
that reason.

## Which lints does a crate have to take? `subject:every-crate-takes-the-workspace-lints`

All of the table in the root `path@knowledge-architect@Cargo.toml`, with `[lints] workspace = true`. It forbids `unsafe` code, refuses
`eprintln!`, and asks for documentation of public items with their errors and panics.

### A new crate needs two lines

| Line | What is lost without it |
| --- | --- |
| `[lints] workspace = true` in its Cargo.toml | Every lint above, and Clippy says nothing |
| The `option_env!` line at the root of the library, or of each program and test in a package without one | A build can be taken for that of another checkout, see `design@knowledge-architect@a-build-is-tied-to-its-checkout` |

Tests in `path@xtask@tests/checkout.rs` look for both.

### One table for all, the maintenance tool included

Cargo refuses a crate that takes the shared table and adds a lint of its own (tried with 1.98.0). Leaving the maintenance tool out of the documentation
lints would mean repeating the whole table there. They are of little use in that program, and do no harm.

### Why ask for documentation in internal crates?

We asked projects to enable these lints on the crates they publish and did not do it ourselves. In November 2026 we did, and
our internal crates are published too. In December we argued that their public items also have callers, which are our other crates.
The strongest reason today is another one. A lint reports an item in the
crate that defines it, never where it is offered to users again, as `grounding@knowledge-architect@lints-on-a-facade` shows. So the
internal crates have to be covered too.

Nobody had been misled by missing documentation. Whether the lints improved ours, or only produced text to satisfy them, nobody has looked at.

## How should a test look at a message? `subject:tests-compare-the-finding-before-its-text`

### Look at the finding first

A check returns findings, which are Rust values. The owner asked in December 2026 that this be the main way for a test to see
what was found, and "not to capture an stdout or similar". Which finding was raised, where, and about what, is in the value.

The wording belongs to nobody but us. "Repair text exact contents of knowledge architect are never considered stable
consumer interface", the owner added, and asked that projects with an extension never pin it.

### Then a fragment that only the right text holds

Some mistakes are in the text alone, such as a message that names the wrong repair. Look for a few words that this text holds and that the text for
the neighbouring case does not. The rest can then be reworded without touching the test.

### Compare the whole text when something must be missing

Sometimes the point is that a message does not say something. A repair must not name a cause it cannot know, or offer a form that nothing
checks. Words that you search for and do not find prove little, because the wrong text may use others. Compare the whole message there.

The same doubt applies to every `!text.contains(…)`. It goes on passing when the wording changes. We have about 425, and
nobody has judged them.

### Paths in a message

Several of our failures on Windows came from tests that expected `/`. Which paths we print with `/` everywhere is in
`design@knowledge-architect@printed-paths-with-slashes`.

- `relies-on` `design@knowledge-architect@printed-output-internal-unless-named`

## Can my Git settings or a hook change what the tests do? `subject:tests-apart-from-the-callers-git`

Not on Linux and macOS, when Cargo starts them. Our tests make small repositories and run Git in them, and what you have set for Git used to reach them.

### They once wrote into the contributor's repository

`git rebase -x 'cargo test' main` is an ordinary way to try each commit of a branch. In a linked worktree, where all work happens here,
Git passes the location of that worktree to the command in `GIT_DIR`. It then takes precedence over the directory a test
works in. See `grounding@version-control@variables-git-sets-for-commands`.

We tried it on a throwaway clone on 24 December 2026. One test program filled the index with its own files, added a tag and set `core.bare`, and wrote `user.name = fixture` into the
configuration that all worktrees share. The mutation tool had damaged the real repository in the same way in November. About 40 of the 59 places that start Git in
our tests did not guard against it.

### One script stands before every test

`path@knowledge-architect@.cargo/config.toml` tells Cargo to start programs through `path@knowledge-architect@.cargo/run-apart-from-git.sh`. For a test it removes
the variables that begin with `GIT_` and sets aside your own Git configuration. A new test needs nothing for it. We chose this over a guard at each place because the next test would
forget it. The whole suite now passes from `git rebase -x` and leaves the clone as it was.

- **A program started by `cargo run` keeps its environment.** `cargo klarch check --staged` in a hook has to read the index that Git names.
- **Your settings are set aside as well.** Signing commits with a key that is locked made 162 tests fail, and `rebase.updateRefs`, `merge.conflictStyle = zdiff3` and
  `status.showUntrackedFiles = no` a few more. CI has no such settings and never told us.
- **That can hide a defect.** One of those failures came from a real one, repaired since. If a command has to work under a certain setting, set it in the test's own repository.
- **Not covered.** Windows, and a test program that you start without Cargo. Several older helpers still remove the variables themselves.

A trial project inside this checkout gets the script too, since Cargo reads the configuration of the directories above.

### Keep `TMPDIR` outside every project

Tests create projects in the temporary directory, and `init` refuses to work below another Cargo project. With `TMPDIR` inside a slot or a scratch directory of the pool, 60 tests fail. Most say that
Cargo.toml exists.

### Another project's tests are protected by the gates and by `mutate`

They do not have our script. The gates remove the variables that name a repository, per `design@gates@gates-drop-git-repository-variables-and-rustc-bootstrap`, and `mutate` does the
same for the command it runs. Both also remove `GIT_INDEX_FILE`. A plain
`cargo test` in a hook still passes them on.

- `relies-on` `grounding@version-control@variables-git-sets-for-commands`

## Where may a test write, and who cleans up? `subject:scratch-removed-by-a-guard`

On the owner's machine `/tmp` is held in memory. By 7 November 2026 our test runs had left 78,558 entries there. The table of files
filled up soon after, and builds of every session failed with "No space left on device". A mutation run took one such
failure for a mutation that had been caught. One test also left an endless `sh` at every run, which removing its directory would not have ended.

### Give each test its own directory, and let a guard remove it `principle:test-scratch-lifetime`

Hold a `tempfile::TempDir` in the test or its fixture until the last use. Removal at the end of a test is skipped
when an assertion fails. A guard is dropped then too.

- Name it with the prefix `klarch-`, so that a leftover can be recognised. That alone does not show that nobody uses it any more.
- Never put a guard in a `static`, since it is never dropped.
- Close the files in it before the guard goes. Windows can refuse to delete an open one, and nothing reports that.
- Put a build in a directory under `CARGO_TARGET_TMPDIR`, which is on disk, and hold a guard there as well.
- End the processes you start. A guard knows nothing of them.

### What Clippy notices

It refuses `std::env::temp_dir` and the two calls that make a directory without a name, in
`path@knowledge-architect@clippy.toml`. It does not see whether the guard lives long enough.

A run that ends, passed or failed, leaves nothing on Linux. We tried both. On Windows, eight slow test programs were run
four times on 25 December 2026 (run 51724385365) and left no `klarch-*` in the temporary directory. All of those runs passed.

### A killed run leaves its directories, and nothing sweeps them

`tempfile` cannot act when the process is killed. On 24 December 2026 stopping a run with Ctrl-C left 32 directories, 39 MB together. Killing the test that builds a new
project left 223 MB in target/tmp, and its compilers went on for a while.

The owner decided against a sweep, with a figure of about 45 MB for a killed run before them: "I just think the logic of doing a sweep on
leftovers from killed run is not worth the extra hassle of the implementation." Delete them by hand when no test is running. We had looked at crates that sweep, and what they do is in
`grounding@knowledge-architect@what-temporary-directory-crates-remove`.

### `tempfile` is for tests alone

`testing` and `mutate` are built into other projects, so neither they nor what they use depends on it outside tests. An agent
chose that in November 2026, and we know of no harm that the dependency would do. The one place that needs a directory, a run of `mutate` with a patch, puts it in its recovery record. There
`restore --discard` finds it after a kill, which `tempfile` would not offer.

- `relies-on` `grounding@knowledge-architect@what-temporary-directory-crates-remove`

## How do we know which checkout a program was built from? `subject:a-build-is-tied-to-its-checkout`

In September 2026 a reviewer built their worktree into the target directory of the main checkout. The checker there
then reported 57 problems in files nobody had touched. It was running the reviewer's code. Finding out took a bisection, and
it happened again.

### Cargo does not notice

Two checkouts of one package look the same to it, so it runs whatever was built last, without a word. See
`grounding@knowledge-architect@shared-target-directory`.

### Every build reads the path of its checkout

`path@knowledge-architect@.cargo/config.toml` sets `KNOWLEDGE_ARCHITECT_CHECKOUT` to the root of the checkout. Each library reads it, and so does each program or test
of a package that has none. Cargo tracks what a crate reads this way, and builds again when it differs. A build script
would have to read the variable itself. Naming it in `rerun-if-env-changed` runs the script again without compiling it. We have none today.

The entry needs `relative` and `force`. Without `force`, a Cargo started by one of our programs keeps the value of the checkout that program came from. In a worktree
below another checkout, Cargo merges the two configurations, and the outer one can hide a missing `relative`.

### What it costs, and whether we still need it

Each switch between two checkouts that share a target directory builds our crates again, 11 crates in 13 to 21 seconds. A checkout with its own directory pays nothing.

Since December 2026 every slot and worktree has its own, so nobody shares by default. It still happens. On 18 December an agent pointed a worktree at the
target directory of the main checkout to reuse its dependencies, which was safe because of this. We have seen no foreign build since 4 October.

### Where it does not reach

It holds for a Cargo started inside the checkout it builds. With `--manifest-path` from another checkout, Cargo uses the value of the place where it
was started, and can run the wrong program as before.

`design@check@a-foreign-build-is-refused` is a second guard for `klarch`. `cargo x` and the tests have only this one.

- `relies-on` `grounding@knowledge-architect@shared-target-directory`

## What is in `target/`, and who may delete it? `subject:target-directory`

Everything in it can be made again, except what a gate printed when it failed at random. That makes it safe to delete, and it can cost someone else a long build. Copy a log
out of target/gates/failed/ first if you still need it.

### What puts something there

| Place | What it is |
| --- | --- |
| target/debug and target/release | Cargo's builds. Tests and Clippy use the first, `cargo x` and `cargo klarch` the second. |
| target/tmp | What tests build, up to about 220 MB while one runs. A killed run leaves it there. |
| target/gates | The complete output of each gate, replaced at the next run. In failed/ the last five failures of each gate. |
| Anything else | Files that a session put there, since Git ignores the directory |

Do not keep the only copy of anything there yourself.

### Each checkout has its own

Leave `CARGO_TARGET_DIR` unset. Every slot and feature worktree then builds in its own directory. If two shared one, a build in the first would
make the second wait, since Cargo locks the directory, and every switch would build our crates again. An absolute path in that variable also
makes a compiler cache useless, per `grounding@knowledge-architect@compiler-cache-key`.

The cost is disk. In December 2026 single slots held 18 and 23 GB. `design@worktree-pool@slot-persistence` explains why we accept that.

### Whose is it to delete?

| It belongs to | Who may delete it |
| --- | --- |
| The checkout you work in | You, with `cargo clean`, while nothing else runs there |
| A slot you hold | You. The next holder then builds from nothing, so do it only when the build is broken or disk is short. |
| A free slot | Anyone, with `cargo klarch worktree prune --slots-only`, which removes the whole slot. See `design@worktree-pool@prune-removes-old-slots-and-reports`. |
| Another session's worktree | That session. A build may be running, and its programs would disappear. |

This table follows from the rest of the page.

Why a project has to ignore `target/` is in `design@worktree-pool@build-output-is-ignored`.

- `relies-on` `grounding@knowledge-architect@shared-target-directory`

## How far do we optimise a development build? `subject:dev-builds-optimise-only-dependencies`

Dependencies at level 1 and our own crates at level 0. `cargo x` and `cargo klarch` are release builds and are not
concerned. Debug assertions stay on.

### The question is how long one iteration takes

An iteration is an edit inside a function, the build of the tests and one run of them. The owner had seen a run of the tests go from
153 to 24 seconds in another project, by optimising it. They proposed the same here in December 2026, and measuring changed the plan. They explained the difference:

> This optimized dev build is worth it when the test suite holds heavy work done in rust code, such as thaum does, while here it is a
> lesser part of the work done during test suite, and probably won't grow in share, since planned crates such as rewrite would probably end
> up with most of their work being spawning git subprocesses.

### Dependencies, always

An edit here never rebuilds them, so they cost once and help every run. The owner thinks "Probably, it is always worth it to ask for deps to be
built with some optimisation, since we don't rebuild them all the time".

| | Everything at 0 | Dependencies at 1 |
| --- | --- | --- |
| One iteration, quiet machine, 1 December | 31.5 s | 26.6 s |
| First build, the same day | 8 to 9 s | 11 s |
| Processor time of the tests, busy machine, 24 December | 378 s | 339 s |
| Processor time of the first build, 24 December | 132 s | 239 s |

So the gain is real and small. Level 2 was no faster to work with in December. A single run on 24 December had it level with 1, which settles nothing.

To step through a dependency in a debugger, see the comment in `path@knowledge-architect@Cargo.toml`.

### Our own crates, an open choice

| | At 0 | At 1 |
| --- | --- | --- |
| One iteration, at the 0.12 release | 33.5 s | 30.0 s |
| The Linux job in CI, with a warm cache | 251 to 253 s | 306 to 365 s |
| One iteration, busy machine, 24 December | 77 s | 67 s |
| One iteration, 25 December, three of each in turn, with other work on the machine | 48.3, 49.8, 48.0 s | 52.2, 50.1, 49.3 s |
| One iteration, quiet machine, 29 December, three of each in turn | 55.3, 55.4, 55.1 s | 53.7, 51.4, 51.4 s |
| The Linux job in CI, 29 December, with a warm cache | 239, 269, 244 s | 406, 417 s |
| The same job without a cache | 340 s | 525 s |

CI builds our crates again at every run, so there optimisation costs more than it saves. The two measurements point in opposite directions. We kept 0
as the default because nobody could rank them. The owner found the gain on an iteration "not very substantial" and the choice "a bit hard to
rank", because every mutation we try is an iteration too. By these figures, between 15 and 50 iterations for each CI run would make up for
it, and we do not know how many a branch takes. Two weeks after the remark above they expected the reverse:

> our test suite is only going to grow more expensive overall, so switching to W is probably going to end up winning on both CI and local
> iterations at some point.

W was our own crates at level 1. It also makes the first build longer, 139 against 65 seconds on 24 December, which every new slot pays. Switch when an
iteration is shorter by more than the spread between runs and the Linux job with a warm cache is no slower.
The first holds on a quiet machine, by 3 to 4 of 55 seconds. The second fails by far, and by more than in the earlier row, so our crates stay at 0. The row of 25
December shows no gain, perhaps because of the other work on that machine.

### Measure it again

At each release, as `path@agent-config@release.md` says.

1. Use a checkout and a target directory for each setting, with `CARGO_BUILD_RUSTC_WRAPPER=` to turn a compiler cache off.
2. Choose the setting with `CARGO_PROFILE_DEV_OPT_LEVEL=1` in the environment. Some tests start a Cargo of their own, which does not see an option
   given to the outer one. The inner build then starts over, and one test program seemed to take 62 seconds in place of 5.
3. Edit inside a function, for example `reference` in `path@model@src/resolver.rs`. Touching a file measures nothing.
4. Time `cargo test --workspace --no-run`, then `cargo test --workspace --no-fail-fast`. Repeat, and alternate the settings.
5. On a busy machine compare processor time. Waiting time varied by a factor of two between runs of the same setting.
6. For CI, run the gates on a branch of its own with and without the variable, each with its own cache, and once more for a warm one.
   A step before the cache step of `path@knowledge-architect@.github/workflows/gates.yml` can write the variable to `$GITHUB_ENV`. The cache then gets a key of its own.

The level is not the only thing to work on. On 24 December the test that builds a new project took about 21 of the 68 seconds whatever the level,
and it runs alone. See `design@testing@new-project-built-by-a-test`.

What we tell other projects is `design@methodology@workspace-opt-level-measured`.
