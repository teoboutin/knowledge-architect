# Investigate

%% See `design@methodology@delegating-investigations`.
Use the same investigation techniques in the main session and on an
assignment. “For the main session” covers commissioning and using
results. An assigned investigator reports to the caller, who decides how to use the result.

## Essential responsibilities

%% See `design@methodology@configured-workflow`.
{{fragment:mandatory}}

- **Establish what the evidence supports.** Check consequential premises.
  Distinguish what you observed, what someone reported and what you infer.
- **Test the answer against its use.** Pursue plausible ways it could
  mislead the person relying on it. Identify important limits and gaps.
- **Notice discoveries worth preserving.** Keep enough of their grounds
  for someone to understand and challenge them. On assignment, include
  these discoveries in your report.

## What are you trying to establish?

Start with the uncertainty that matters. Ask what different answers would
change for the reader, the proposed decision or the repair. Sometimes a
reproduction or a clear explanation is the whole task.

| Purpose | A useful question |
| --- | --- |
| Understanding | How does this input become a result? |
| Diagnosis | Why did this accepted input fail today? |
| Identifying constraints | Which commitments and earlier choices constrain a repair? |
| Impact analysis | Who else uses the representation we might change? |
| Verification | Does the documented limitation still hold? |
| Exploration | What alternatives might remove the limitation? |

These purposes often overlap. Let the evidence change the question.
A surprise, a contradiction or an expensive finding can be worth
preserving even when the request was just for an explanation.

## Find the knowledge behind the answer

%% See `design@knowledge@kinds-of-account`.
Choose a starting point by the question you need to answer.

| Where to look | What it can tell you | What to check |
| --- | --- | --- |
| Working document, often under docs/plans/ | What are people trying, what have they settled and what remains open? | Check for corrections and distinguish a proposal from a result. |
| Maintained project record | What should guide work today, and why? | Identify the kind of claim, its grounds and whether it applies here. |
| Historical material, including earlier revisions and saved exchanges | How did this understanding develop? | Recover the surrounding question, later corrections and the conditions at that revision. |

A measurement can appear in all three. A plan may explore whether it
explains a delay. A maintained account can give the limits under which
the result holds. An earlier exchange can explain why the team first
suspected that cause.

%% See `design@knowledge@project-map`.
Use the project map in your role or AGENTS.md to choose a starting component.
Run `{{command}} anchors` to locate its registers and see which
other locations carry records. If a choice could reflect a shared
requirement, look in the enclosing component for the problem that
led to it. Compare a sibling when that would distinguish a common
constraint from a local workaround.

%% See `design@knowledge@recognising-relevance` and `design@knowledge@reading-in-context`.
A new use can depend on knowledge nobody has cited from this component.
Compare the questions and register names in “Where knowledge goes”
with the behaviour at stake. Scan the design outline for internal
headings that reveal concerns hidden by a subject's title. Grounding
and custom subject inventories show only titles within each area.
Open plausible subjects before ruling them out.

%% See `design@query@selection-by-tag`.
A design can record agreed behaviour that nobody has built yet. For an
ordinary change, the relevant subjects tell you about the gaps that
matter, including those of premises they declare. Look across the project
when the question itself is what remains to be done.

| When you are | What the list can show |
| --- | --- |
| Planning work or ordering a roadmap | Agreed changes that could come first or that the work would build on |
| [Assessing the record](handbook:methods/assessment.md) | Marks nobody narrowed after the work landed |
| Preparing a release | Limitations users may need to hear about |

Try `{{command}} show 'register@*@design' --tag implementation-gap`.
Add `--bodies` to read the subjects, or name one component or area.
A listed gap has no priority or owner by itself. Check for an issue or
a plan. An unmarked limitation will be missing from the list.

For conventions shared across a collection, check its introductions.
An area with no subjects contributes nothing to an entry count or
a division of subjects among investigators.

