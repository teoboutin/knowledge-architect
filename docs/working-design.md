# Supporting material for foundations and agent operations

The discussion through Q622 has been transferred to
`milestone@plans@project-foundations` and `milestone@plans@agent-operations`.
Use the foundations sequence and the live slices for implementation.
This companion keeps examples, intermediate arguments, observations and
probes for readers investigating how the design evolved. Later decisions
in the plans supersede earlier proposals here. Question numbers locate
exchanges and carry no authority on their own.

Move the useful remainder into plan material when transitioning the two
plans. The earlier full discussion draft remains in Git history.

## Why these changes belong together

The project ships methods for developing software. It also gives each adopter
a way to maintain its own domain knowledge. The methods help contributors
recognize what to preserve. The resulting record helps the next contributor
work effectively without sharing the previous contributor's memory.

A small team can build more than any member can hold in mind. Even an owner
can forget why a particular operating condition matters after switching projects.
A new agent can make an impressive isolated change while missing its effect on
a distant component. Over many contributions, missing knowledge and inadequate
verification can compound. Design for that sequence of contributions.

Structure has different costs in the two products. A typed declaration of
reliance makes an otherwise invisible dependency available to tools. Requiring
an agent to declare that it considered the dependency provides little assurance
that it understood the consequence. Give the reviewer the means to examine
the consequence independently.

## Examples for the methods

### Preserve useful distinctions from design discussions (Q256–258)

The owner recalls using a strict evidence requirement to contain the
effects of overly prescriptive methods. Reconsider how much authority
a method needs before placing another restriction on changing it.
P9 illustrates this with the old recording question. P13 distinguishes
a proposal worth trying from a claim of demonstrated effectiveness.

#### Discover concepts during design (Q259–261)

The owner drew an analogy with mathematics. A name with a clear definition
lets people reason about a concept and its relationships without retracing
the examples that led them to it. Later discussions can examine what
follows from the definition, challenge a premise or apply the idea elsewhere.

Teach this alongside discovering principles. When two participants keep
qualifying the same word or an argument works in one example and fails in
another, try naming what differs. Define each term well enough to decide
which applies in a new case. Try a case where one property holds without
the other. Keep the distinction if it helps someone draw a better conclusion.

For example, a numerical solver may report convergence when its residual
falls below a threshold. Accuracy concerns how close the computed solution
is to the intended answer. A solver can satisfy the stopping criterion on
a coarse mesh while the discretization error remains large. The distinction
suggests varying the mesh resolution before tightening the solver tolerance.
These meanings belong with the numerical method that uses them.

Keep definitions with the knowledge they clarify. The same technique works
across the foundational categories. Include short comparisons where readers
will use them. For larger ones, explain when to consult the reference and
how to find it.

Keep the names with a comparison and an example while the reason for
distinguishing them is clear. A table helps
when readers can compare the same properties across cases. Use prose for
a causal argument and a diagram when the relationships carry the meaning.

Make clear when a list is illustrative, when cases overlap and when the
system actually defines a closed set. A useful vocabulary need not become
a required classification, a form for agents to fill or a new type in code.

| Distinction | Where the comparison helps |
| --- | --- |
| Methodological knowledge and project knowledge | Explain the product in the README alongside the relationship graph. See the draft goal introduction. |
| Observation, interpretation, desired outcome and lead | Help authors and readers of issues, plans and review findings distinguish what is established from what to investigate. |
| Goals, grounding, assumptions, principles and decisions | Teach classification by the question answered and by what would challenge the answer. Preserve the foundations milestone comparison. |
| Requirement, method, capability and reference | Apply P9 in delivery design and make the distinction apparent to adopters choosing how to work. A project can impose its own requirements. |
| Mechanical operation, investigation, judgement and creative design | Use P10 when authoring or reviewing guidance, including an adopter's additions. |
| Economy of knowledge, delivery and expression | Use P12 to locate savings and examine what could be lost at each step. |
| Harness behaviour, instruction following and engineering quality | Use P13 to choose evidence when evaluating proposed changes to methods. |

The following examples belong with the relevant activities. Offer each
comparison where it informs the reader's judgement.

#### Recording and design

A broadly reasonable inference can fail because of local knowledge.
These examples illustrate subjects to explore across the five kinds of
knowledge. They do not require a separate entry for each subject.

| Subject | Plausible inference | What could change the choice |
| --- | --- | --- |
| Compatibility | Preserve existing behaviour. | No external consumer relies on it yet. |
| Robustness | Repair invalid inputs automatically. | A correction could invalidate a scientific result. |
| Performance | Optimize for small inputs. | Production workloads contain hundreds of millions of elements. |
| Correctness | Accept small numerical differences. | A conservation property must hold. |
| Maintainability | Abstract over several implementations. | A single implementation must remain easy to inspect. |
| Scope | Accept several common formats. | The tool exists to interoperate with one specific format. |

#### Independent review

Two different questions shape an investigation. Which direction should the
reviewer look, and what are they trying to establish? Try combining them.

| Direction | Verification | Judgement |
| --- | --- | --- |
| Inward, starting with supplied knowledge | Does the implementation enforce the stated limit? | Is the response to exceeding that limit appropriate? |
| Outward, exploring beyond it | Does another caller pass values beyond the assumed range? | Does that caller reveal a use the design should accommodate? |

One reviewer can move between these questions. The table implies no
particular number of reviewers or passes.

#### Choosing where information belongs

| | Maintained knowledge | Historical evidence | Local journal |
| --- | --- | --- | --- |
| Purpose | Guide future changes | Recover earlier circumstances | Help investigate current work |
| How to rely on it | Consider its kind and present applicability | Establish what happened then | Check the observation and its context before reuse |
| Where to look | Current project tree | Explicit investigation of Git history | Relevant session and its workers |

## Decisions constraining the enabling milestone

### Review and preservation (Q153–182)

Remove the durable identity of a general undertaking, obligations and required
dispositions. Keep state needed to run an operation safely. A recorded assertion
of compliance cannot establish sound work.

Prepare the scope of change and discover available evidence. Give reviewers the
subjects to examine and access to the material they may need. Leave investigation
to them, including targeted trials in disposable checkouts with reusable builds.
The implementer runs ordinary gates. Independent examination checks the resulting
project, including consequences outside the supplied knowledge. Use the transcript
to find overlooked work, overstatements of the owner's words, unsupported claims
and actions the owner should have heard about. Investigate the use of a method
when evaluating that method. Avoid treating compliance as an end of every review.

Exercise an entire change with no journal command from the main session.
Reviewers should still be able to find useful evidence. In the Claude trial
even reading both pages of a verdict missed closing sections present in the
original reports. In Stage I a worker transcript held mutation evidence.
Give reviewers paths to originals. Test association after a rebase, a failed
launch in another checkout and a later session merely inspecting an identifier.

Workers can investigate and build locally. Explain the additional cost of
launching agents. Ordinarily leave that choice to the main session unless
the assignment warrants further dispatch.

Keep three independent ways to preserve information.

- Observe what happened mechanically, especially worker requests and responses.
- Allow a voluntary text observation, optionally bookmarking an earlier exchange,
  several sources or a deliberately saved experimental artifact. Require no
  later disposition. Observations can help decide what to preserve.
- Record enduring knowledge directly, including after discussions without a plan
  or code change. Keep future implementation claims in plans until true at merge.
  Investigate existing disagreements between the record and implementation.

Maintain what remains useful for future work. Preserve selected historical
evidence for its investigative value, including substantial design discussions.
Use a conventional location independent of plans in Git history, under project
publication policy with proportionate screening. Explain how to retrieve material
manually. Keep automatic historical indexing and durable links to archived
exchanges out of the initial scope. When revisiting a reply, recover the actual
question it answered. Never inject historical notes as standing instructions.

Advise adopters against autonomous harness memory for standing instructions
and contracts. Leave configuration to them. The obsolete API incident in
`issue@knowledge-architect@sharing-tentative-observations` illustrates why
a plausible old note can misdirect planning.

### Journal and transcript (Q183–191)

A compaction summary can point to an exchange. Recover the original before
attributing a position to the owner. A tool request alone cannot establish
that the tool ran or that its intended effect occurred.

Default to the current session, its workers and operations. Allow explicitly
selected earlier sessions. Defer broad cross-session discovery and sharing.
Use a typed representation of sources, actors, positions, events and relationships.
Represent missing information and incomplete live observations explicitly.

Give each useful invocation a local identity. Several can share a shell call.
Record confirmed launch relationships and distinguish inferred associations.
Accept session-family identity where actor identity is unavailable. Refine later
when possible. Avoid adding receipts to ordinary CLI output.

Retain assignments, meaningful inputs and results, questions, reports and
failures independently of native transcript retention. Capture independently
what would be hard to recover elsewhere. Preserve optional journal information
separately from execution recovery. Missing journal capture should leave ordinary
operations usable. Refresh disposable indexes on demand, initially allowing
rebuilds. No automatic retirement of journal information initially.

#### Observations and their sources (Q319–322)

Keep the transcript model useful independently of the journal. Decode
typed observations before formatting text. Preserve tool arguments and
results in their recorded form where available. A native user message
may carry an automated assignment. Keep the recorded role distinguishable
from what we know about the actor. A repeated rendering of an answer in
one source need not represent another exchange.

| Question | Source to consult | Limit |
| --- | --- | --- |
| What did klarch launch and what can it safely continue? | Execution state | A requested action can have an unknown outcome. |
| What did the harness record? | Native transcript | The harness can omit, summarize or truncate content. |
| What can we establish about an investigation? | Journal observations linked to their sources | Some associations may be inferred or unavailable. |

