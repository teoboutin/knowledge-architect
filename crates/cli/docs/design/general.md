# The commands

How the command line is built, and why.

## The commands are a library module, so a binary that registers extensions offers them unchanged `subject:the-commands-are-a-library-module`

The commands and the code that parses and dispatches them are a module of this crate's library rather than of its binary. A binary that registers extensions
flattens the command enum into its own and adds the commands of its extensions beside them, so each command keeps one
spelling, one set of arguments and one exit-code contract in every binary. `klarch` is that module with no extension
registered. Pass `mcp` its launch inventory per `design@cli@server-binding`. How `init` and `history` reach a binary's dispatch is `design@cli@init-is-handed-over-before-a-project-is-located` and
`design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`.

A binary crate cannot be depended on, so a command set held in `klarch`'s binary would be copied into every binary that
registers an extension, and the copies would drift.

Handbook generation substitutes the project's declared invocation into
shared instructions. For instance, a project can invoke `show register@goal`
through a Cargo alias. The generator changes the command prefix and
leaves the subcommand and arguments in place. If an extension binary
changed their spelling, the generated instructions would fail in that
project. Likewise, a caller interpreting an exit code needs the same
meaning whichever binary supplied it. See `design@check@declared-command`.

The helpers an extension's own commands need from a run, such as
assembling a complete working tree, are public in the same module for the same reason.

Keep the dispatch rules in `cli::Embedding::dispatch`. A standalone
binary, a generated maintenance binary and the compiled extension example
used to repeat the exceptional cases. A new command with its own startup
requirements could compile in every binary yet work only in the one whose
dispatch changed. The host supplies its build inventory, extensions and
the arguments preceding a klarch command in that executable. An alias
used to invoke Cargo need not be available to a running binary.

- `relies-on` `design@check@declared-command`

## A binary hands `init` to `cli::init` before it locates a project `subject:init-is-handed-over-before-a-project-is-located`

`init` creates the project the other commands locate. Shared dispatch
calls `cli::init` first. The ordinary `cli::run` path requires a manifest
and would therefore refuse initialization where it is needed.

## A binary hands `history` to `cli::history` where no manifest of the repository is found, before the refusals `subject:history-is-handed-over-where-no-manifest-of-the-repository-is-found`

Shared dispatch calls `cli::locate_typed` and hands `history` to
`cli::history` where `cli::history_without_manifest` answers `true` for
what it found: no manifest, a manifest whose root lies above the top level of the git work tree the working directory
is in, per `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`, or a working directory in no work tree,
which `cli::history` then refuses with its reason; and `true` while `GIT_INDEX_FILE` is set, asking git nothing, since
`cli::history` refuses the variable before any git runs, per
`design@history@every-command-refuses-the-index-file-variable-at-the-entry`. Otherwise `history` goes through the
refusals and `cli::run` like every other command. `cli::history` refuses a build from another checkout over the top
level of the repository the working directory is in and calls the history crate, so a binary links that crate through
`cli` alone and the setup snippet gains no dependency; the rival, each binary calling the history crate itself, adds
that dependency to each project's maintenance crate and a copy of the refusal to each binary. `cli::history` passes no hook, so the run
regenerates nothing outside a project; `cli::run` passes the adapter that regenerates a commit's
generated files that
`design@check@check-publishes-the-generated-files-of-a-commit` publishes, in `cli` per
`design@knowledge-architect@history-crate`. A binary that handed `history` over in `klarch`'s main alone would
refuse it with no manifest in every other binary, since each flattens the same command enum, per
`design@cli@the-commands-are-a-library-module`.

- `relies-on` `design@check@installed-binary-version-check`
- `relies-on` `design@cli@the-commands-are-a-library-module`
- `relies-on` `design@history@every-command-refuses-the-index-file-variable-at-the-entry`

## A manifest whose root lies above the git work tree's top level is no manifest of the repository for `history` `subject:a-manifest-above-the-work-tree-is-another-repository-s`