One matching implementation shows that an approach is possible.
Before treating it as a convention, look for a use with different
constraints or a deliberate exception.

For a project decision, read the goals, principles and operating
assumptions in full. A title can hide the condition that makes a rule
relevant. Reuse complete, current readings already in context.

- Read docs/goals.md or, for a split register, the files in docs/goals/.
  `{{command}} show register@goal` gives an index.
- Read docs/principles.md and docs/assumptions.md separately. If the
  generated copies are missing or stale, use `{{command}} show principles`
  and `{{command}} show assumptions` in separate calls. Recover any
  missing ranges if the harness truncates a result.

Follow a declaration back to its design subject when its grounds matter.
The listed applications give leads. Other work can depend on it too.

Look for intended uses, priorities and conditions that change how
you would judge an alternative. Check local guidance for knowledge specific
to this project, including custom registers. Empty homes tell you little
about what the owner needs.

### Where else can I find the answer?

The “Where knowledge goes” table gives you starting points. Follow the
question into the places where people use that knowledge too.

| Question | Where to look | What to check |
| --- | --- | --- |
| What have users been told they can rely on? | README, user guides, command help | Look for a promise the implementation may have stopped fulfilling. |
| What must callers establish? | API documentation, types and signatures | Consider callers outside the repository too. |
| Why does this detail matter? | Nearby comments and their citations | Try removing it in thought. Which cases would become indistinguishable? |
| Why phrase an instruction this way? | Comments in the authored source | Look for an explanation deliberately omitted from the delivered text. |
| Which behaviours have been examined? | Tests and fixtures | Ask whether the expectation protects an intended outcome or an incidental choice. |
| How did this situation arise? | Git history, earlier plans and saved discussions | Look for later corrections and check what still holds. |

In the main session try `{{command}} journal search 'term'` and
inspect the original with `{{command}} journal show ID`. Missing
results can reflect gaps in capture. On assignment, use the evidence
routes provided by the caller. A worker's own session may have a
different journal.

%% See `design@methodology@component-cut-grounds`.
When starting in one component, check the design maps of enclosing
components up to the project root. A shared assumption or obligation
can govern several implementations without appearing beside each one.
Follow the relevant behaviour across component boundaries. Search for
names from both sides of an interface, earlier names in history, and terms
a user would use to describe the effect. Read the relevant design subjects
for the reasons behind choices and alternatives set aside.

%% See `design@methodology@recovering-reasoning`.
### When is a search through history worth the effort?

Usually the current explanation and a check of what holds today
suffice. Look deeper when the question is how a practice evolved
or a missing reason could change what someone keeps, challenges
or removes.

| What prompts the search? | What could change the answer? |
| --- | --- |
| A costly restriction | A failure or commitment that still matters |
| Unconvincing reasoning | A missing premise or a later correction |
| A seemingly complete replacement | A less visible problem the old solution addressed |
| A recurring difficulty | What happened when people tried an earlier remedy |
| Reorganising or retiring knowledge | What readers could discover from the old presentation |

Look on both sides of the change. What led to it? What did the next
repair reveal? For a substantial search the main session can usually
delegate to an [investigator](handbook:roles/searcher.md). Ask for the
evidence behind consequential conclusions, contrary indications and
limits.
See [recovering knowledge](handbook:references/knowledge/recovery.md)
for an example assignment and ways to follow changing terminology,
deleted records and conflicting accounts.

### Has someone already investigated this symptom?

Before treating a problem as new, look for earlier measurements,
causes already ruled out and reasons a repair might have to wait.
The symptom and its cause can belong to different components.

Try `{{command}} issues missing` to look for “missing” in issue
titles and identifiers across the project. A first argument that names
an anchor selects that anchor. Try other terms or search issue bodies
if a title search misses the symptom.

%% See `design@methodology@code-change-reads-its-record`.
### Follow a connection in either direction

Suppose you have found the line causing a failure. You still need to
know which behaviour a repair must preserve. Try these starting points.