Store meaningful klarch invocations with their exact inputs and outputs,
alongside typed representations where available. Bring in native transcript
observations on demand. A search can connect one shell call to several
klarch invocations, each to its assignments, and each assignment to a
report and a native conversation. Make the links traversable even when
only part of this history survives.

Share immutable artifact storage between execution and the journal. Give
each its own references to a report so that releasing the execution record
leaves the journal copy available without duplicating the bytes. Exercise
independent retention and loss of the native source. Keep original
observations separate from disposable indexes and derived views.

#### Where to capture a response (Q323–326)

Consider a search that produces three pages. The search computes
the full result before returning the first page. The caller pipes that page through
head and never asks for the others. A reviewer needs to distinguish
three observations.

| Observation | What it can establish |
| --- | --- |
| Operation result | What the search found, including the later pages |
| Invocation response | Which page and warnings klarch prepared for this caller |
| Harness record | What survived downstream processing in the recorded exchange |

Preserve the application payload at each interface. For the CLI, capture
arguments as received and relevant input, output and diagnostic streams
separately. For MCP, capture the tool name, arguments and tool result.
Exclude unrelated shell state and protocol traffic. Record known write
failures. A successful write cannot establish what the model read.
Link subsequent page requests to the result without repeating it.

Each capability selects the meaningful observations it contributes while
it has access to typed inputs and outcomes. Centralizing this decision in
a list of CLI commands would duplicate knowledge of what each operation
produces and miss calls through other interfaces. The shared delivery
code can attach the actual response to the same invocation.

| Example | Useful contribution |
| --- | --- |
| Search or review | Scope, selection, assignments, exchanges, reports and combined result |
| Worker guidance | Actual assignment delivered, including dynamic inputs. For ordinary handbook reading see Q367–370. |
| Documentation query | Query and result |
| Voluntary note | Text and available provenance |
| Continuation | Link to the result and the portion returned |

Exclude ordinary journal and transcript consultation from automatic
capture. Recording the investigation of earlier activity among the
events under investigation would obscure them and recursively duplicate
results. Native transcripts may still show those calls. Help, polling
and waiting ordinarily add no information worth retaining. A new report
remains worth recording even if the caller learns about it by polling.

#### Attribution and scope (Q327–330)

Keep one local journal per clone across its linked worktrees. Default
exploration to the current session family. Other sessions and observations
without a session require explicit selection. Preserve meaningful manual
invocations even when no session can be identified. Parallel sessions
can use the same checkout, so its path cannot select a session.

| Association | What it establishes |
| --- | --- |
| Project | Which project the observation concerns |
| Session family | Which main session and its descendants to consult |
| Actor | Which participant produced the observation, when known |
| Tool call | Which harness call the invocation came through, when known |

Keep these associations separately. A shared session identifier can
establish a family while leaving the actor unknown. One shell call can
run multiple klarch commands. Supply the execution identity to workers
through their environment, independently of native harness metadata.
A nested process can inherit that identity. It links the observation to
an execution without proving which descendant made the call.

Use reliable identifiers and known execution relationships to refine
associations. Leave ambiguous observations unresolved. For occasional
recovery a person or agent can compare commands, timestamps and working
directories manually. Similarity alone would risk quietly importing
unrelated work into a review.

Exercise two sessions issuing identical commands in one checkout,
a native child sharing the parent's session identifier and a manual
invocation between them. Check default visibility and explicit retrieval
before and after a transcript supplies additional reliable identifiers.

#### Exploring observations (Q331–334)

| Journal operation | Use |
| --- | --- |
| List | Discover the activity in a selected scope |
| Show | Inspect an observation, its provenance and nearby links |
| Search | Find observations by text, regular expression and typed filters |
| Note | Leave a voluntary text observation, optionally with sources |

Show a short description and a usable identifier for each related item.
For example, a reviewer can follow a discussion to an investigation,
inspect its assignment and open one report. Let the caller decide which
links to follow. Keep independent transcript listing, reading and search
available for sessions outside journal coverage. Share the transcript
model and rendering across both routes. Defer more advanced retrieval.

At review dispatch, mark the point up to which journal exploration
defaults for that review. This keeps the reviewer's investigation and
concurrent findings out of the initial material. Allow explicit access to
later activity. Applying a default scope requires neither copying the
journal nor stopping new observations.

A possible implementation takes one journal position before dispatching
the first member of a review group. A reviewer queued behind a build
would then start with the same scope as an immediate launch. For native
sources use known positions where available and expose gaps. A source
discovered later may describe earlier work. Keep it discoverable without
silently treating it as material available at dispatch. Test with an
early report, a delayed reviewer and a transcript found after both start.

#### Historical evidence in Git (Q335–338)

Ask what a future investigation would gain from the original exchange.
A later reader may need to understand how an apparently sound decision
survived repeated corrections. The current decision can explain why it
stands today without reconstructing that process.

| Material | Usual treatment |
| --- | --- |
| Substantial design discussion | Preserve the relevant conversation unless there is good reason to omit it. |
| Goal setting | Preserve the discussion and a short account of its circumstances. |
| Investigation establishing an important external fact | Maintain useful findings and select original evidence worth revisiting. |
| Review uncovering an important misconception | Consider the report and the ensuing deliberation together. |
| Routine implementation and verification | Usually leave the detail in the journal or CI. |

For example, a consumer might use
`path@elsewhere@example-project/.knowledge-architect/history/2026-12-19-worker-execution/`.
Give it a short README explaining the subject, circumstances and contents.
Keep other files flexible. Export actual exchanges as readable Markdown,
preserving attribution, source positions, questions, qualifications and
corrections. Include tool calls and results selectively. Make omissions
and gaps apparent where they affect interpretation.

Provide selection, export and redaction. Examine the result under the
project's publication policy. Screen ordinary text proportionately. Routine
exports need no special approval ceremony or mandatory policy configuration.
Commit the selected directory and remove
it in a subsequent commit. Keep both changes through integration. A
squash spanning both would erase the material from the resulting history.
Use ordinary Git operations for publication and recovery. For example,
locate additions with `git log --diff-filter=A -- .knowledge-architect/history/`
and read a file with `git show COMMIT:PATH`. Verify this on the integrated
history while keeping the files out of the current tree.

### Execution (Q192–208)

Compose mechanical work, including filesystem operations between worker steps,
with independent investigations. Use an operation, its worker conversations
and their individual attempts as distinct identities. Keep the operation logic
testable over constructed inputs and events. Design around real operations before
generalizing. Preserve these capabilities in the detailed plan.

- Run independent workers concurrently within resource bounds. A question
  suspends only work that needs the answer. Preserve useful responses including
  malformed ones. Avoid automatic paid retries for presentation errors.
- Resume individual conversations natively for answers, clarifications and
  examination of repairs. Distinguish the revision examined at each exchange.
  State when a replacement has to reconstruct context. Reassign the environment
  explicitly, including scratch, checkout, target and obsolete paths.
- Use an ephemeral coordinator and independent runners that can preserve
  results after coordinator failure. Prevent duplicate paid launches. Distinguish
  absence of evidence from evidence that no launch occurred. Reconcile uncertain
  workers before reusing a lease. Released pool slots remain disposable.
- Require a working systemd user manager before paid dispatch on Linux.
  Keep the runner outside the transient scope it supervises.
  Process lifetime management protects resources. Host isolation remains the
  consumer's responsibility.
- Let the initiating call return while execution continues independently.
  When waiting, default to completion, failure or a need for intervention.
  Allow waiting for new partial results. A background wait can notify the
  main agent. Cancelling a wait leaves execution alone. Defer richer native
  notifications and optimization of shared caching across independent workers.

One useful integration trial would start three conversations and disconnect
the initiating caller. Collect a partial answer, continue A and interrupt C
while B runs. Use an intermediate filesystem operation on the results to
prepare another assignment. Reconnect and verify what can still be collected.
Exercise the sequence cheaply with controlled processes before live trials.

### Component boundaries for agent operations (Q273–276)

A reviewer asks for clarification while a second reviewer finishes. The
first question leaves part of the review open. The second report remains
available even if the coordinating process exits. Answering the question
may resume a paid conversation. Looking up the earlier exchange must never
launch a worker.

Today the CLI captures review sources, chooses a worker, creates Work
and starts a pass. The pass advances through ordered assignments against
the Work store. The worker driver acquires the checkout, delivers material,
calls the backend and records events. Work owns the operation transitions
alongside unrelated obligations. Removing obligations still leaves the need
to know whether a paid attempt started, what it returned and when its
checkout can be reused.

Separate orchestration and execution into crates. Give methodology the
reasoning and recommendations for selecting investigations. Orchestration
conducts the selected investigations. Design around concurrent review and
multi-step investigations before extracting shared abstractions. Keep
execution and journal persistence logically independent even if they share
storage infrastructure. The first reconciliation below fixes the responsibilities. Detailed interfaces remain open.

