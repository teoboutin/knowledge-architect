# Exchange with native workers in plain text `##worker-exchanges`

Read the milestone `plan@plans@agent-operations` first. This slice depends on the
lighter methods, revised foundations and repaired conflicts that project foundations lands
in phases 0a to 1. It opens phase 2 alongside the execution slice. That slice supervises
processes, holds claims and leases and reconciles attempts. This slice gives execution a
prepared invocation to run and a decoder for what comes back. It defines what a worker
exchange is, how a native conversation continues and how plain text and files return
to the caller.

## Builds

1. In `path@agents@src/lib.rs` distinguish four identities. An operation coordinates
   the work. A conversation is one worker's continuing context. An exchange is one request
   and the observations answering it. An attempt is one effort to execute that request.
   Identify an exchange by its position within its conversation so callers manage no
   extra object. Each exchange keeps the subject revision, the comparison base when
   relevant, the request and evidence references. Each attempt gets its own temporary
   resources. Rename `WorkerSession` so the type says it collects observations of one
   attempt. The harness owns the model's context.
2. Add a small conversation binding. It holds the harness, an opaque native handle and
   any location needed to resume or inspect the conversation. It records whether the
   handle was only requested or confirmed by the harness. Claude's preallocated UUID
   starts as requested. A Codex thread id is confirmed when `thread.started` arrives.
   Persisting the binding belongs to execution.
3. Replace `Backend::run` with a conversation request. The request either starts or
   continues a conversation and carries the message, the target and the assigned
   environment. Validation returns the inputs, with the provider handle for a
   continuation. Continuing requires a confirmed handle. A handle that is unconfirmed,
   missing or ambiguous yields an error that asks for an explicit recovery choice.
   A replacement conversation is a separate start that carries selected material and
   states where it came from. It never stands in silently for a native continuation.
   A clarification after a malformed reply is a new exchange in the same conversation.
4. In each adapter, prepare an invocation from the request and any preallocated provider
   identity. It holds the program, arguments, working directory, environment changes,
   standard input and expected correlation. Express environment changes as explicit
   additions and removals, as `WorkerEnvironment::apply` does today. Never capture the
   inherited environment. Prepare every continuation afresh with the current lease paths
   and an explicit working root. Only the provider conversation and the intended subject
   carry over. Supply the new request and the current environment, including changed
   paths, and leave prior context to the harness. A stored invocation records what ran.
   It grants no permission to run it again. Keep provider flags and wire formats in the
   adapters. Spawning, process groups, capture files and limits belong to execution.
5. Rewrite `path@claude@src/wire.rs` and `path@codex@src/wire.rs` as incremental decoders.
   Each decoder accepts provider records as they arrive and has a finishing step after
   exit. Feeding a whole stream at once or one record at a time must give the same
   observations. Report a confirmed session as soon as it appears. Report usage, the
   original final answer text and protocol diagnostics separately. Keep the answer when
   a later event contradicts successful delivery, such as a Claude `result` with
   `is_error` or a Codex failure after `final_answer`. Keep Codex commentary separate
   from the final answer. A foreign session id becomes a diagnostic, and earlier
   observations stay in place. Remove the `WorkerResponse` parse from both decoders.
6. Add one shared interpreter for the final text. The only marker it knows is
   `[klarch:question]`, and only on the first nonblank line. Results are unmarked text,
   a recognized intervention request with its body, or an ambiguity when the marker is
   damaged or the body is empty. Every result keeps the original text. Interpretation
   never concludes that a process stopped, a review passed or a launch is authorized.
   Retire the JSON reply object and its five variants. In the brief, ask for an ordinary
   text reply and explain the marker. Keep the working conditions, including finishing
   or stopping commands and saying in the reply what may still be running. Any section
   syntax with identifiers is left to a concrete consumer.
7. Let an assignment name its expected output files. For each file it gives the intended
   path in the attempt's scratch, an optional template and a local check command. Each
   operation supplies one Rust validator. The worker's check command and the collector
   both use it, so a local pass means the same thing on the same inputs. After the
   attempt, read the named files from scratch. Validate them against the original
   assignment, and check relationships across files once all the required results have
   arrived. Keep the text and any incomplete draft on failure. A file that exists and a
   check the worker reports as passed are both still subject to the collector's
   validation. A continuation copies the earlier draft into fresh scratch and keeps the
   prior version identifiable. Storing the bytes durably under the attempt identity
   belongs to execution.
8. Choose a conventional supplements directory inside each attempt's scratch. The worker
   chooses the format and organizes the contents. List the relative paths with the
   response, including a reproducer that spans several files. A missing supplement leaves
   a usable answer intact. A file offered for inspection carries no instruction to run it.
   Keep private inputs, incidental files and build products out of collection. When
   another operation needs a supplement, the caller selects it and the version actually
   passed on is preserved.