`cli::history_without_manifest` counts a manifest for `history` only where its root lies in the git work tree of the
working directory, at or below its top level; one above it is another repository's, such as the project that holds a
repository of its own in its directory, a submodule included, whose work tree has its own top level,
measured with git 2.53.0: in a submodule's directory, `git rev-parse --show-toplevel` names that
directory. The run then proceeds as with no manifest. `[project] base` names
a ref of the manifest's own repository, and the pin guards the outer project's records, none of which the inner
repository holds. The rival, any manifest found governs, reads in the inner repository a base that names a ref of
another repository, and refuses its commands for a pin of records it does not hold.

## The typed forms of the search for the manifest sit beside `Manifest::find` and `cli::locate`, which keep their signatures `subject:typed-forms-beside-find-and-locate`

The typed forms `Manifest::find_typed`, `FindError` and `cli::locate_typed` sit beside `Manifest::find` and
`cli::locate`, which keep their signatures, and tell no manifest, `NotFound`, from a manifest found but unreadable or a
working directory that cannot be read, `Unreadable`, which is refused like any command. A second walk for the manifest
file at each site could disagree with the one `Manifest::find` makes. The rival, the two functions changed to answer
`FindError`, breaks the build of every extension binary whose `cli::locate().and_then(...)` closure answers a `String`
error.

## A command of klarch is parsed in this crate, and its logic takes a domain's types `subject:command-parsing-home`

This crate is the nearest the binaries among those every binary offering these commands depends on, per
development guidance, as `klarch` and an extension's own binary both depend on it,
per development guidance, so each command keeps one spelling. Each command's logic is a typed function of the crate that holds it, with no clap
type in it, or is assembled here from those functions, so those crates' APIs hold no type of the parser and a major version of clap changes none of them, and the decisions about the whole interface,
`design@cli@exit-code-ladder` among them, have one home.

The
nearest rival, each domain crate parsing its own commands, flattened by this crate, puts clap's types in each crate's interface. The cost accepted: each new command touches two crates. `gates` and `mutate` keep that shape, since
the binary that offers them is each project's own maintenance binary, which no shared crate sits above.

## Every command's arguments are declared through clap, and every binary tests its declaration `subject:arguments-parse-through-clap`

When clap already refuses an input, a binary test cannot exercise the same
refusal inside the tool. Call that check in process or supply the value
through another route such as a name obtained from PATH.

The commands are a clap `Subcommand` enum, `knowledge_architect::cli::Command`, and a binary that registers extensions
flattens it into its own derive, per `design@cli@the-commands-are-a-library-module`. So clap is part of this crate's
public interface, and a binary built on it parses through clap too.

These binaries run blind, as gates: the caller reads the exit code and not the output. An unknown
flag or an invalid combination that is ignored lets a gate pass on a check it did not run, so each
has to be a refusal rather than a no-op. A hand-written parser refuses only the combinations its author
thought of. With clap, an unknown argument is refused by default, and exclusivity is a
declaration (`conflicts_with`, `requires`, `ArgGroup`) that a test checks as a whole.

**Each binary tests its own declaration**, with clap's `Command::debug_assert`, and asserts that
an unknown argument is refused. A declaration is checked only by such a test: clap finds a
malformed one at the first invocation that reaches it, not at build time.

- `relies-on` `design@cli@the-commands-are-a-library-module`

## A refusal by arguments is tested by one argument a command does not declare, over every command, and no test is built to detect every breach `subject:a-refusal-by-arguments-is-tested-by-one-undeclared-argument`

Tests in `path@testing@tests/binary.rs` show the rule of `design@cli@a-refusal-by-arguments-writes-nothing`
on the commands they give it to, an argument a command does not declare over every command the
declaration holds. No test is built to detect every breach: one undeclared argument per command over a
mechanical test that detects any breach, the owner ranking the effort such a test costs above what it
would detect, which no goal ranks.

- `relies-on` `design@cli@a-refusal-by-arguments-writes-nothing`

## Return the same view to a resuming reader `subject:grounding-pages`

An MCP response may exceed the client's context budget. Preserve the last
operation result and the last journal result separately for the connection.
Bind the cursor to the content and the position in that edition. A page
request reads the saved result even when other workers have finished
since the first call. Repeating an action just to get its next page could
launch additional paid workers. If the connection is lost, locate the
operation and inspect it again.

