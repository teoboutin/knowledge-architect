# Testing over whole projects

Most of this crate is our own test suite, which is never published. It runs our tools over small
complete projects, which we call mocks. The published part is a few functions for the
authors of extensions. Why the two share a crate, and why no crate depends on it, is in
`design@knowledge-architect@testing-crate`.

## Where does a new test go, and over which project? `subject:binary-tests-in-testing`

A test over a mock goes through the manifest, the list of files and every phase, as a user's run
does. A rule can be right about a piece of text and still never reach the file.

### Put the test where it finds what it needs

| What the test is about | Where it goes |
| --- | --- |
| One function, with made-up input | Beside the function, in its own crate |
| What a command found or did in a project | Here, by calling the library and comparing the values it returns |
| What the program prints, its exit code or its arguments | Here, by starting `klarch`. See `design@testing@nested-cargo-builds-the-binary`. |
| The program without a mock, such as `klarch init` | In `cli`, where Cargo hands a test the program |
| `gates` and `mutate` | In those crates. Their tests need nothing of `klarch`. |

The second row holds because a finding is a value that says what was raised, where and about what, while its wording may change, per
`design@knowledge-architect@cause-text-by-fragment-unless-absence`. The owner asked on 7 December 2026 that a test look "at the list of Findings", and
"not to capture an stdout or similar". They drew the limit on the other side too, as our plan of November 2026 quotes them. A test of "an
internal that would have no observable effect to a public consumer" does not belong here.

One case can be tested both through the library and by starting the program. Compare the values in the first, and start the program only if it
prints something, or exits in a way, that no other test shows. In December 2026 `path@testing@tests/binary.rs` held 15 cases that were
compared as values elsewhere, and four of them were worth keeping.

Cargo makes a program of each file directly in tests/. It is linked separately, and it asks Cargo for `klarch` again. When such a file
grows long, divide it into modules with `#[path]`, as binary.rs and `path@testing@tests/check_outcome.rs` do.

### Is it worth a test?

Our earlier instructions asked for a test of every claim. The owner wrote of them, "overall the requirement of testing claims tend to produce excessive tests I believe. In
particular when the claim is "manufactured", then agents are encouraged to write a test that pins a manufactured claim." Their examples are a test that an item just added to a
hardcoded list is in the list and, worse, one that the code contains a certain line. "This is not "critical", but it is a waste. Such a claim is checkable
by reading, and would probably also be caught by other more integrated tests."

Nor does each test need a mistake that it alone would catch. "the test suite should not be expected to have exactly one test per possible mutation", they wrote, above all where
one driver and one check run over many scenarios of real use. `design@methodology@choosing-verification` explains how to find a mistake worth a test.

### Choose a mock by what it shows

They are in `path@testing@tests/projects/`. The comment at the top of each manifest says more.

| Mock | What it is for |
| --- | --- |
| `core` | The smallest project that passes. Copy it and add what the test is about. |
| `minimal` | Passes too. Shows what is walked, what is excluded and what the listings give. |
| `dirhome` | Passes too, with its goals and issues split into directories, and plans with their material |
| `planted` | Holds the defects that the last phase reports |
| `unsound` | Holds the defects that stop a run before the last phase |

Plant nothing in the first three. A test asserts that they have no finding. Make an unreadable file, a link or a
nested repository in a copy.

### Change a copy, and stage what you changed

`Sandbox` copies a mock into a repository of its own, with its handbook. The tools read Git's list of
files, so stage again after an edit or a deletion. Use its helpers to run Git. A suite started by a Git hook
inherits variables that point to the outer repository, and our tests once wrote into its index. The copy goes when its guard is
dropped, per `principle@test-scratch-lifetime`.

### Show that a silent case was looked at

A file with nothing wrong raises no finding, and neither does a file that is missing. In December 2026 we deleted each of
the 184 files of the mocks in turn and ran 17 of our 27 test files, those that read the mocks most. For 28 deletions no test failed, though one of the other ten
might have. Some of these files only filled out the project. Others held text that no check may
report, and the tests about them could not have failed. Assert that the text is there and that the run read the file.

A count hides mistakes too. The defects of `planted` were once compared by their number, and one lost and one gained cancelled out. The table
in `path@testing@tests/checks_over_mocks.rs` is now compared whole, so a defect listed there needs no second test that
says the same.

### Keep the mocks in the format that projects use

From 19 to 23 December 2026 every mock used a setting that let a project keep records of version 0.12, so nearly every test ran on a format
we were about to drop. `principle@migration-by-hand` tells what followed. Converting them then emptied one test, which went on passing until someone
broke the code on purpose.

When a setting lets projects keep an older form, ask which mock covers a project without it. A test about upgrading makes the old form in
a copy.

## How do tests run `klarch`, and what should replace that? `subject:nested-cargo-builds-the-binary`

Many tests start the program once for each case, because most commands print as they work.

### Most of them should run inside the test process `tag:implementation-gap`

On 14 December 2026 the owner called the present state "a significant architectural issue". With parsing in a function and
a run that prints nothing, the program would be "a shim around those functions". We could then trust it, or "just do a few smoke tests" of it. They expected
this to "save a bit of test time already". Starting processes takes much of the time on Windows.

So most tests should move, with a few that start the program. The owner put it off until after the release of 0.13. The commands of the checker, of `query`, of the worktree pool and of `transcript` already return what they found, so a new test can call
the library. The other commands still print, and what goes to stdout cannot be read from inside the test.
`issue@testing@a-test-of-what-klarch-does-runs-the-built-binary` has the figures and what is in the way.