| Component | Question it answers | In the example |
| --- | --- | --- |
| Methodology | What guidance will help a person or agent do this activity? | Explain which questions deserve independent scrutiny. |
| Orchestration | Given the purpose of this operation, what should happen next? | Keep the question open, present the other report and route the answer to the right reviewer. |
| Execution | Which actions can run, which have run and which are safe to continue? | Run independent assignments within bounds. Persist attempts and reconcile worker lifetime before returning resources. |
| Agents and harness adapters | How do we conduct one exchange with the selected harness? | Continue the identified conversation and distinguish its new reply from earlier material. |
| Worktree pool | Which checkout can a worker use? | Lease and release a verified slot with its reusable build directory. |
| Transcript | What does a harness session actually contain? | Recover the question with its surrounding exchange and identify gaps. |
| Journal | What observations can contributors consult? | Find the report and its provenance even after the session is gone. |
| CLI and MCP | How does the caller express a request and receive an answer? | Expose the same operation through both interfaces and keep lookup distinct from continuation. |

Keep the direction of reliance explicit. Orchestration can request execution
without execution knowing the meaning of a review finding. Execution must
retain enough information to reconcile attempts if journal capture fails.
The journal can retain copies of meaningful exchanges independently of
execution cleanup. An observation in the journal cannot authorize a retry.
Share the identities needed to correlate them. Avoid making a journal entry
or the enclosing development task a prerequisite for running an operation.

As a first test, feed a review transition a question and a completed report
in either order. Check that the independent report remains visible and
that neither order relaunches the questioning worker. Supply an answer and
examine the requested continuation without running it. Separately exercise
the executor with a controlled process and a real checkout, including loss
of the coordinator after launch. This tests different failure modes from
an ordinary successful exchange with a harness.

#### First reconciliation with the workspace (Q598–601)

Trace one review across a caller disconnect. Today the CLI's ground/verify
module captures the sources and begins a Pass. The pass loads its ordered
steps from Work. Its driver and the search driver both construct the
orchestration crate's Execution around the Work store and a selected backend.
Even the type returned by the review owns a Work. Continuing reloads the
original request and checks the scope again. This explains why replacing
the command surface alone would leave the old unit of progress in place.

Cargo metadata shows that the CLI already assembles the two provider crates.
Each depends internally only on agents. The standalone transcript reader
depends internally only on Git. Keep those useful boundaries. The checker
and creation tools already depend on methodology. Keep handbook generation
usable there without pulling in execution, a journal or live clients.

| Internal crate | Proposed responsibility | Boundary to test |
| --- | --- | --- |
| agents | Define requests, native conversation handles, prepared invocations and provider observations. | Interpret a recorded exchange without processes, storage or Git. |
| claude and codex | Prepare and decode each client's live exchanges. | Change a provider flag or output format without changing lease recovery. |
| transcript | Decode native histories with their own discovery and attribution rules. | Read a session after sign-out, independently of dispatch configuration. |
| local-state (new) | Locate a project within the shared clone and publish and verify immutable bytes. | Inspect without creating state. Two projects in one repository keep distinct identities across worktrees. |
| execution (new) | Own dispatch claims, attempts, supervision, capacity, leases and atomic driver checkpoints. | A runner can finish after the caller and coordinator disappear. |
| orchestration | Own review and search decisions, assignments, joins, follow-ups and the interpretation of each driver's saved state. | Restore either driver without teaching execution its decision rules. |
| journal (new) | Keep independent observations, consult transcripts and build disposable views. | Recover the original report after execution maintenance. |

Retire work after its callers move. Extract the location checks and artifact
implementation while old callers still have tests. Leave old storage and
its cleanup rules isolated. In particular an older executable inspecting
unreferenced Work files cannot know about new references. Give the new
artifacts a distinct location. Keep SQL schemas and retention decisions
with their respective users. Start with retained bytes. Before reclaiming
shared bytes, account for both owners and publication in progress.

**A checkpoint across two domains**

A review decides to ask two reviewers. Its typed state includes the selected
subjects and assignment identities. Execution needs to commit that state and
the requests together, but has no reason to interpret a subject. Let the
driver supply a versioned encoding of its state and a typed batch of actions
with the expected checkpoint revision. Execution conditionally commits the
batch and the checkpoint together. Keep the encoding private to persistence.
Test the review's decisions directly with typed values. Check compatibility
before allowing a new coordinator to advance an old driver. An unknown
driver version should still permit inspecting a completed attempt.

The executable connects the runner to its adapter and the observation sink.
A runner saves the correlated answer to execution first. It can then offer
the journal a reference to the immutable report with the identity of the
observation. This works even when nobody is waiting. A crash between those
steps leaves a recoverable answer. Allow later collection from execution
to fill the gap using the same identity. Repeated collection of that
observation and two independent identical answers are different cases.
Exercise both. If the journal is unavailable, an ordinary review can still
finish. If execution cannot record a claim, dispatch cannot safely proceed.

**A reply survives an unsuccessful attempt**

The agents crate's WorkerSession currently collects one attempt. Its response
accessor requires clean exit and rejects conflicting events. Keep the raw
observations and replace this single success test with separate answers.

| Question | Example outcome |
| --- | --- |
| What did the adapter observe? | One correlated text reply, with the original bytes available. |
| What did execution observe? | The process exited unsuccessfully. A descendant may still hold the checkout. |
| What can the driver do? | Show the reply and the failure together. Leave the assignment open for judgement. |
| What can the pool reuse? | Keep this lease until supervision establishes release is safe. |

Exercise the same input with a clean exit but no reply. A successful process
does little to establish whether the review answered its question. Preserve
the distinction in both CLI and MCP views.

#### Exchanges and attempts in a reviewer follow-up (Q277–278)

The existing WorkerSession collects events for one attempt. A Claude
launch allocates a new UUID. The Codex decoder learns a thread identifier
from the stream. Both adapters parse the worker's text into WorkerResponse
inside provider decoding. A reply that fails this second parse can disappear
from the returned events even when the provider delivered useful text.
The shared process driver currently decodes captured output after exit.

Use a concrete follow-up to test the replacement. A reviewer reports a
defect in A. The main agent asks whether B fixes it. The launch fails
before a process starts, then a later attempt succeeds. The caller loses
the response and requests the result again.

| Identity | What it distinguishes | In this example |
| --- | --- | --- |
| Operation | The coordinated review | One review may involve several reviewers. |
| Conversation | One worker's continuing context | The same reviewer can recall its reasoning about A. |
| Exchange | A particular request and the observations answering it | The review of A and the comparison with B are distinct requests. |
| Attempt | One effort to execute that request | Both attempts to ask about B belong to the same exchange. |

An exchange can be identified by its position within a conversation.
It need not become another object a caller must manage. Preserve the
subject revision, comparison base when relevant, request and evidence
references. Reassign temporary resources per attempt. Keep the provider's
continuation handle separate from our identity and distinguish a requested
handle from one the harness has confirmed.

Reading the report after a lost response should perform no launch.
If a request may already have reached the provider, reconcile what is
known before considering another paid attempt. Sending a clarification
after a malformed reply is a new exchange. A missing native conversation
may justify a replacement with selected material and explicit provenance.
Do not silently substitute one for the other.

Separate what the harness reported from what the operation can conclude.

| Question | Responsibility |
| --- | --- |
| Which conversation responded and what text arrived? | The adapter decodes provider events, preserving observations even if a later event contradicts successful delivery. |
| Did the process exit and can its resources be released? | Execution checks process supervision and what may still be running. |
| Is the text a question, report or other usable response? | A shared interpreter checks the requested response format while preserving the original text. |
| Does it address the assigned question about B? | The operation applies its own checks and leaves substantive judgement to the receiving agent. |

Exercise the separation with a correctly delivered response in the wrong
format, a valid response followed by an execution error and a successful
follow-up in a different slot. In each case inspect what can be recovered,
which conclusions remain justified and whether another launch is requested.

#### Who owns the context of a worker? (Q312–315)

The present WorkerSession name can suggest that it holds the model's
context. It collects observations of one attempt. The current review
driver can supply an earlier response and a ruling to a new launch.
The harness owns the conversation and restores it on native continuation.
Clarify the Rust names and the source of each observation when designing
the interfaces.

| Question | Preferred source |
| --- | --- |
| What prior context should the model receive on continuation? | Resume the confirmed native session through its harness. Supply the new request and current environment, including changed paths. |
| What answer did this invocation deliver? | Read the harness output for this attempt. Preserve the final answer and contradictions independently. |
| What happened earlier, or what could be recovered after losing the output? | Consult the native transcript, checking session identity and boundaries of the particular exchange. |
| Did the command take effect, and is the slot free? | Check the actual effect, supervision and lease state. A conversation can resume even when a command's outcome remains unknown. |

Keep a small local conversation binding with an opaque native handle,
harness and any location needed to resume or inspect it. Link it to the
operation's exchanges. Retain assignments, final reports and artifacts for
investigation independently of harness retention. Avoid maintaining a
second full transcript by default or reconstructing model context from our
journal on ordinary continuation. Keep transcript observation available
for investigation without requiring an active watcher per worker.

If a worker was interrupted, first distinguish a surviving process from a
stopped one. Recover available results before spending another invocation.
If the caller chooses to continue, identify unresolved effects in the new
request. Never silently treat a previous answer as the answer to a new
exchange. An unavailable or ambiguous native handle needs an explicit
recovery choice.

#### Inspecting a running worker (Q315)

The owner regularly inspects running subagents in Claude Code. Provide
that ability on demand through the transcript reader. For example, while
waiting for a reviewer, the caller can see which paths it has investigated
and whether a slow test is the last action visible. Reading should work
without interrupting the worker or paying for another exchange. A quiet
transcript alone tells us little about whether the process is still alive.

A possible first interface returns recent messages and tool activity for
the selected worker, identifies the exchange where known and gives a
position for fetching subsequent activity. Allow a separate CLI invocation
to inspect while another waits. Avoid holding a database write lock across
the wait. Distinguish an unavailable transcript from one with no new events.