| Starting point | What to try |
| --- | --- |
| A line of code, test or instruction | Look for a citation in a nearby comment. For a project addition, check the [handbook sources](handbook:references/handbook.md) in .knowledge-architect/handbook-src/. Shared methods come from the tool and their source may be absent here. Follow the citation to see why the distinction matters. |
| A design subject or issue | Give its citation to `{{command}} show`. Look among incoming references for code, tests or instructions that apply it and issues that call it into question. |
| A file | Ask who names the file itself. For instance, in a component with anchor `parser`, try `{{command}} show path@parser@src/input.rs`. This can find an issue about the file even if the file never mentions it. |

Use `{{command}} anchors` to find the component names and register
locations. For a design subject, substitute its component anchor and
identifier in `design@<component>@<id>`. For example, a parser
project might use `{{command}} show design@parser@invalid-input`.
A test in another component might cite the same subject as the code.
Read the assertion to see which interpretation the test protects.

An incoming reference gives you a place to investigate. Read the
surrounding passage to learn what connects the two. A missing result
can mean that nobody left a pointer or that the file lies outside
the scan.

The built-in scan reads Markdown and Rust files (`.md` and `.rs`)
and skips excluded paths. A CI workflow or Cargo configuration can
mention the same design without appearing in the results. Search
the tree for the literal identifier too. For example, try
`git grep -F 'design@parser@invalid-input'` for tracked files.

Look for consumers of a changed contract as well as definitions.
Follow callers and search for the behaviour in other words. When
adding something new, look at comparable operations. There may be
no local comment yet to tell you what matters.

%% See `design@methodology@testing-an-answer`.
### What would settle the question?

Test a consequential premise before relying on it. Start by stating
what you need to know about the tool or system.

- **Documented intent.** What does the project promise? For ordinary
  use, follow the instructions for your version. You can usually try
  the documented operation without reading its implementation.
- **Observed behaviour.** What happened with these inputs and settings?
  Try a case where competing explanations predict different results.
- **Implementation knowledge.** What explains the result? Trace the
  relevant path when a result surprises you or you need to rely on
  a property beyond what the documentation or an example establishes.

| Question | How to check |
| --- | --- |
| How do I write a citation? | Follow the documented syntax and examples. |
| Did the scanner recognise this particular citation? | Run `{{command}} show` on the target. Look for this use among its incoming references. If the use is missing, check the revision, scan boundaries and any unreadable files reported by `{{command}} check`. A passing check alone can miss ignored text. |
| Have I found every use? | Establish which files and forms the scanner covers. Search outside that scope and look for earlier spellings and uncited uses. |
| Is the scanner correct? | Compare its recognition logic with the documented rules. Test cases where plausible interpretations differ. |

**Follow the property to the point where it matters.** If the caller
needs to retrieve a worker's report after cleanup, seeing the worker
write the file settles only the first step. Try a disposable example.
Once the report has been collected and the temporary directory is
gone, can the caller retrieve the expected contents through the usual
interface? Releasing a checkout can leave files in place until reuse.
Reading a leftover file there could give false confidence.

When a test, a design entry and a run disagree, ask which evidence
would distinguish a defect from an outdated expectation. The code
itself can be the source of the error.

When only the owner can establish intended uses or operating conditions,
identify the question for them. An assigned investigator passes it to
the caller.

For an external dependency, check the relevant version and preserve
the source or a reproducible observation.

%% See `design@methodology@reuse-investigations`.
%% See `design@methodology@testing-an-answer`.
### What could make a convincing answer misleading?

Try giving the answer now. Imagine someone acts on it and gets a
surprise. What might you have missed? Look for an observation that
would distinguish your explanation from another plausible one, or a
case where the answer would change.

When a decision depends on what an operation changes, inspect the
result where the next reader or operation will use it. A warning can
accompany either preserving input or converting it. Compare the
stored value with the input to distinguish those outcomes.