## Use one request and response across CLI and MCP `subject:workflow-interface`

Expose tasks through clap and [MCP tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools).
Use explicit purpose, assignments and provider selections. Neither client
metadata nor the checkout identifies a user's intent. Feed both inputs to
the same operation. The CLI prints the result. MCP returns bounded pages
with structured status and continuation. Include the same envelope as text
for clients that ignore structured results. Bound echoed diagnostics and
signal truncation. An operation that returns a worker question has
successfully delivered information that still calls for judgement.

Serve one sequential [stdio session](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports).
Require initialization and a fresh request id for a tool call. Retain
fixed-size id digests until EOF. Reject incomplete or oversized frames as
a whole so a suffix cannot authorize a launch. Keep responses on stdout
and diagnostics on stderr. A disconnect can lose delivery after dispatch.
Use `operation list` and `operation show` after losing a response.
A disconnect or cancellation notification cannot prove absence.

- `relies-on` `design@cli@grounding-pages`

## Dispatch from the invoking build `subject:operation-host`

On Linux each process starts its immediate successor through
`/proc/self/exe` with the embedding program's command prefix. A path
resolved at submission can name a different build by the time capacity
becomes available. A project can rebuild its maintenance binary during
a batch. In a generated project, replacing the executable on disk while
one controlled worker occupied the only place still allowed the next
worker to start through the original embedded command.

Separate submitting a new operation from recovering a known one. Two
identical questions may be intentional independent investigations.
Discover recent requests after losing a response. A wait, a lookup or
paging a result must never authorize a launch. Keep the most recent
operation response available for MCP paging so that a later arrival
cannot move the boundary between pages.

A register partition reads the invoking working tree. A worker
inspects a concrete commit that can differ from that tree. State both
sources in the assignment. Preview the distribution before dispatch
and offer a fingerprint over the resolved jobs, including their input
digests. A caller can require that fingerprint at launch when the
selection must stay fixed, or submit the current selection directly.

### Which evidence can the investigator use?

An investigator reconstructing a decision may need the owner's actual
words. Another investigator forming an independent judgement of the
same proposal could be led by seeing the discussion. Offer searches
the review journal helper on request. Reviews retain it by default.
The choice supplies a route to evidence, without guaranteeing that
a transcript exists or isolating a worker from other sources.

Tell the caller and the worker about the same resources. For example, if
the launcher cannot identify a session, the default view starts empty.
Say so in preview so the caller can select material explicitly.
An identified session alone cannot establish that the transcript
exists or that another session never discussed the question.
Describe provider settings without promising a successful web lookup.
List selected inputs separately because they can change at follow-up.

Bind the helper choice into the preview fingerprint. Take the journal
and native transcript cutoffs at launch because activity can continue
after the preview. Keep those initial boundaries across follow-ups.
The worker can explicitly request newer evidence where appropriate.
See `design@orchestration@coordinator-recovery` for delivery.

## Name a worker's cost and access on every route that can launch one `subject:launching-routes-say-so`

The help of `operation start`,
`operation continue` and `operation recover` and the descriptions of
the matching MCP tools state that the call can launch paid workers that run
shell commands and edit a leased slot, which release discards. A client
approving a tool call sees its description, and a shell user sees the help.
Both surfaces carry one request per `design@cli@workflow-interface`, so
both carry the notice.
Tool access cannot establish authority to incur a particular cost, so the
rival, a permission system or a mechanical block on nested dispatch, is
declined and the consumer provides isolation, per
`design@methodology@routine-tool-permissions`. Adoption guidance explains
the same costs under `design@methodology@worker-lifetime-delivery`. The help of `worktree take`,
`release` and `prune` states that a released slot's contents are discarded,
since the first take or eligible prune after an upgrade can discard old
work immediately. One constant appends the notice to the launching tools,
and a test compares both surfaces with an independently written list.

- `relies-on` `design@cli@workflow-interface`
- `relies-on` `design@methodology@routine-tool-permissions`
- `relies-on` `design@methodology@worker-lifetime-delivery`

## Revalidate a live server before each operation `subject:server-binding`