Both current file readers try to decode the last line even if the writer
has yet to finish it. Exercise inspection with a JSON record split across
two writes. The first read should show earlier complete events and leave
the undecodable tail pending. After the second write, refreshing should
show the completed event exactly once. Keep a malformed complete row
visible as a gap. If the file ends permanently with an incomplete record,
report the limitation when reading the finished transcript. Check source
identity before reusing a position after replacement or truncation.

#### Text replies and mechanical interpretation (Q277–280)

The owner accepted the four identities and the separation between delivery
and interpretation. Make ordinary text the primary reply format. Agents
can explain a finding, quote code and qualify a conclusion directly in
prose. The owner expects reliability with elaborate formats to vary with
model training. A malformed wrapper can otherwise hide the very evidence
that the investigation was meant to obtain.

The current review asks a worker to encode a Markdown document inside a
JSON string. The document must repeat an assignment key and supply six
ordered headings, including an end marker. The collector uses the fields
for declared coverage, mechanically opening concerns and handling gaps.
Reconsider each use as those responsibilities change. Keep association
with the assignment through execution records and harness correlation.

The harness can still emit structured protocol events. Decode those
separately and retain the original answer before interpreting it, including
when a later event leaves the attempt uncertain. Keep a small shared way
to request judgement. Introduce further annotations only where the
recipient can explain what it will do differently with the information.

#### A single intervention marker (Q281–283)

For ordinary review, give the reader the text in full or a way to retrieve
it in full. An unmarked reply establishes only that text arrived. It can
include findings, qualifications, incomplete work and unanswered questions.
No special spelling is required to report that nothing was found.

Use one optional marker on the first nonblank line of the final reply.
A worker that needs intervention explains the question or blockage in
the body alongside any findings already established. The proposed
spelling is `[klarch:question]`.
Recognize the marker only in the designated position. A quoted example
later in a report or in tool output should have no effect.

On a recognized request, notify the main session and let unrelated work
continue. Keep the answer and any paid continuation under caller control.
If the marker is malformed or the body is missing, expose the ambiguity
with the text. A reader can follow up on any exchange even when the worker
forgot the marker. Never infer that a process stopped, a review passed or a
launch was authorized from what the model wrote.

Where another operation needs to combine results by subject, consider
a small heading with an identifier followed by prose. The tool can supply
the identifiers and check them against the assignment. Keep unrecognized
or ambiguous passages visible. Do not silently attribute them or count a
missing section as a negative finding. Leave section syntax to a concrete
consumer. Ordinary reviews need none. Keep the shared protocol limited
to intervention.

Test recognition on unmarked prose, code examples containing markers,
a question accompanied by findings, an empty marked reply and a damaged
annotation. Verify that every original reply remains retrievable, that only
a recognized request signals intervention from the text and that interpreting the text
alone cannot trigger another paid attempt.

#### Checkable output files alongside a reply (Q297–298)

The owner recalls more reliable delivery when the old record searcher
could fill a report file, check it and repair local mistakes before
returning. That is an observation about prior use. The mechanical trial
below establishes what the checker can do, leaving the comparative effect
on agent performance open.

Separate the answer to the main agent from material a later computation
will read. A reviewer can return prose alone. A searcher producing many
classifications can edit a prepared file, run a focused check and return
the path with any observations useful to the main agent. This lets the
worker act on a precise diagnostic while it still has the relevant context.
It also avoids escaping a long document inside an answer or paying to
send the complete document through the conversation again.

Make expected output files part of the assignment. The operation can
prepare inputs and collect outputs between investigations directly,
without paying a worker to relay or reformat the contents.

| Participant | Responsibility |
| --- | --- |
| Operation | Name the expected file and supply the assignment, any useful template and a local check command. |
| Execution | Give each attempt its own scratch location outside the disposable checkout. Collect the requested bytes under the attempt identity. |
| Worker | Write the file, check and repair it where possible, and report its location, findings or remaining difficulty in ordinary text. |
| Operation | Apply the same individual validation to the collected bytes against the original assignment. Check relationships across files once the necessary results arrive. |

Give the worker the intended path in advance when the operation knows it.
The collector can then locate the file without parsing the answer. Preserve
available text and incomplete material for investigation on failure. A
request for intervention can accompany a draft. Do not treat file existence
or a report of a successful check as completion. A continuation can start
with an earlier draft copied into fresh scratch. Keep the prior version
identifiable.

The searcher before commit 25ec38900 used worklist --check on its own
directory before returning. The main session used worklist --verify on
the set. A local trial with the two assignments from the query tests
rejected a wrong word in a quotation, accepted the correction before the
second directory existed and verified both reports after it was added.
Current orchestrated search also checks demand declarations against the
assignment. The standalone command alone cannot certify that extra condition.
Share each operation's individual validator between worker and collector
so a local pass means the same thing on the same inputs. Reconsider the
demand declarations when removing obligations.

#### Supplementary files (Q299)

A worker can leave a reproducer, a table of measurements, a patch or
other useful material of its own initiative. Let the worker choose the
format and explain its use in the reply. A missing supplement does not
invalidate an otherwise usable answer. A file offered for inspection
carries no instruction to run it.

Propose a conventional directory within the attempt's scratch space for
files the worker wants to share. Let the worker organize the contents.
Make relative paths discoverable with the response, including when a
reproducer spans several files. The pool already preserves scratch across
checkout release. Keep private inputs, incidental files and build products
out of automatic collection. When another operation needs a supplement,
let the caller select it and preserve the version actually passed on.
A later use can give an originally optional file a specific role.

### Purpose-specific Rust drivers (Q300–303)

Make it easy for a knowledge-architect developer to add an orchestration
that uses what the tools know about a project. Write a Rust driver for
one purpose, such as a record search. The driver decides which work is
ready. Share capabilities for operating on the record, running workers,
collecting files and continuing conversations. A workflow language, an
external script format, a general dependency graph and the ability to
invoke another complete orchestration as a child are outside this scope.

Use a tree of tasks to reason about concurrency. The driver can start a
group of independent investigations and join their results where a step
needs them together. A branch can itself do several things in sequence or
open a smaller group. A join is local to the group that needs it. A question
in one branch must leave unrelated branches able to proceed, including
those still queued for capacity. Surface the question immediately.

For example, consider a systematic examination that specifically calls
for a checked file of classifications from each investigator.

```text
Search
  Prepare the selection from the project model
  Investigate in parallel
    A   Read entries → ask for judgement → continue → check file
    B   Read entries → check file
    C   Read entries → check file
  Join the required reports
  Combine and publish in assignment order
```

If only two workers can run, A waiting for judgement should free capacity
for C once A's process and resources are reconciled. A waiting conversation
needs its identity and earlier exchange. It need not keep a running process
or the previous checkout. Expose B and C as they finish. An incomplete
report can warrant intervention even after all workers have stopped.
The driver decides whether the available results suffice to proceed.

#### Implementation approach

Write the normal path in the vocabulary of the activity. Keep selection,
validation and aggregation as ordinary functions over typed inputs. Give
the driver a small number of calls for externally visible effects. Use
operation-specific state or action types where they clarify an actual
decision. Avoid requiring every driver to encode each function call as a
command and implement a second interpreter for those commands.

| Example | What operation logic decides | What needs an external action |
| --- | --- | --- |
| Prepare assignments | Select subjects and construct briefs from the supplied model | Read the repository and prepare scratch files |
| Run a batch | Identify investigations that can proceed independently | Lease slots and launch within the available capacity |
| Examine one report | Apply the individual validator to the delivered bytes and frozen assignment | Collect the file and retain the bytes examined |
| Combine reports | Check coverage and produce outputs in assignment order | Persist the resulting files and supply selected inputs to a later step |
| Ask for judgement | Identify which step needs an answer and present its context | Deliver the question and accept a reply from the main session |

The current search driver visits workers in a loop and returns at the
first unresolved assignment. In contrast, the query library already
checks one report independently and combines a complete set in assignment
order. Use this as a test case for the programming model without committing
to the old selection or reporting policy.

Exercise the example with the reports arriving in different orders.
After stopping and restoring the coordinator while A waits, B and C should
remain available. Answering A continues only that conversation. A failed
validation leaves a usable draft and diagnostic. It cannot itself request
another paid launch.

A second example crosses activity boundaries. An independent reviewer
returns a small reproducer. The main agent chooses to have the same reviewer
test a repair. Copy the selected reproducer to the new attempt's scratch
space and supply the changed revision. The worker can examine and run
the reproducer without publishing it, reusing the original checkout or
asking the main agent to perform the file transfer. Keep both observations.

Keep the tree as a way to express the driver's control flow. Persist the
decisions needed for recovery, such as the frozen selection, group members,
exchange identities and accepted results. A replacement coordinator can
reconstruct which work is ready from that data. Keep open files, live
processes and closures outside saved state. Do not recover by blindly
repeating a driver from its first external effect. Test whether the same
small set of execution capabilities suffices for both examples.

#### Checkpoints in an ordinary Rust driver (Q304–305)

Coordinate effects directly in the driver. Keep the substantive computations
pure and independently testable. Introduce explicit checkpoints where losing
progress matters. A short computation can simply run again on the same
inputs. For search, preserve the selection and assignment identities before
dispatch, the individual deliveries as they arrive, and the inputs used
to publish the aggregate. Use the same execution claims on recovery.