Suppose you have only the file the importer received. A field is empty.

| Question | What a first answer could miss | How to investigate |
| --- | --- | --- |
| Why did the import fail? | The instrument may have left the field empty, or the value may have been lost in transfer. | Obtain the original export and compare that field with the received copy. |
| Would the proposed importer fit this project? | Accepting gaps could break a calculation that assumes one sample per second. | Follow a gap into a caller. Try a calculation spanning it and compare the result with what users expect. |
| How does the instrument represent missing samples? | A live export and an archive might use different conventions. | Check which modes the manual covers and examine a sample from each mode the answer needs to cover. |

If the field was already empty in the original export, you can rule
out loss in transfer for that value. You still have little basis for
a claim about every export mode. Match the reach of your conclusion
to the cases you could examine.

### Can you use an earlier investigation?

Start with the claim you need. What did the earlier investigation
actually establish? Compare the conditions that could change the
answer, such as the version, inputs and way the operation was invoked.
If the evidence supports the claim under your conditions, use it.

Suppose someone showed that a command omits files ignored by Git.
You want to use its inventory to count all the files in an experiment.
Could the instrument write samples to an ignored directory? Check the
destination. Repeating the original experiment with the command alone
would leave the important question unanswered.

If a consequential gap remains, look for a check that could settle it.
A new release might have replaced the file discovery mechanism. Try
the new command with a sample in an ignored directory. If you need to
establish completeness across all input locations, compare with an
independent inventory or trace how each location enters the result.

For an independent assessment, consider how the original method could
have missed a case even if the conditions have stayed the same.

%% See `design@methodology@learning-from-other-systems`.
## When the answer depends on knowledge outside the project

What could another source establish? A project may know which results
it needs to reproduce. To understand why a numerical routine loses
precision, you might need a description of the algorithm, the library
version in use and a calculation on the project's own data.

| Purpose | Where to start | What to watch for |
| --- | --- | --- |
| Establish an external fact | Compare a dependency's documentation with a run on the relevant version. | An observed behaviour can change without breaking a promise. |
| Interpret an external requirement | Read the applicable edition of the specification, including definitions and exceptions. | Another implementation can illustrate a reading and still violate the specification. |
| Survey prior art | Find another system facing the same engineering difficulty. Trace its solution through a difficult case. | A mechanism may depend on conditions we cannot assume. |
| Explore available capabilities | Try a library or tool against an important use and a likely failure. | Similar feature names can conceal different guarantees. |
| Understand a predecessor | Follow what users supplied, understood and relied on through the earlier system. | Copying the interface can still lose a distinction its users needed. |
| Acquire technical understanding | Look for a derivation or worked example. Try a case near the limits of its assumptions. | A result for independent measurements may fail when two readings share a source of error. |

### Which ideas transfer?

Name the difficulty in terms another field might recognise. Suppose
you need to show which explanations depend on a disputed finding.
A build system also has to find things affected by a change. Follow
how it discovers dependencies and what happens when one goes undeclared.

Try its approach here. Following incoming citations can identify
explanations worth checking. An author may have relied on the same
finding without citing it. What would let you claim that you found
every use? The survey can suggest a useful search even when you cannot
transfer the other system's guarantee.

Look for the conditions that make a mechanism work. Compare an
ordinary use with one where those conditions fail. Keep what you
observed separate from what you infer would work here.

### When replacing an existing system

Try a task familiar to a user of the old system. Follow the input,
choices, outputs and failures. Which distinctions does the user rely
on? Where can they still make those distinctions in the replacement?

Suppose a study produces many files but the researcher declares a
subset for verification. A new tool lists every output. Can someone
still tell which files must be checked? Try writing the verification
command using the new interface.

A missing distinction can expose a lost capability, a need now met
elsewhere or a difficulty that disappeared with the old approach.
Recover why it mattered before deciding which. Try this within a
project too, especially when a refactor moves a responsibility.