### What can run inside it today

`path@cli@src/klarch.rs` has a function that parses a list of words and one that runs the command over a given directory. The
program calls the same two. The directory is an argument because all tests of a process share its working directory. The
directory given to `init` or `new-component` starts at the given one too. A message file for `history` still starts at the
working directory of the process, so a test has to give an absolute path.

A command that refuses returns its reason as a text, and `refusal_in` in `path@testing@tests/support/mod.rs` hands that to a test. A test that also has to see
that nothing was printed still starts the program, unless the command is one that prints nothing itself.

The tests of `transcript` give the words of a command line to `transcript_in` in `path@testing@tests/transcript_fixtures/mod.rs` and compare the text
that the program would print. One test runs a dozen of these command lines in the program as well and compares the two. That kept the
assertions as they were, since how these tests could be simplified is still to be discussed with the owner, per
`issue@testing@our-tests-are-slow-on-windows`.

### A few tests will still need the program

A value returned by a function does not show the exit code, a reader that closes the pipe, or a missing Git. Neither does it show that the findings get
printed. We removed that line from `commits` as a trial, and only three tests with another purpose noticed. One of the ordinary tests now does.

### Today the first test asks Cargo to build it

Cargo gives the path of a program only to the tests of its own package, as described in
`grounding@knowledge-architect@program-of-another-package`. So the first test that needs `klarch` runs `cargo build` and takes the path
from Cargo's answer. We used to work out the path. With another build target configured, the tests then ran an older program and passed. An error put into the source on
purpose survived 198 tests.

A program that does not compile now fails these tests instead of the build. In a mutation run that looks like a mutation that was caught. Give
`cargo x mutate` a build command that builds `klarch`.

These tests used to be in `cli`, because we believed that they could run nowhere else. The owner answered, "maybe thaum testing should also centralise the tests of cli that need mock
projects", as our plan of November 2026 quotes them, and we took that to mean this crate. We then tried it and saw that a test can build the program itself. The two shapes compared both kept the mocks here. Nobody has weighed keeping these tests in `cli`, where Cargo
provides the program, with the mocks read from here.

- `relies-on` `grounding@knowledge-architect@program-of-another-package`
- `relies-on` `design@knowledge-architect@a-typed-command-returns-its-outcome`

## Why does one test build a whole new project? `subject:new-project-built-by-a-test`

A project written by `klarch init` has code of its own that calls our gates and our program. When we change those and
forget the template, only a build of the result shows it. `path@testing@tests/scaffold.rs` creates a project, builds it and
runs `check` in it.

### It is the most expensive test we have

It compiles everything from nothing, and used about three quarters of the processor time of the whole suite. We now build it without
optimisation, which more than halves the wait. We ran it twice each way on 24 December 2026, on a workstation with 32 threads that was busy with other work.

| Build | Wait | Processor time |
| --- | --- | --- |
| Optimised, as before | 12 and 14 s | 156 and 165 s |
| Not optimised, as now | 6 s | 32 and 33 s |

A reviewer measured about the same. On GitHub's Windows machines the test program took 24 to 40 s on that day.

It stays in the ordinary suite while it takes at most 60 seconds on the owner's workstation. When that limit was set, the test took 36 to 42
seconds there. We found no reason for the figure. Beyond it, ask the owner where the test should run. The one improvement they saw was "running it only at release".

### It uses our Cargo.lock

On 10 December 2026 crates.io withdrew a version of `serde`, and this test failed on every branch. A project without a lock file cannot choose
a withdrawn version, and the next one was not on the machine. The test now copies our lock file. Cargo builds a
withdrawn version that a lock file names.

So the test builds what we already use. A new user gets the newest versions, and it cannot show a problem with those.

## Why does nothing check the citations in our test files? `subject:test-files-outside-the-walk`

The manifest of this repository leaves `path@testing@tests/` out of the walk. The mocks are other projects, with defects made on purpose. The
test files are a different matter.

### Their strings look like citations

The checker reads strings in Rust code. It makes an exception for its own source, and `klarch` does not contain this crate. When the tests moved here, four files gave at least 50
findings, none of them about a real citation. The owner chose the quickest way out, and doubted the rule behind it. Their words survive only in our plan of November 2026:

> take the easiest to implement solution here. I want to reopen a discussion later on whether literals in code should even ever be considered for
> linting and for anything else that is being scanned. This is just weird I think.

So this is a stopgap. `issue@model@string-literals-in-code-may-not-need-reading-at-all` keeps the discussion open.

### A citation in a comment can go stale unnoticed

A review in December 2026 found several. When you remove or rename a subject, search these files for it.

## What does the author of an extension need from us? `subject:testing-an-extension`

A project can add checks of its own to the checker, and testing them needs the same tools as testing ours. So these are published. The crate documentation has
the example and the advice. We know of one project that uses it.

### Their tests should fail for their own mistakes

That project's mocks held defects that our checker reports, and its tests compared our wording. A change in our checks could then fail its suite with
nothing wrong in the extension. So we advise planting only what the extension reports, looking at its findings alone, and never comparing our text.

### Following the example has to work

In December 2026 we wrote an extension with nothing but the documentation. A mock took five attempts, since nothing said
which files it needs. The example ended by asserting an empty report, which a mock without a handbook does not give, and which a mock with one would
lose at the next release that changes a page. The documentation now names four files and compares the extension's own
findings. `path@testing@tests/extension_author.rs` runs such a mock.

### An author has to keep a mock's handbook current by hand

Our own tests publish the handbook into each copy, with a helper that is not in the library. Nobody has asked for it.