A driver should be able to request a batch, examine ready results and
decide whether to continue, wait or yield to the main agent. A join that
merely blocks until every worker succeeds would strand a question that
must be answered before the group can finish. Surface such events while
the coordinator continues with independent work. If all remaining work
needs outside input, the coordinator can exit at a checkpoint. Continuing
later depends on the saved state. No suspended Rust stack needs to survive.

#### Comparing concurrency implementations (Q307 investigation)

A local Rust probe launched short child processes with capacity two. A
returned a signal standing in for a question while B ran. C used the
released capacity. A follow-up started after both independent reports.
One version used standard scoped threads and a channel. Another used a
single-threaded Tokio runtime with asynchronous process waits and a
JoinSet. Both produced A, C, B, follow-up in three runs each. This tested
scheduling feasibility. It measured neither throughput nor recovery and
did not exercise a harness or a real lease.

#### Scheduling and limits (Q308–311)

Use ordinary synchronous Rust for initial drivers. Start only as many
independent runners as the operation can admit. Use channels or process
notifications to wake a coordinator and check persisted outcomes on wake
and after interruption. A missing notification must not lose a result.
Use scoped threads for bounded local work whose lifetime belongs to the
calling process. Independent runners must survive coordinator loss.
Keep the scheduling choice inside execution.

The current workspace uses blocking Git, filesystem and SQLite calls.
Tokio is absent from the lockfile. A runtime would still have to accommodate
these calls and independent processes. Reconsider it if multiplexing many
live streams or handling concurrent transport requests becomes a substantial
part of the implementation. The current MCP server handles calls serially.
A long wait there would block inspection and cancellation from that client.
Bound MCP waits and allow a longer background CLI wait. Ending a wait
leaves the operation running. Cancelling workers is a separate request.

Default to 20 concurrent workers across klarch operations in a clone,
including linked worktrees and parallel main sessions. Allow local
configuration and a smaller limit on an individual operation. Count active
attempts, including those whose coordinator has exited. A conversation
waiting for an answer after its process stops consumes no worker capacity.
Exercise the shared limit with two coordinators racing for the last place.

Most investigations involve reading and writing text. Twenty is the
owner's starting preference, not a measured machine capacity. Keep the
responsibility narrow. Klarch coordinates the launches it requests and
the slots it leases. Users choose workloads suitable for their machines.
A driver anticipating expensive builds can request fewer simultaneous
workers. Avoid a general scheduler with task weights, machine load
monitoring or accounting for unrelated sessions. Concurrency alone gives
no bound on total paid launches.

#### Preparing workers (Q316–318)

The orchestration knows which work the agents are likely to do. Choose
preparation by assignment. An adversarial reviewer might benefit from
compiling tests before launch. A documentation reviewer might need only
the checkout. Keep both free to build and experiment in their slots.

Allow project-specific preparation commands. A generic development build
can leave both a pinned release executable and tests with different features
cold. Decide the configuration format alongside the first concrete use.

Within a batch, perform the planned expensive builds one at a time, using
ordinary build parallelism and the persistent target directory of each
leased checkout. Launch each worker as soon as its prerequisites are ready.
For example, A investigates while B's tests compile. C can start immediately
if it needs no preparation and capacity is available. Avoid making a slow
build a barrier for the whole group.

This replaces the proposed division of build jobs among workers. Today
the pool suggests a job count based on the number of slots taken together.
That count says little about how many workers will build. The pool's
experience with concurrent cold builds motivates staggering predictable
costs. Accept that later experiments and independent operations can overlap.
Remove automatic job sharing from worker launches. Keep the question of
the standalone pool command's output separate.

Other preparation may apply once to the whole operation or separately
to each checkout. Use ordinary driver steps at the appropriate scope.
For example, compute a selection once and write each worker's input file
in its own scratch space. Introduce shared scheduling machinery only if
concrete operations need it.

### Boundary between agents and execution (Q286–289)

A useful separation test is replacing a harness while keeping the same
rules for timeouts, worker lifetime and checkout reuse. A second test is
replacing the Linux supervisor without changing what counts as a Claude
or Codex reply.

Today both adapters implement Backend::run by constructing a command and
calling the process driver in agents. The driver starts the process, waits,
then decodes bounded output from anonymous files. Orchestration acquires
and releases the lease around that call. A coordinator disappearing with
those file handles can leave a paid worker running without a collector.

Move control of worker launches to execution. Keep the following API sketch
illustrative. It describes the direction of calls between internal crates.

| Responsibility | Input | Result |
| --- | --- | --- |
| Agents defines a conversation request | Start or continue, message, target and assigned environment | Validated inputs including the provider handle for continuation |
| Harness adapter prepares a launch | Request and any preallocated provider identity | Program, arguments, working directory, environment changes, standard input and expected correlation |
| Execution supervises the launch | Prepared invocation, attempt, lease and limits | Captured output, exit observations and evidence about remaining processes |
| Adapter interprets provider output | Captured records and expected correlation | Session observations, usage, original answer and protocol diagnostics |
| Execution reconciles the attempt | Persisted observations, worker lifetime and lease identity | Available answer, uncertainty, and whether the lease can be released |

Keep process supervision out of the adapters. Keep provider flags and wire
formats out of execution. A runner can feed provider records to a decoder
as they arrive and finish decoding after exit. Preserve a confirmed session
identifier early. Capture recovery material in attempt-owned files with
explicit limits. Record truncation or capture failure. Avoid persisting the
inherited environment or treating a stored command as permission to run it.
Prepare a fresh invocation for continuation with the current lease and
paths. Only the provider conversation and the intended subject carry over.

Use internal modes of the same klarch executable for the ephemeral
coordinator and the independent runners. Keep the runner outside the
supervised worker group. A coordinator selects
ready actions and an independent runner owns one attempt through cleanup.
Claim the attempt durably before any paid launch and prevent two runners
from exercising the same claim. Record a unique supervision identity before
spawn. Loss of the runner between claim and confirmation can leave an
uncertain launch. A replacement must reconcile the attempt before release
or retry. The absence of a live process alone cannot establish that the
provider never received the request.

Treat these observations independently.

| Observation | Consequence |
| --- | --- |
| A correlated reply arrived | Preserve it even if later execution fails. |
| The harness exited successfully | Its exit status is known. Descendants may still use the checkout. |
| Supervision establishes the attempt has stopped using its resources | Release the matching lease once collection is safe, even after a failed exchange. |
| Termination is uncertain | Retain the lease and explain what still needs investigation. Other slots can remain usable. |

Require a working systemd user manager on Linux for initial supervised
worker execution. Check availability before launching a paid worker.
Keep the build, ordinary tools and independent tests usable without that
service. Keep this choice inside execution so another supervisor can be
introduced independently. A Linux child subreaper can observe orphaned
descendants while it lives. That alone gives a replacement runner no
equivalent view after a crash.

#### Investigation of runner loss

Distinguish a caller disconnecting, a coordinator dying and a runner dying.
Only the last takes away the process that would normally record the exit
status. On this host a mechanical stand-in printed a session identifier,
waited for a signal file, printed the same answer and exited with either
0 or 7. In four scope trials the runner was killed after the identifier
appeared and before the signal file was created. Each trial logged one
launch. The scope was still running with the same invocation identifier
after runner death. Output was captured in files owned by the attempt.

| Launch mechanism tested | What remained after the stand-in exited |
| --- | --- |
| Transient user scope around the stand-in | Both answers were available. The units were gone and neither exit status could be recovered from them. |
| Same scope with a small parent inside it | The parent waited for its child and atomically published the exit status. Both answers and both statuses were recoverable. |
| Transient user service retaining state after exit | In separate runs without a waiting runner, the user manager reported success with 0 and failure with 7. Both answers were available. |

A caller-only environment variable reached the scope and was absent in
the service under the tested settings. This matters when reproducing the
environment expected by locally installed harnesses. These trials used
ordinary local processes. They did not test a user manager restart,
machine failure, loss of the inner parent or interrupted storage writes.

#### Recovery boundary (Q290–292)

Use a runner outside one transient scope per worker attempt. Accept that
losing the runner can leave the exit unknown. The additional launcher
tested above could preserve more information in that case, but introduces
another process that can fail. The owner expects rare cases to justify
manual investigation. Offer the confirmed native session handle and
location of local output when known. A harness transcript may recover the
answer. Its availability, completeness and retention are uncertain. A
transcript alone cannot establish exit status or checkout availability.

Handle session interruptions, cancellation and process failures. Recover
what remains available after machine restart. Leave guarantees against
storage corruption, machine failure and a hostile host outside this design.
Prefer avoiding a second paid launch to automatic progress after an ambiguous
interruption. Keep useful evidence visible even when the outcome is uncertain.

#### Persistence and claims (Q293–296)

The Work store currently serializes an entire Work as a JSON snapshot in
a SQLite row. Saving compares both the previous revision and serialized
bytes. One worker's update can make another worker's copy stale. Retain
short transactions, project identity across checkouts, conditional claims,
conflict detection on repeated events and the tests for interrupted effects.
Give execution its own SQLite database in the existing ignored state area.
Keep prior Work data untouched. Do not interpret old obligations as queued
operations. Check for outstanding workers and leases during transition.

| Stored information | What must change together |
| --- | --- |
| Operation | Advance the operation's own decision state and publish newly requested actions in one transaction. |
| Conversation | Serialize requests to the same native context. Other conversations can progress independently. |
| Exchange | Associate the immutable request and subject with its conversation and preserve each subsequent attempt. |
| Attempt | Claim dispatch conditionally, identifying the runner and intended supervision scope. Attach observed session, output, termination and lease facts to that attempt. |