### How far to take a survey

Checking an outside source can be part of ordinary investigation.
If a survey would substantially extend the undertaking or consume
significant resources, explain what you hope to learn, where you
would look and the likely cost. The main session discusses expansion
with the owner. An investigator brings the proposal to the caller.

Bound the search by its purpose. If it also establishes a costly fact
useful elsewhere, consider preserving it with its source and limits.
That discovery need not extend the investigation.

%% See `design@methodology@record-searched-before-the-work`.
## What has become relevant since you started?

Suppose a command reads the same file many times. You trace the delay
to parsing and propose keeping the parsed data in memory. Someone
suggests saving it for the next run too.

The problem is still slow loading. The second proposal introduces a
choice about trusting data from a previous run. Can someone edit the
file between runs? Could a different version of the program interpret
the same bytes differently? Look at the ways people use and update
the file, even if none of them mention performance.

Try describing the new choice without naming the proposed mechanism.
A search for “cache” could miss a promise that an edit made outside
the program takes effect on the next run.

### Try reading the record as if the change had shipped

Pick an explanation that someone might rely on. Walk through its
example with the proposed change in place.

- Which statement would now mislead the reader or need a qualification?
- Who would now be relying on a rule written for someone else?
- Which argument would lose a premise? What problem could return?

If the program reuses stale data, the promise about outside edits
gives you a reason to challenge the proposal. If the change honours
the promise but replaces the mechanism, someone maintaining the
command may still need a new explanation of how it works.

Keep the findings that still apply. A known freshness guarantee may
settle the question immediately. If you discover that several programs
share the file, follow the consequences into their uses too. Widen
the investigation when the new choice calls earlier boundaries into
question.

%% See `design@methodology@recognise-valuable-knowledge`.
## Notice discoveries while the question is open

Once you know why something happened, it can be hard to remember
what made it surprising. Notice where your understanding changes.
These are examples of occasions to pause. Follow the questions that
help with the work. They require no inventory of discoveries.

| Occasion | Question to try | Example |
| --- | --- | --- |
| Surprise | What did I expect and why was it wrong here? | Git reported failure after registering a worktree. |
| Context the owner supplies | What did they take for granted that the project alone could never tell me? | Operators run imports on a shared machine, even though the examples all show one user. |
| Correction | What did we misunderstand? Did the project or its instructions lead us there? | The owner meant to discard edits in a checkout but reuse its build products. |
| Difficulty | What did I have to piece together? | Understanding an obscure validation rule took a comparison of three versions of an import format. |
| Disagreement | Which premises, priorities or readings differ? | A scientist wants the original samples preserved. An operator expects cleanup to remove all inputs. |
| Distinction | Which apparently similar cases need different treatment? | A failed import can leave an empty reservation or a partially populated dataset. |
| Compromise | Which desirable properties competed, and what decided the balance? | Operators accepted slower imports to keep the last complete dataset available. |
| Generalisable reasoning | Where else would this argument help? Where would it mislead? | Retaining the last good input helps recovery but may violate a deletion commitment. |
| Changed circumstances | Which conditions made the old solution reasonable? | A restriction dating from single-machine use now prevents shared access. |
| Unexpected consequence | Who else might have to reconsider something? | A change to rounding also affects a downstream alert threshold. |

### How far does the discovery take you?

Suppose a user asks whether a failed import could have left files behind. You find a partial dataset
under the expected name. Separate three questions as you investigate.

| Question | How the answer develops |
| --- | --- |
| **What have we noticed?** | The command failed and the directory contains some samples. A previous run might have left them there. |
| **What have we established?** | Repeating the failure in an empty destination leaves newly written samples. This establishes that this importer can leave partial output under these conditions. We still do not know which run wrote the files the user found. |
| **What should another contributor inherit?** | Someone adding retries needs to know what can survive failure, how to reproduce it and which assumptions about existing files still need checking. |