A binary forwards its complete library, package, checker and extension
inventory to the MCP entry point. The ordinary command runner lacks the
library paths needed by `design@check@a-foreign-build-is-refused`.
Discover the project and apply that check and
`design@check@installed-binary-version-check` at startup and on each call.
Bind the executable path and SHA-256, canonical checkout and Git common
directory with open directory handles, branch or detached commit, and
manifest bytes. Paths alone can survive a replacement clone. Compare
the same declaration used to configure the operation. Reconfigure
extensions on each accepted call. An extension must reserve stdout for
the server and replace prior resolution state.

Changes to the declaration or binding require restarting the server.
Same-branch development can advance HEAD. Each operation still owes
its own evidence checks. Hashing the executable costs a read per call
but detects a rebuild with the same package version and path. Source
changes awaiting a rebuild are outside this guarantee. A host that
locks the executable may require stopping the server before rebuilding.

- `relies-on` `design@check@a-foreign-build-is-refused`
- `relies-on` `design@check@installed-binary-version-check`

## Distinguish a negative answer from a command or output failure `subject:exit-code-ladder`

| code | meaning |
| ---- | ---------------------------------------------------------------------- |
| 0    | the command ran, and its subject is in order                           |
| 1    | the command ran, and reports a negative answer about its subject       |
| 2    | invocation, input or output failure |

Argument refusal happens before any writes. A failed write to stdout
also exits with 2 and can follow a completed operation. Check the
destination before retrying an operation with side effects.

This binds every command of `cli::Command`, in every binary that offers it, per
`design@cli@the-commands-are-a-library-module`. A command that answers several candidates in one
run, as `id` does, answers one it cannot read as a candidate with 1, a negative answer about it,
since the run still answers the others. `path@cli@README.md` gives examples of
the three outcomes.

**The third code is what makes the other two mean anything.** It is the code of an invocation that its arguments
refuse, per `design@cli@a-refusal-by-arguments-writes-nothing`. A project runs `check` and
`commits` as gates, in CI and in a session, and reads the exit code without reading the output.
Without code 2, a mistyped invocation or an unreadable input is indistinguishable from a tree
that fails its check, and a gate that treats both as a failure cannot say which one to repair.

A script also needs to distinguish a negative answer
from a check that never ran so it can act on the status alone.

clap supplies 2 for a parse failure, per `design@cli@arguments-parse-through-clap`, so
the boundary costs nothing at the parse. What the ladder costs is that a command routes its own
unreadable-input errors to 2 rather than to the code it uses for a negative answer.

## An invocation of a command of `cli::Command` that its arguments refuse writes nothing `subject:a-refusal-by-arguments-writes-nothing`

An invocation is refused by its arguments when it gives an argument the command does not declare, omits one the
command requires, gives a value the argument's declaration does not accept, or gives a combination the command does
not accept. The refusal comes before the command writes anything, with code 2 of `design@cli@exit-code-ladder`. This
binds every command of `cli::Command`, a later one included, in every binary that offers it, per
`design@cli@the-commands-are-a-library-module`. A command a project adds beside them is the project's, and so is what a
project's own program does with a refusal.

It serves `goal@documentation-stays-consistent`, which asks that contributors detect obsolete,
unsupported or contradictory claims, where a project detects them through gates: a gate that reads an exit code as the verdict must be able to tell an invocation that did not run from a
check that passed. The caller of a refused invocation also knows that the tree is as it was, so it repairs the
invocation and runs it again over the same tree.

The nearest rival is a value or a combination checked where the command uses it, after the command began to write. It
leaves a caller that runs blind, per `design@cli@arguments-parse-through-clap`, with a changed tree behind a code that
says the command did not run. Refusing first costs nothing at the parse: clap resolves the whole command line before a
command is dispatched, and supplies code 2 for a parse failure. A combination the declaration cannot express is refused by `cli::run` before any work, per
`design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`.

Three cases are no refusal by arguments, and the rule says nothing of them:

- a read of the project before the refusal;
- a value the argument's declaration accepts and the command then refuses, or answers negatively, by the state of
  the tree or by what the value names, whatever its code;
- code 2 after a write that failed.

How the rule is tested is `design@cli@a-refusal-by-arguments-is-tested-by-one-undeclared-argument`.