Use separate rows for independently changing attempts. Keep coordinating
decisions with the operation. Record a worker result even if the coordinator
has gone away. When incorporating a result, guard against applying it twice
or producing a duplicate follow-up. Keep transactions clear of external
processes and long file operations. Store large output in attempt-owned
files. A missing or truncated capture is a visible limit on recovery.

A durable claim means a runner has permission to try the action. It cannot
establish that the harness received it. A runner that fails the conditional
claim must never launch. A runner interrupted after committing its claim
may have launched. Reconcile available evidence before any retry. A stale
timestamp alone cannot transfer permission from a delayed runner. Ensure
an old runner can no longer launch before authorizing a replacement.

A local SQLite trial raced eight processes for a single ready row. The
winner appended a line to a file outside the transaction to stand in for
launch. A second set of trials interrupted the first process at different
points before allowing eight contenders to try the same action.

| Interruption | State seen by contenders | Total lines after contention |
| --- | --- | --- |
| None | Ready | 1 |
| Before the claim committed | Ready | 1 |
| After commit, before the append | Claimed | 0 |
| After the append, before recording completion | Claimed | 1 |

The last two cases were indistinguishable from the database alone. This
probe tested conditional claiming with a local file effect. It did not
exercise actual harness dispatch, cancellation racing with launch, delayed
runner reconciliation or duplicate initial requests from a caller.

Distinguish a repeated delivery of an identified request from another
intentional investigation with identical inputs. Reuse an existing request
identity on recovery. A newly submitted identical brief can legitimately
request an independent second opinion. Let callers discover recent operations
for the current session when the initial response containing an id was
lost. Show enough of the request, its target and its timing to distinguish
similar investigations. Start with discovery. Caller-supplied request keys
remain a possible addition for integrations that need reliable resubmission.

Retain completed execution information initially. Provide for explicit
maintenance and measure storage costs before selecting automatic retention
rules. Keep execution recovery independent of journal retention.

### Evidence to preserve during planning

Local Linux observations from Claude Code 2.1.347 and Codex CLI 0.179.0.
Recheck when relying on version-sensitive details. These probes examined harness
behaviour. They did not evaluate engineering quality on artificial assignments.

| Probe | Observation and limit |
| --- | --- |
| Invocation attribution | Claude Bash shared a session ID between parent and native child. Claude MCP also supplied a tool ID. Codex exposed shell and MCP call IDs. Nested launches could inherit unrelated parent identifiers. Redirected output lost printed receipts. |
| Transcript fidelity | The original Codex transcript retained MCP arguments and results missing from our full rendering. Client refusal could leave a transcript attempt without server execution. |
| Indexing | A prototype indexed roughly 102 MB of one real session with about 3.6 MB of offsets, kinds and IDs. It did less work than the Rust reader. Measure the actual representation before optimizing. |
| Continuation | Codex reused a reassigned path when resumed from a new directory without an explicit working root. With explicit environment reassignment both harnesses resumed in replacement checkouts, retained prior information and showed cache reads. Shared material alone did not reliably produce additional cache hits across different assignments. |
| Concurrency and interruption | On both harnesses one conversation continued while another worker ran. Killing Claude's process group left a command able to write later. Stopping a transient systemd user scope stopped the command in a separate trial. |
| Recovery | Two mechanical workers survived a killed coordinator. A partial waiter received one result. A replacement coordinator combined both results with one launch apiece. The separate claim trial covers interrupted local effects. Exercise lost runner identities and delivery failures in the implementation. |

After the concurrency trials, resumed the two interrupted native sessions
from new scratch directories. Both original harness processes had been
killed while a local command was running. Neither initial stream held a
final answer. The new requests asked for an earlier code word without
providing it or asking the worker to repeat the interrupted command.
Both harnesses returned the correct word under the original identity.
This was a new exchange in each session. It did not restart a suspended
process or prove what had happened to its command.

The Claude transcript acquired an interruption message reporting an unknown
tool outcome before the follow-up. The stand-in command had left its
completion file. A separate earlier trial with completed turns showed the
same Codex answer in multiple transcript event types. A transcript reader
needs to distinguish historical answers, harness-generated messages and
multiple representations of the same exchange. These observations cover
only the particular versions and sessions tested.

Two further mechanical probes on this host used a stand-in worker that
printed a final reply, spawned a child in a new Unix session and exited
successfully. Its user scope remained active. Stopping that scope prevented
the child's scheduled write. In a separate run a subreaper observed the
remaining child and waited until it had written and exited. Neither probe
tested recovery after runner death or work handed to an outside service.

### How delivery evolved

#### Delivering and inspecting methods (Q347–350)

Give the main session a coherent method by default, including applicable
project additions. Describe circumstances and alternatives in the method.
When every technique reads as an order, delivering an irrelevant technique
can misdirect work. The previous approach tried to select precisely by
asking the agent to encode its circumstances in Work. This made the agent
describe a situation so that a mechanical selector could approximate a
judgement the agent was already equipped to make. Sending a second agent
to infer the same circumstances from the transcript would also add cost.

Make deeper material independently discoverable. Give the reader enough
information to decide which leads to follow. For example, in a design
method a visible section on implementation choices could offer these
illustrative routes.

| When this comes up | What the reference helps you do | Reference |
| --- | --- | --- |
| An operation combines decisions with processes or filesystem changes | Separate pure decisions from external actions and test transitions with constructed inputs | Implementation architecture |
| A test passes but might miss the defect it is meant to guard against | Choose a change that would violate the claim and check whether the test detects it | Targeted mutation testing |

Use the same explanations in discovery and at the point of use where
helpful. A passing mention of a title in unrelated prose can leave the
reader unaware that the reference addresses their problem.

Reserve most dynamic assembly for assignments. The driver knows the role,
subject, questions and available investigation material. Combine these
with shared worker guidance and project additions. A reader should be able
to inspect a role without launching a worker and recover a particular
delivered assignment from the journal.

Provide the complete assembled Markdown in the handbook with an index,
methods, references, role instructions and identifiable project additions.
Check that a human can see the whole method without reconstructing the
sequence of calls an agent might make.

#### Authoring and validation (Q355, Q357–358)

Qualify project methods and references with `project/`. Adding a shared
method in a later release should leave project lookups unambiguous. Show
both origins in one catalog for each kind.

Use common Markdown assembly for bundled and project sources. Move
substantial instructions out of Rust strings. Preserve `%%` authoring
comments in source files, including the project introduction. Omit
comments from assignments and the handbook. Exercise fragment expansion
and comments through both sources and keep examples inside code fences
unambiguous. The owner valued this facility in the earlier skill suite.

Check the full catalog, sources and extension targets against the tree
under examination, including staged versions. Report broken sources during
generation and checking. Never publish a method missing a declared addition
as complete. A failed assembly should leave the previous edition readable,
including the introduction and instructions for repairing the problem.

#### Generating the root introduction (Q356, Q359–362)

Generate and track the entire root AGENTS.md. This revises the earlier
idea of editing project prose directly after a managed prefix. Keep the
two introductions separately authored. Assemble in this order.

1. Shared rationale and responsibilities.
2. Project introduction from handbook-src/introduction.md under agent
   configuration. Use the same Markdown assembly, including fragments and
   source-only `%%` comments, as for the shared methodology.
3. All shared and project methods and references with short descriptions
   linked directly to the assembled documents.
4. Practical tool discovery and local configuration.

A new capability should be visible even when the reader never requests a
listing. Retain more specific leads inside relevant methods. The owner
expects little growth in methods. If references eventually dominate the
introduction, consider advertising broad reference categories there and
keeping the complete list available on demand. Check separately what
the harness actually loads.

Project prose is optional. Give adopters an obvious place to write it.
Propose creating the source during setup with a short authoring comment
and requiring its presence thereafter so accidental deletion is visible.
Allow empty and comment-only introductions. The current Markdown expansion
rejects empty results. Keep that diagnostic for methods and references.

Use ordinary index generation and check, including staged versions.
Preview setup's transfer of existing project prose before regenerating.
Exercise adding a project method only in the index while the working
tree has different content. A source comment alone should leave the
generated document unchanged. The history reader currently recognizes
the shared layout by the first line of the root file. Preserve recognition
of past layouts and avoid rewriting an old introduction using a later
binary's catalog.

#### Reading a method and exploring a result (Q363–366)

Present coherent Markdown. In a bounded response, put the completion
indicator at the end. When more remains, replace it with an actionable
continuation instruction. Keep precise positions and content identities
out of the ordinary prose. A missing ending suggests possible truncation.
Avoid asking a reader to verify byte counts or digests.

Ordinary Markdown files already provide uninterrupted reading. Apply
these transport considerations to dynamic results. There is no established
need for an external programming interface for methodology consumption. For large investigation results, present an overview
that helps the reader choose what to examine. Make details individually
accessible. Transport boundaries cannot determine relevance.

Reconsider the division between methods and references as each is
rewritten. For example, setup can help an adopter choose what to install
and how to verify it. A reference can walk through Cargo aliases, pinning
and checkout-specific build configuration.

#### Reading the assembled methodology without a build (Q367–371)

Before commit 25ec38900 this repository carried 37 Markdown files under
the installed skill and agent directories, totalling 913,757 bytes. The
design skill alone occupied 71,388 bytes. A contributor could inspect
those instructions in a checkout or on GitHub without running a tool.
With most selection left to readers, the assembled common methods and
project additions are again predictable from the tracked sources and
pinned distribution.