Choose separately how far to investigate, what to repair now and
what to preserve. Reproducing the partial output may answer the request.
A quick look at the next processing step might reveal a more serious
risk. Could it silently accept incomplete samples? If pursuing that
question would expand the undertaking, explain the risk to the person
who asked and discuss the scope before proceeding. Keep the observation
and the suspected consequence distinct when describing the risk.

## Choose a search approach

| Approach | Use it to | Watch for |
| --- | --- | --- |
| Exploratory search | Follow promising leads and look for contrary evidence. | A distant dependency or a different vocabulary can hide an important connection. |
| Independent challenge | Find what the original choice of evidence could have hidden. | Starting from the same list can reproduce the same omissions. |
| Systematic examination | Answer a question across a stated corpus, such as every goal during a change of direction. | An exhaustive pass over a poor selection can miss the issue entirely. |

Start with exploration for ordinary investigations. If coverage matters,
define the corpus, including which project registers it spans. Separate the
requested scope, assigned material and reported coverage. Receiving
a report alone establishes little about what a reader understood. An
inventory can help readers navigate without prescribing a verdict per item.

%% See `design@methodology@record-searched-before-the-work`.
### What could the selection have hidden?

Consider an independent challenge when a consequential choice depends
on finding no other users, constraints or contrary evidence. Even a
careful reading of every selected file can miss the same thing.

For example, the team plans to drop an export column. Nobody using
the importer reads it. What else might depend on that column?

- **Give a second reader a fresh starting point.** Share the question,
  proposed change and relevant operating conditions. Let the reader
  form a view before showing them the first search or its conclusions.
  For a managed investigation, use the `searcher` role.
- **As that reader, try another way in.** Who receives the export?
  Browse the project map and record titles, follow a sample file into
  a plotting script or look for the quantity under its scientific
  name. Open promising sources. A script that reads column seven
  by position may never mention its name.
- **Compare what the searches reached.** Explain which connection
  changes the choice and why. A script reading the wrong quantity
  after the change demonstrates an effect. A reference to an external
  analysis is a lead. Say what would settle it. Identify any leads
  you can now set aside and explain why.

If a plan lists the affected consumers, ask the reader to look for
consumers before opening the plan. Someone who has already read it
can still find omissions. Their search may follow the same assumptions
about where to look.

## Decide when you know enough

%% See `design@methodology@testing-an-answer`.
Consider the strongest remaining doubt. What would change if it proved
well founded? Look further when an error could silently affect other
uses or a small check could settle a costly question.

- **The evidence suffices for this use.** Explain the conclusion,
  what supports it and the limits that matter. You can stop when
  further checks are unlikely to affect the decision.
- **An important question remains beyond reach.** Give the partial
  answer. Say what prevented you from going further, what could
  settle the question and which decisions still depend on it.
  An assigned investigator brings that gap to the caller.

## For the main session

If a result surprises you, contradicts the record or took real effort
to establish, consult [recording](handbook:methods/record.md) while
the evidence is available, even if the request was just for an explanation.

%% See `design@methodology@delegating-investigations`.
### When should the main session delegate?

Prefer delegating a substantial search when you can give someone
the context they need and use their findings without following every
step. A survey, tracing an unfamiliar subsystem, exploring an alternative
design or recovering earlier reasoning can involve many reads that
would displace the discussion you need to keep in mind.

Try describing what you will do with the answer. If you need to reason
about the same details throughout the next step, investigating directly
may save a second reading. You could still delegate a narrower question
or seek an independent perspective on a doubtful premise.

### What would make the answer useful?

Give the [investigator](handbook:roles/searcher.md) the question, what
depends on it and relevant circumstances. Make the proposal available
if it differs from the assigned revision. Distinguish promising leads
from limits on what they may examine. A partition gives a reader
somewhere to start. Say explicitly when every entry needs attention.