9. Move the users of `Backend` onto requests and observations. These are
   former crates/orchestration/src/worker.rs, former crates/cli/src/cli/ground/workers.rs and the test
   backends. Until execution supervision lands, a bridge may run a prepared invocation
   through the current `process::execute` and finish decoding after exit. Existing review
   and search contracts receive the original text and parse it themselves. Keep the
   readiness check separate from launch. Update the design records of agents, claude
   and codex to match.

### Checking a file at a different revision

For operations that actually consume a structured file, hand the worker
a concrete check command with the assignment. Bind it to the invoking
validator and frozen inputs. One implementation to try on Linux is an
attempt-owned executable copy made from the launching process's own
binary, with its embedding prefix and a narrow validation entry point.
Give the worker access to run it. Avoid resolving the checkout's Cargo
alias or a process-relative executable path in the worker's shell.
Check the validator contract on collection after coordinator replacement.
Report incompatible versions rather than presenting two different verdicts
as equivalent. Exercise a checkout at A, a launch from B and a rebuild
during the check. Ordinary text replies need no such copy.

## Claims

- Replay the reviewer follow-up from recorded data, with no process, storage or Git.
  A reviewer reports a defect in A, and the main agent then asks whether B fixes it.
  The first attempt at B fails before a process starts, and the second succeeds.
  Both attempts belong to the second exchange. The handle stays confirmed throughout.
  The continuation names the new scratch and checkout. Reading the recorded exchange
  again asks for no backend.
- Check that delivery and interpretation stay separate in three cases. First, a delivered
  response in the wrong format. Second, a valid response followed by an execution error.
  Third, a successful follow-up in a different slot. In each case the original text can
  be retrieved, diagnostics stay attached and nothing asks for another attempt.
- A continuation from a Claude handle whose init never arrived must be refused with a
  recovery choice. A continued stream that reports a different session must produce a
  contradiction. Neither case may be silently accepted.
- Run the marker matrix on unmarked prose, code examples that contain the marker after the
  first line, a question with findings, an empty marked reply and a damaged marker. Only
  a recognized marker signals intervention, and every original reply can be retrieved.
- Rebuild the worklist trial from the query tests. The searcher before commit 25ec38900
  ran `worklist --check` on its own directory. The main session ran `worklist --verify`
  on the set. A wrong word in a quotation is rejected. The correction passes locally
  before the second directory exists, and the set verifies once it is added. The
  collector gives the same verdict on the same bytes. A file the worker reported as
  passing but that is wrong is rejected, and both the text and the draft survive.
- Check supplement collection. A reply with no supplement stays usable. A reproducer
  spread over several files is listed by relative path. Build products and private
  inputs stay out.
- Check that a prepared invocation records only its explicit environment changes and
  removes the Git location variables. Preparing the same continuation for two leases
  gives different paths for the same conversation.

## Fixtures

Use recorded streams from Claude Code 2.1.347 and Codex CLI 0.179.0 from the existing
adapter tests, plus constructed variants for contradictions and foreign sessions. Use a
scratch directory per attempt in the test's temporary area, with drafts, a template and
a supplement tree that includes a build output directory. Use the worklist reports from
the query tests for the validator. Use a scripted decoder in place of a live harness. Avoid
any dependency on an authenticated harness.

## Audit subjects

Read `design@agents@worker-request`, `design@agents@worker-response`,
`design@agents@cli-supervision`, `design@agents@worker-conditions`,
`design@agents@client-readiness`, former rejected / agents / exit-establishes-completion,
`design@harnesses@adapter-boundary`, `design@claude@independent-print` and
`design@codex@independent-exec`. Read as a caller who has lost a response and as a
reviewer whose tool output quotes the marker. Check that the order of shared text,
revision and scope still lets prompts share a cache prefix. Confirm that replacing a
harness leaves lease and timeout rules untouched.

## Fails alone on

A decoder that still parses the reply as JSON drops the prose answer. One Claude stream
whose result is plain text exposes that. A marker matched anywhere in the text treats a
quoted example as an intervention request. A continuation built from a requested handle
can resume the wrong conversation or none at all. A collector that trusts a reported
check accepts a draft the shared validator rejects.

## Premises that expire

Harness flags and stream shapes reflect the versions above. Recheck them, especially how
each client resumes with an explicit working root, before relying on them. Codex has
reused a reassigned path when resumed from a new directory without an explicit working
root. The spelling `[klarch:question]` is proposed, so keep it in one constant. The bridge
through the current process driver ends when execution supervision lands. The review
contract with its ordered headings and the search demand declarations last until their
drivers are redesigned. Inspecting a running worker through its transcript belongs to
the transcript work of phase 3.