Generate and commit a handbook in every adopting project. Link directly
from the root catalogs to the assembled methods and references. Include
the reusable instructions for each worker role in the handbook. Keep the
actual assignments and exchanges in execution and the journal. Make a
fresh checkout with no usable build a test of discovery, including the
instructions for repairing the build.

Ordinary Markdown reading replaces static CLI and MCP lookup, listing,
preview and export proposals. Keep the executable for operations such
as generation, checking, investigation and dynamic worker dispatch.

| Question | Where to investigate |
| --- | --- |
| What methods were available in the committed project? | Read the handbook at that revision, including the project's additions. |
| What did an agent consult? | Inspect the native transcript if diagnosing a failure warrants it. A read may be missing or partial. |
| What was the worker actually asked to do? | Inspect the assignment preserved in the journal. |

The owner rarely needs to reconstruct individual consultations. Accept
the limits of transcript evidence. Do not instrument file reads or ask
agents to log them. Keep generated diffs local to changed documents.
Avoid timestamps and repeated global revision identifiers. Check additions,
changes and retired files against the selected tree. Keep prior editions
readable without regenerating them with today's executable.

#### Separating project sources from the handbook (Q372–375)

Keep two sibling directories under the agent configuration directory.
Use handbook-src for the project introduction, methodology.toml, Markdown
additions, specialized methods, references and fragments. Use handbook
for generated documents alone. Keep machine notes, local state and
historical evidence outside both. Explain the editable sources in the
authoring reference. Avoid repeating maintenance instructions in documents
that agents read in ordinary work.

Exercise duplicate identifiers, unknown and recursive fragments and unreadable
or ambiguous source declarations in setup and staged validation.

Allow ordinary relative Markdown navigation throughout the handbook
and root AGENTS.md. Verify destinations in each assembled document,
including in a staged tree. Exercise a project addition reused at different
depths. A navigation link helps a reader find material and carries no
claim that one decision depends on another.

Check project-specific knowledge references where they are authored.
Check the generated edition for currency and navigation. Avoid counting
each expansion as another independent citation or treating examples in
shared guidance as declarations about an adopting project. A broken
project citation in a reused fragment should lead back to that fragment.

Give a worker the complete reusable role instructions in the initial
prompt alongside the actual assignment. Use the same assembled text as
the handbook, including local additions. The worker needs this material
at launch. Supplying it directly saves a read and preserves the actual
instructions with the assignment. Compare the role portion of a captured
prompt with the generated document for the same inputs. Verify that
assignment-specific material stays out of the committed handbook.

#### Reconciling the model and handbook (Q602–606)

**One edition from one selection of inputs**

Keep the current crate boundaries. The documentation model already reads
documents from disk and memory. It can describe a malformed project.
Methodology can assemble a handbook without understanding a design entry.
Today both setup and checking use the introduction function, but the
checker reads the project additions separately. The working and Git tree
readers each know about the one TOML file. Adding more paths in each reader
would make a staged source easy to miss.

| Component | Input and resulting knowledge |
| --- | --- |
| model | Identify paths by their role in the selected layout. Expose authored documents, other input files, generated destinations and read failures from the chosen tree. |
| methodology | Take the bundled sources, command and project sources as values. Return a complete edition or located problems. Keep assembly independent of filesystem reads. |
| check | Compare the expected edition with the selected tree. Check destinations and navigation. Prepare changes through the shared generated file machinery. |
| create | Preview adoption or upgrade, including where existing prose will go. Assemble over the proposed source files before applying changes. |
| orchestration | Combine a selected reusable role with the dynamic assignment. Preserve what was delivered. |

Use the same path classification for working files, Git blobs and small
in-memory projects. Avoid adding a dependency from model on methodology.
A generated document can exist on disk even when no current source claims
it. Classify the generated directory by location before assembly so that
retired outputs and a failed assembly cannot feed prose back into the
project's record. Keep the project's authored Markdown in the record.
For example, one citation in a fragment included in three methods gives
one source location for repair and three places to check navigation.

**Compare the complete set**

The current generated list shared by index, staged index and automatic
repair supplies pairs of paths and desired text. A list of desired writes
alone cannot express retirement. Compute a difference including missing,
changed, retired and conflicting paths. Validate the entire edition and
destinations before writing. Retain the existing distinction between
refusal before writes and an I/O failure partway through publication.

For example, rename a project method only in the Git index. Leave unstaged
edits in the old generated file. Staged generation should update its catalog,
add the new destination and retire the staged copy of the old one while
leaving the edits on disk alone. After adoption, the whole handbook directory
belongs to the generator. Retire obsolete files there by location alone,
including a regular file without a generated notice. Reject competing
claims to destinations, such as an extension output in the handbook.
Keep migration of an existing root introduction an explicit setup operation.

**Which edition applies?**

| Question | Source |
| --- | --- |
| Is the current installation up to date? | The invoking distribution's bundled sources and the selected project's inputs. |
| Does staged generation see the right project? | Read all project inputs and existing outputs from the index. |
| What did an earlier commit contain? | Its recorded edition. Avoid asserting currency against the current bundle. |
| What should a reviewer of that commit receive? | Its committed reusable brief plus the invoking executable's current assignment and execution protocol. |

The last case makes the distinction concrete. Change a shared reviewer
between A and B. Use B's executable to review A, then ask that reviewer
to reassess B. Check the original brief, the changed brief and the new
assignment independently. Keep protocol instructions out of reusable
prose where a future change in transport could invalidate them. If a
role is missing or unreadable, explain the gap before dispatch and offer
an explicit alternative. Avoid silently substituting another edition.

There is a further distinction when developing knowledge-architect itself.
The executable is built from the checkout. Its bundled Markdown can differ
from the staged edition of our own distribution. The existing build origin
check establishes only a location. Treat the running bundle as the tool
input and verify publication from a clean
checkout of the resulting commit. Exercise an unstaged edit to a bundled
method separately from an unstaged edit to an adopter's project addition.

#### Recognizing adoption without reading a notice (Q607)

The root AGENTS.md sits outside the owned handbook directory. Today the
history reader distinguishes shared instructions from earlier layouts by
the first line of AGENTS.md. A project can already have its own file at
that path. Keep the old test for the old layout alone.

Use an explicit handbook layout declaration in the project manifest.
It identifies the format and grants the generator the root destination
alongside the dedicated directory. During adoption preview any transfer
of existing prose and conflicts in that directory before taking ownership.
Thereafter missing sources or outputs are diagnosable even if both the
introduction source and the generated file disappear. Inferring adoption
from those files alone would lose that distinction. Explain ownership in
setup, authoring guidance and repair diagnostics. Keep the generated
introduction and worker texts free of file management notices by default.
The owner is open to a short hint if it proves useful. Ownership never
depends on such a hint.

### Migration observations and alternatives

**Retiring a register without losing its callers (Q613–614)**

The current citation recognizer returns no candidate for many unknown
kinds. In a temporary index, a missing rejected alternative in the
assumptions home produced one finding. Replacing just the kind with an
unknown name reduced recognized references by one and the staged check
passed. This simulates the recognition risk. It did not run a modified
checker with a register removed.

Inventory callers while the old definitions are readable. In the new
layout recognize the old rejected and tripwire reference spellings
explicitly and report them with advice to reconsider the purpose of the
reference. Keep them out of active discovery and new project scaffolding.
Use the existing treatment of retired harness references as a precedent.
Keep ordinary unrelated text and historical evidence distinguishable.

Coordinate retirement with the tip checker's examination of earlier
commits. A single branch will contain both registers for much of the
migration. The earlier recommendation to reorder the goal heading change
addresses only that change. Moving semantic migration of hundreds of
alternatives to the first commit conflicts with review by subject.

#### A migration window for adopters (Q614–618)

Provide temporary compatibility in the next release for selected older
shapes. Start from the cost of the adopter's decisions. A change that
requires reconsidering the grounds for hundreds of choices can dominate
a release upgrade. Keeping every earlier spelling readable indefinitely
would also burden each subsequent redesign.

**A consumer inventory**

A read-only survey of Thaum's main checkout found a 0.12.0 pin and an
embedded CLI with a rules extension. Counts below are textual leads from
its declared component homes, the rules location and, for issues, the
agent configuration location. These are counts of headings with slugs
and issue kind lines. No upgrade or extension build was attempted.

| Observed form | Scale | Proposed handling |
| --- | ---: | --- |
| Level-two goals | 13 | Move headings and check subordinate structure at upgrade. |
| Principles using Constrains | 15 | Review the scope while moving to Applies to. Create the assumptions home. |
| Rejected alternatives | 231 | Keep readable during migration by subject. |
| Tripwires | 81 | Keep readable including the rules location's explicit opt-in. |
| Issues marked todo, deferred or design | 94, 64 and 8 | Preserve old intent while allowing new issues in the new form. |

Of the tripwires, 38 are under rules and 37 under the engine. The rules
home describes reconsidering interpretations when an external specification
changes. A reminder tied to that event may belong beside a particular
interpretation or in the project's rule update method. Merely moving all
entries to component design would miss the location's purpose.

Instruction references pose a separate problem. A text scan of tracked
Markdown and Rust outside the Claude configuration, plans, rules archives
and surveys and the rules-corpus test projects found 381 backticked
occurrences of 73 distinct skill, agent or primer spellings. These include
examples and potential repetitions. A project-defined rule adoption skill
alone accounts for 37 occurrences. Removing a reference may remove a useful
instruction. Group by target to investigate intent and then examine the
uses. A spelling match cannot establish an appropriate replacement.