Check what the investigator can actually use. A survey may require
web access. A question about the owner's intent may require an
exchange missing from the checkout. Supply the relevant material,
choose a worker with suitable access or handle that part yourself.
For an independent reading, consider what seeing another investigator's
conclusion would give away.

Explain what you will use later. For example, two investigators might
examine the same instrument export.

- To preserve evidence about the format, ask for a finding someone
  can reuse. Which version, settings, samples and observations support
  it? Where can another reader check them?
- To judge a proposed importer, ask which existing assumptions the
  export would break. What input exposes the problem? What choices
  remain open?

For parallel searches, try complementary questions. One investigator
could trace current callers while another looks for upgrade hazards.
Decide whether sharing early findings would
help discovery or undermine an independent reading.

%% See `design@methodology@agent-definitions`.
### Launch an investigator

In Claude Code and Codex, launch the agent `knowledge-architect-investigator`.
It has its role in context. You need no permission for this. Name in the assignment the checkout to read
and a scratch directory of its own. Take a slot with
`{{command}} worktree take` when it needs a fixed revision or has to build
or edit something, and say that the checkout is a pool slot. The slot
comes with a scratch directory. Without one, create a directory for each
investigator where the project keeps temporary files. The investigator
then only reads the checkout.

In Codex an agent receives your whole conversation unless you pass
`fork_turns: "none"`. An investigation can use what you know. For an
independent reading, start fresh and check whether the assignment gives
your own answer away.

It replies with a summary and leaves the full report in its scratch
directory. Collect the report before you release a slot. See
[Review](handbook:methods/review.md#collect-the-report-before-releasing-the-checkout)
for what to check first.

%% See `design@cli@launching-routes-say-so`.
### Which resources should a managed search receive?

This route remains for a worker from another harness. On Linux,
consult `{{command}} operation start --help`. For example,
to preview a search through this session, choose an available
worker and adapt this assignment.

    {{command}} operation start --purpose search --worker claude --role searcher \
      --summary 'Check our export discussion' --journal \
      --task 'Which examples did the owner give for archived readings? Check later corrections.'

Choose `--journal` at launch if the investigator needs earlier reports
or exchanges. Follow-ups and replacements keep the same choice. The
helper defaults to the launching session through initial dispatch.
Check that the exchange you need is available. Without an identified
session the default view starts empty.

For earlier work, start with history and saved exchanges. If one file
matters, check its origin and supply it with `--material PATH`. For an
independent reading, consider withholding previous conclusions.

Before relying on a partition for coverage, check the record with
`{{command}} check`. A goal with no identifier can disappear from a
partition even when the preview looks complete.

Check the preview for resources, subject revision, selected filenames,
tasks, worker count and size of any partitions.
A concurrency limit bounds simultaneous work. Each launch spends quota.
Add `--launch` to dispatch and use the preview's `--expect` value to
refuse a changed assignment. The journal itself can advance until launch.

%% See `design@methodology@search-record-kept-per-occasion`.
### Keep useful reports with the work

When working from a [plan](handbook:methods/plan.md), normally save
substantive investigation reports in its `material/` directory as
they arrive. This includes a search that ruled something out or
left an important question open. A later implementer may need the
examples the summary left out. A future investigator may need to
know which possibilities someone actually examined.

Keep the report substantially as received, subject to project
publication rules. Link it from the plan where the question arises.
Give enough context to identify the question, what the investigator
examined and which revision or draft they saw. Keep later corrections
distinct. A report can be useful before anyone has validated its claims.

### What can you rely on?

When using a report, compare its actual scope with the conclusion
you need. Ask what could make a consequential finding misleading.
If the report only covers live exports, check the archive format
before relying on the finding for both. If a disagreement turns on
one test input, examine that case. Use the report directly where
its evidence and limits already settle the question.

[Record](handbook:methods/record.md) useful discoveries while the reasons
are available, including costly findings beyond the original question.
A lead can stay tentative. For unresolved choices, take the evidence and
its limits into [design](handbook:methods/design.md).