**Release boundary**

Use a single legacy flag in the manifest, off for new projects.
Read it from the selected tree. Keep it independent of the handbook
layout and checker version. Publish a list of supported forms and what
remains for the adopter. Reconsider removal after upgrading knowledge-architect and Thaum.
Leave the date open. Avoid a general registry of past product versions.

- Keep old rejected and tripwire definitions and references resolvable.
  Permit homes to disappear individually as they are emptied. Diagnose
  dangling references and retain duplicate detection. Reconcile explicit
  location declarations before disabling compatibility. Keep the retired
  registers out of ordinary scaffolding and recommended new work.
- Accept both issue forms during the window. Recognize an old Summary and
  Details body separately from a new introduction. An invalid new entry
  should not pass merely because legacy handling is enabled. Keep the
  old kinds distinguishable without guessing their new meanings.
- Provide an inventory of remaining old forms with locations and run the
  normal checks with compatibility disabled before finishing. Exercise
  both the migration and the final clean tree. Inspect the first parent
  of the transition for message citations. The tip checker reads each
  commit's declaration rather than applying the tip's flag to the range.
- Accept old instruction citations temporarily and report their original
  spellings and sites in the inventory as unresolved migration work. Give
  them no authority as live dependencies on the retired installation.
  Avoid restoring skill installation or relaxing ordinary citation checks.

Changing a pin alone cannot upgrade an embedded Rust client, its extension
or the project's local methods. Check those interfaces separately. Rehearse
a project with an additional register location and an old plan before
promising an upgrade path. The historical reader for a tree predating the
option also needs a deliberate test. Keep the bounded history exception
available if preserving all intermediate formats proves disproportionate.

#### Crossing the migration boundary (Q619–622)

**Which tree supplies the rules?**

The current history command judges each commit using the invoking checker.
For a message it can also read the first parent at reference depth. It
keeps reference failures common to both readings by source position.
A parent refused at manifest resolution cannot supply that evidence.
An unknown spelling silently ignored on one side could also conceal a
broken reference. Exercise references that resolve on one side only and
references that fail on both sides. Check lints separately.

| Tree | What to exercise |
| --- | --- |
| Parent before upgrade | Read the prior layout for references to entries removed in the upgrade. No live adoption inferred from historical files. |
| First retained upgrade commit | Opt into compatibility. Make required structural edits together, including the goal level, scope label and missing homes where applicable. Keep old identities for subsequent reconsideration. |
| During migration | Use the new forms for new work. Exercise a mix of old and new issues and references alongside converted plans in a working tree, a different index and earlier commits. |
| Last transition | Remove the option. Check that the parent still resolves a message naming a just-removed record. A stale reference in current prose must fail. |

Distinguish the old installed Claude suite, the current managed introduction
and the generated handbook. In our own branch, enabling legacy records
must be possible before the handbook is ready. During implementation
keep the current introduction usable through the earlier phases. Switch
ownership in the commit installing the handbook, with the new manifest
declaration. For adopters upgrading after release, supply the handbook
during upgrade. Historical support for the older entry layouts does not
require shipping the old methods.

**Moving existing plans at upgrade (Q619–620)**

Retire the old Rust plan representation. The compatibility flag does
not extend it. Preserve the material a contributor may still need without
maintaining mechanical navigation inside the old documents. The number
of citations overstates the migration cost. A text scan in Thaum found
538 thread and argument occurrences in non-harvested plan documents.
Their contents can remain together as earlier supporting material.

Include a short procedure in the release changelog.

1. Before upgrading, list active plans and find references from outside
   each one. Include slices, named items, path references, roadmap links
   and manifest paths such as extension exclusions. Keep a copy of the
   old index until the inventory is understood.
2. For a continuing plan, create its directory directly under docs/plans.
   Move the previous plan directory intact under material/previous/ where
   keeping it helps. Take the milestone as a unit, including its slices.
   Keep the existing name where unambiguous. Remove obsolete container
   indexes and directories once their contents are accounted for.
3. Give the plan a short current README with its title, purpose, progress,
   remaining work and a link to the earlier material. Identify any parts
   still guiding implementation and superseded instructions that might
   mislead a reader. Bring forward knowledge that needs ongoing checking.
   Let Git retain plans whose purpose has ended.
4. Update continuing callers. Where the whole plan suffices, point there.
   Where a specific commitment matters, bring it into a maintained section
   and cite that item. Regenerate the index and check the result. Inspect
   extension inputs separately when a moved directory had special handling.

A temporary copy exercise used the history commands and project foundations
milestones here and four plans in Thaum, including a standalone spec.
All 59 tracked files within those six directories survived byte for byte
under material/previous/. Each new README received the old title and a
relative link. This exercised file placement alone. No new reader exists
yet. The exercise established neither the continuing meaning of a plan
nor the validity of links from outside it.

Use a single plan identity and allow explicit heading identities unique
within that plan across its authored documents. Use the spellings
`plan@plans@worker-execution` and `item@worker-execution@delivery-order`
in a test project. Keep ordinary headings unrestricted. Follow the
existing anchor collision rule. Check for collisions with custom register
names. Files under material/ contribute no definitions and need no repair
of internal references. Exercise a link into material and a duplicate
slug there alongside a maintained item.

Apply this distinction to our own transition. The two plans driving this
refactor must remain usable as current instructions when the reader
switches. Retain their live content, update active references and move
supporting evidence separately. The unrelated history commands plan is
a better example of the short migration above. Test that the new reader
can find what remains to implement without reconstructing the earlier work.

**When the plan reader changes (proposal)**

Try placing the new reader and migration of current plans in the first
retained structural change alongside the goal heading migration. This
ordering concerns the history presented for integration. It need not
delay trying lighter methods. Check the effect on old queries, generated
indexes and the audit seed selector before discarding their inputs.
Avoid making the first transition's commit message depend on resolving
a retired plan item from its parent. Test that a parent with old plans
can still supply unrelated references. Where this proves disproportionately
expensive, revisit the history requirement before building a second reader.

**Migration inventory**

Provide a read-only `klarch migration` command using the same typed observations as checking.
Group by migration subject, then by location. For instruction references,
group repeated occurrences by old target with access to each site.
Explain what still uses compatibility and why. Include explicit manifest
opt-ins to retiring registers even if the corresponding homes are empty.
Avoid treating gaps in the scan as zero results. Running the ordinary
checker with the option removed establishes readiness to leave the window.
The inventory need not decide what to preserve or maintain a ledger of
work done. Exercise it with a staged tree that has already removed a
legacy home still visible in the checkout.

### Installing and replacing klarch

#### Executable replacement probe

On Linux with Cargo and rustc 1.98.0, build a small release binary in
an isolated target directory. Run it with a klarch prefix and hold it
on standard input after saving the executable path. Change the embedded
version string, rebuild and ask the original process to spawn a runner
with that prefix. Repeat after cleaning that target directory.

| Direct launch by the original process | After rebuild | After cleaning |
| --- | --- | --- |
| Path saved before replacement | New version | Missing file |
| Path returned by current_exe after replacement | Missing file, name ended in (deleted) | Same failure |
| /proc/self/exe | Original version | Original version |

This tests direct child launches while the original process lives. It
does not establish recovery through another invocation, an intervening
launcher or compatibility of stored operation state across upgrades.

#### Executable choice and local compatibility (Q574–579)

Choose distribution for adopting projects first. Adapt the way we
develop klarch to that choice. Adopters ordinarily change pins rarely
and can arrange upgrades between undertakings. The owner sees eventual
removal of extension-only build needs as an opportunity to use a locally
installed, versioned executable independently of project rebuilds.
Retain the recommended Cargo route for now.

Use the command of the invoking worktree for dispatch. In this repository
the Cargo alias builds the local workspace's package. The CLI runs review
in that process. The principal checkout provides shared storage, giving
it no special authority to supply the executable. Distinguish the invoking
binary from the revision under review and its project guidance. Exercise
dispatch from a feature checkout whose binary differs from main.

Use /proc/self/exe for direct internal child launches on Linux, passing
the embedding prefix. Test the actual coordinator and runner across a
rebuild. Resolve this path in the process launching its own successor.
Passing it as the program to an intervening launcher would refer to
that launcher instead.

Version the persisted operation format separately from the executable
release. Permit compatible builds to cooperate across worktrees. Include
the meaning of stored actions, claims and continuation data when judging
compatibility. Identical SQL layouts alone cannot establish that two
executors agree on when a launch is safe. Local temporary state has
limited value across upgrades. Outstanding processes, leases and possible
paid launches still require reconciliation.

Coordinate incompatible changes across
worktrees sharing state. Finish or stop outstanding operations and
reconcile uncertain attempts before switching formats. Use an isolated
clone to develop an incompatible change while other work continues.
Avoid automatic migration of unfinished operations and per-operation
binary copies. Preserve available reports and recovery leads. Test that
an incompatible invocation cannot reset the shared worker count, reclaim
a live lease or retry an uncertain launch.

Give a useful diagnostic when the format is incompatible. Preserve
available evidence and identify which operations cannot continue. A
compatible build can resume work without reconstructing the exact binary.
The owner accepted the broader design principle P1a in
`path@knowledge-architect@docs/proposed-principles.md`. Track future
distribution choices in `issue@knowledge-architect@distribution-without-rust-extensions`.
