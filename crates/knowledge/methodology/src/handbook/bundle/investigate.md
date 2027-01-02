# Investigate

%% See `design@methodology@delegating-investigations`.
Use the same investigation techniques in the main session and on an
assignment. “For the main session” covers commissioning and using
results. An assigned investigator reports to the caller, who decides how to use the result.

%% Each line links to what says how to do it, per `design@methodology@methods-gathered-by-subject`.
## Essential responsibilities

%% See `design@methodology@readers-are-told-what-binds`.
{{fragment:mandatory}}

1. **Establish what the evidence supports.** [Check consequential premises](#what-would-settle-the-question).
   Distinguish what you [observed](#how-far-does-the-discovery-take-you), what someone reported and what you infer.
2. **[Test the answer against its use](#what-could-make-a-convincing-answer-misleading).** Pursue plausible ways it could
   mislead the person relying on it. Identify important [limits and gaps](#decide-when-you-know-enough).
3. **[Notice discoveries](#notice-discoveries-while-the-question-is-open) worth preserving.** Keep enough of their grounds
   for someone to understand and challenge them. On assignment, include
   these discoveries in your report.

## What are you trying to establish?

Start with the uncertainty that matters. Ask what different answers would
change for the reader, the proposed decision or the repair. Sometimes a
reproduction or a clear explanation is the whole task.

%% These are prompts. An agent knows each of them and may not think of it, per `habit@agents@raises-only-what-the-context-suggests`.
| Purpose | A useful question |
| --- | --- |
| Understanding | How does this input become a result? |
| Diagnosis | Why did this accepted input fail today? |
| Identifying constraints | Which commitments and earlier choices constrain a repair? |
| Impact analysis | Who else uses the representation we might change? |
| Verification | Does the documented limitation still hold? |
| Exploration | What alternatives might remove the limitation? |

These purposes often overlap. Let the evidence change the question.

## Choose a search approach

| Approach | Use it to | Watch for |
| --- | --- | --- |
| Exploratory search | Follow promising leads and look for contrary evidence. | A distant dependency or a different vocabulary can hide an important connection. |
| [Independent challenge](#what-could-the-selection-have-hidden) | Find what the original choice of evidence could have hidden. | Starting from the same list can reproduce the same omissions. |
| Systematic examination | Answer a question across a stated corpus, such as every goal during a change of direction. | An exhaustive pass over a poor selection can miss the issue entirely. |

Start with exploration for ordinary investigations. If coverage matters,
define the corpus, including which project registers it spans. Separate the
requested scope, assigned material and reported coverage. Receiving
a report alone establishes little about what a reader understood. An
inventory can help readers navigate without prescribing a verdict per item.

## Find the knowledge behind the answer

%% See `design@knowledge@kinds-of-account`.
Choose a starting point by the question you need to answer.

| Where to look | What it can tell you | What to check |
| --- | --- | --- |
| Working document, under docs/work/ | What are people trying, what have they settled and what remains open? | Check for corrections and distinguish a proposal from a result. |
| Maintained project record | What should guide work today, and why? | Identify the kind of claim, its grounds and whether it applies here. |
| Historical material, including earlier revisions and saved exchanges | How did this understanding develop? | Recover the surrounding question, later corrections and the conditions at that revision. |

%% See `design@knowledge@project-map`.
Use the project map in AGENTS.md to choose a starting component.
Run `{{command}} list` to see how much each component and location
records. If a choice could reflect a shared
requirement, look in the enclosing component for the problem that
led to it. Compare a sibling when that would distinguish a common
constraint from a local workaround.

%% See `design@knowledge@recognising-relevance` and `design@knowledge@reading-in-context`.
A new use can depend on knowledge nobody has cited from this component.
Compare the questions and register names in “Where knowledge goes”
with the behaviour at stake. Scan the inventories of design, grounding
and any register of the project's own explanations. Internal headings
can reveal a concern hidden by a subject's title. They are the author's
choice, so open plausible subjects before ruling them out.

%% See `design@query@selection-by-tag`.
A design can record agreed behaviour that nobody has built yet. For an
ordinary change, the relevant subjects tell you about the gaps that
matter, including those of premises they declare. Look across the project
when the question itself is what remains to be done.

Try `{{command}} show 'register@*@design' --tag implementation-gap`.
Add `--bodies` to read the subjects, or name one component or area.
A listed gap has no priority or owner by itself. Check for an issue or
a plan. An unmarked limitation will be missing from the list.
The list helps to plan work, to [assess the record](handbook:references/assessment/knowledge.md), where it shows marks that nobody narrowed, and to find
limitations that the users of a release may need to hear about.

For conventions shared across a collection, check its introductions.

One matching implementation shows that an approach is possible.
Before treating it as a convention, look for a use with different
constraints or a deliberate exception.

%% See `design@methodology@principles-and-methods-are-read-in-full`. The owner holds that these are always needed. The reason stands in AGENTS.md.
Read docs/assumptions.md in full before you conclude anything from what you observe, and docs/principles.md before you take a decision.
Before a choice that could change what the project does for its users, what they can rely on or what it
spends effort on, read the goals too, in docs/goals.md or the files in docs/goals/. Use your
file reader, one file at a time. Do not repeat a complete and current reading that you still have in context.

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

The conversations behind recent work may still be on this machine.

- `{{command}} transcript search '(?i)term'` finds a word, ignoring case. Add `--session SESSION` to stay in one session.
- `{{command}} transcript list --containing 'words the owner typed'` finds a session.
- `{{command}} transcript show SESSION --from-line N` reads around a result.

A harness can delete old transcripts, so finding nothing does not show that
nobody discussed it. Older discussions may be saved in Git history or
beside a plan. If you were asked for an independent reading, leave these
alone unless the assignment includes them.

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
Before you assign one, read the
[example assignment](handbook:references/knowledge/recovery.md#give-a-substantial-search-to-an-investigator). If you carry out a substantial search through history yourself, read the whole page first. It has ways to follow changing terminology,
deleted records and conflicting accounts.

### Has someone already investigated this symptom?

**Before you treat a problem as new, search the record for it.** Look for earlier measurements,
causes already ruled out and reasons a repair might have to wait.
The symptom and its cause can belong to different components.

Use `{{command}} search` with synonyms and the words that the author may have used instead, such as
`{{command}} search missing reading empty blank field gap corrupt parser`.
An entry that matters can be missing, so if nothing fits the problem, search once more in other words. Two searches are enough to go on, though they do not show that nobody met it. To go through the titles of one kind, use `{{command}} list issue` or
`{{command}} list design`, with `--in <component>` for one component.

%% See `design@knowledge@where-knowledge-was-lost` and `design@knowledge@learning-from-our-own-use` for why this stands in a method.
**If the project knew it and someone overlooked it, find out [where that knowledge stopped](handbook:references/assessment/knowledge.md#why-did-someone-miss-what-the-project-knew) before you change the record or an instruction because of it.** The repair of the software need not wait. Writing it down a second time does not help whoever read it and misunderstood.

%% See `design@methodology@code-change-reads-its-record`.
### Follow a connection in either direction

Suppose you have found the line causing a failure. You still need to
know which behaviour a repair must preserve. Try these starting points.

| Starting point | What to try |
| --- | --- |
| A line of code, test or instruction | Look for a citation in a nearby comment. For a project addition, check the [handbook sources](handbook:references/handbook.md) in .knowledge-architect/handbook-src/. Shared methods come from the tool and their source may be absent here. Follow the citation to see why the distinction matters. |
| A design subject or issue | Give its citation to `{{command}} show`. Look among incoming references for code, tests or instructions that apply it and issues that call it into question. |
| A file | Ask who names the file itself. For instance, in a component with anchor `parser`, try `{{command}} show path@parser@src/input.rs`. This can find an issue about the file even if the file never mentions it. |

Use `{{command}} list` to find the component names and register
locations. For a design subject, substitute its component anchor and
identifier in `design@<component>@<id>`. For example, a parser
project might use `{{command}} show design@parser@invalid-input`.
A test in another component might cite the same subject as the code.
Read the assertion to see which interpretation the test protects.
To read a few entries, give their citations to one call. That is faster
than a loop. Split a long list, since a harness may cut a long result
down to its beginning. To see only what cites each entry or file, add `--references-only`.

An incoming reference gives you a place to investigate. Read the
surrounding passage to learn what connects the two. A missing result
can mean that nobody left a pointer or that the file lies outside
the scan.

The built-in scan reads Markdown, Rust, and the comments of TOML and YAML files,
and skips excluded paths. The references that `{{command}} show` gives end with the other places
that hold the citation, such as a shell script or the script of a CI step. No check resolves those. It leaves out excluded paths,
and the material of working documents. To see these too, search the tree for
the literal identifier. For example, try
`git grep -F 'design@parser@invalid-input'` for tracked files.

Look for consumers of a changed contract as well as definitions.
Follow callers and search for the behaviour in other words. When
adding something new, look at comparable operations. There may be
no local comment yet to tell you what matters.

%% Readers found the right entry and set it aside, per `issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts`. See `design@methodology@try-the-change-on-an-entry-before-setting-it-aside`.
### Read each entry as if the change had shipped

**Before you set aside an entry on the area you change, read it as if the change had already shipped.** Do the same for a change that you examine for
someone else. An entry can govern
the change without naming anything in the draft. If you only compare the words, it looks unrelated. If it has an example, walk through it with
the change in place.

- Which statement would now mislead the reader or need a qualification?
- Who would now be relying on a rule written for someone else?
- Which argument would lose a premise? What problem could return?

You need not do this for the whole record, nor write down a verdict for each entry.

%% See `design@methodology@maintaining-affected-knowledge`.
### Who draws a conclusion from what changes?

**Before you change or remove an entry, or a behaviour that one describes, find who relies on it.** Compare what a reader could conclude before and after. Replacing
“the exporter always includes a timestamp” with “the exporter can
include a timestamp” changes what an importer may assume. Look for
the code that reads the field and the explanation of why it is safe
to require it. A citation to the exporter can still lead to the
right place while the importer now relies on a promise nobody makes.

Use `{{command}} show` with the old citation while it still resolves.
Start with any declared applications. Read the other references
too. Which passages draw a conclusion from what changes?
A comparison may still be useful, a workaround may
need a different explanation, and a test may now protect the wrong
behaviour. No check reads the places listed under “In places that no check reads”, so
nothing else will remind you of them. Search for the literal identifier in excluded
paths. Search by concept too, with `{{command}} search`, and for other copies of the old sentence with `{{command}} search --phrase`. Tests and other callers can rely on a
premise without citing it.

Follow a change to the next
argument while the conclusion it uses is in doubt. Once it holds,
you can stop along that route. A caller that also reads the changed thing directly needs a look of its own.

### Is the record wrong, or the software?

Compare a finding with the scope of the existing claim. If the
software breaks a promise, the claim may be right and the software
wrong, so find that out first. If the claim is wrong today, correct the record promptly and check
who relies on it, even if you abandon the proposed work. If the remedy is
uncertain, read [Open an issue](handbook:references/knowledge/issues.md) and open one.

%% See `design@methodology@learning-from-other-systems`. Keep the occasion here, since someone who investigates reads this page and not the list of references.
## When the answer depends on knowledge outside the project

A project may know which results it needs to reproduce, and not why a routine loses precision. A specification,
a library, a system that faced the same difficulty or a derivation can then establish more
than another look at our own code. Unless you only look up a detail, read [Learn from outside the project](handbook:references/outside-sources.md) before you search them. It says where
to start for each and which ideas transfer. What works elsewhere depends on conditions that may not hold here,
so look for them before you rely on it.

For an external dependency, check the relevant version and preserve
the source or a reproducible observation.

### When you replace something

A distinction that users of the old solution rely on can disappear unnoticed. This holds
for a part of this project too, above all when a refactor moves a responsibility.
Before you replace it, read [how to compare with the old one](handbook:references/outside-sources.md#when-replacing-an-existing-system).

### How far to take a survey

Checking an outside source can be part of ordinary investigation.
If a survey would substantially extend the undertaking or consume
significant resources, explain what you hope to learn, where you
would look and the likely cost. The main session discusses expansion
with the owner. An investigator brings the proposal to the caller.

Bound the search by its purpose. If it also establishes a costly fact
useful elsewhere, consider preserving it with its source and limits.
That discovery need not extend the investigation.

## Test the answer

%% See `design@methodology@testing-an-answer`.
### What would settle the question?

Test a consequential premise before relying on it. Start by stating
what you need to know about the tool or system.

%% See `design@methodology@testing-an-answer`, "What does an issue settle?", and `habit@agents@reasons-from-a-wrong-premise`.
What a comment, a name or an issue says about behaviour is such a premise, since it can be wrong or outdated. **Nothing in an issue settles a question.** What the owner said there
may no longer be what they think or fit the project as it is, and an agent may have concluded too quickly. If it says that the owner refused or reserved something, ask them before you act against it.

- **Documented intent.** What does the project promise? For ordinary
  use, follow the instructions for your version. You can usually try
  the documented operation without reading its implementation.
- **Observed behaviour.** What happened with these inputs and settings?
  Try a case where competing explanations predict different results.
  Save the output of a failure before you try again, since the next run
  may replace it and the failure may not return.
- **Implementation knowledge.** What explains the result? Trace the
  relevant path when a result surprises you or you need to rely on
  a property beyond what the documentation or an example establishes.

| Question | How to check |
| --- | --- |
| How do I write a citation? | Follow the documented syntax and examples. |
| Did the scanner recognise this particular citation? | Run `{{command}} show` on the target. Look for this use among its incoming references. If the use is missing, check the revision and the scan boundaries. A use that cites an old name is missing from that list. The lookup then warns that some citations name nothing, and `{{command}} check` lists them all. A passing check alone can miss ignored text. |
| Have I found every use? | Establish which files and forms the scanner covers. Search outside that scope and look for earlier spellings and uncited uses. A text search that finds nothing can have missed a phrase wrapped over two lines, which `{{command}} search --phrase` finds. |
| Is the scanner correct? | Compare its recognition logic with the documented rules. Test cases where plausible interpretations differ. |

**Follow the property to the point where it matters.** If the caller
has to read a report after cleanup, seeing it written settles only the first step. Clean up, then retrieve it
the way the caller will. A leftover file can give false confidence.

When a test, a design entry and a run disagree, ask which evidence
would distinguish a defect from an outdated expectation. The code
itself can be the source of the error.

When only the owner can establish intended uses or operating conditions,
identify the question for them. An assigned investigator passes it to
the caller.

%% See `design@methodology@testing-an-answer`.
### What could make a convincing answer misleading?

**Before a choice rests on your answer, look for what would prove it wrong,** also when the choice is your own. The first explanation can fit all that you saw and still be wrong. Imagine someone acts on it and gets a
surprise. What might you have missed? Look for an observation that
would distinguish your explanation from another plausible one, or a
case where the answer would change. One serious attempt is usually enough, and a simple lookup that finds what you asked for needs none.

When a decision depends on what an operation changes, inspect the
result where the next reader or operation will use it. A warning can
accompany either preserving input or converting it. Compare the
stored value with the input to distinguish those outcomes.

Suppose an import failed on an empty field, and you have only the file that the importer received. The instrument may have left the field empty, or the
value may have been lost in transfer. Obtain the original export and compare.

If the field was already empty in the original export, you can rule
out loss in transfer for that value. You still have little basis for
a claim about every export. An archive might write gaps in another way than a live one. Match the reach of your conclusion
to the cases you could examine.

%% See `design@methodology@reuse-investigations`.
### Can you use an earlier investigation?

**When you rely on an earlier investigation, compare its conditions with yours.** One that was sound for another version or another kind of
input can mislead without a sign. Start with the claim you need. What did the earlier investigation
actually establish? Which conditions could change the
answer, such as the version, inputs and way the operation was invoked?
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

%% See `design@methodology@a-second-reader-looks-for-missed-users`.
### What could the selection have hidden?

**When a consequential choice depends on nobody else using something, have someone independent look for other users.** However
carefully you read the files you selected, you do not see a user in the others. Do it before the choice becomes costly to undo.

- Once is enough, whether during the design, for the plan or here. The second reader needs no third.
- For a small change, a reviewer of the change can do it, if they look for users first.
- You need nobody where a compiler, a test or another check reaches every place that could hold a user. A build of the workspace
  does not reach other projects, scripts or code for another system.
- An assigned investigator who was not sent for this tells the caller that it is needed.

Decide yourself whether other conclusions from an absence, such as finding no constraint or no contrary evidence, deserve the
same. It pays when nobody would notice the mistake.

For example, the team plans to drop an export column. Nobody using
the importer reads it. What else might depend on that column?

- **Give a second reader a fresh starting point.** Share the question,
  proposed change and relevant operating conditions. Let the reader
  form a view before showing them the first search or its conclusions.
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

%% See `design@methodology@investigate-again-when-the-work-changes`.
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

### Read the record again for the new choice

Search once in the words of the new choice, since your first search looked for something else. Then read what you find, and the entries
that you had set aside, [as if the new choice had shipped](#read-each-entry-as-if-the-change-had-shipped).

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
| Surprise | What did I expect and why was it wrong here? | The import reported a failure, and half of the samples were in the dataset all the same. |
| Context the owner supplies | What did they take for granted that the project alone could never tell me? | Operators run imports on a shared machine, even though the examples all show one user. |
| Correction | What did we misunderstand? Did the project or its instructions lead us there? | The owner meant to discard edits in a checkout but reuse its build products. |
| Difficulty | What did I have to piece together? | Understanding an obscure validation rule took a comparison of three versions of an import format. |
| Changed circumstances | Which conditions made the old solution reasonable? | A restriction dating from single-machine use now prevents shared access. |
| Unexpected consequence | Who else might have to reconsider something? | A change to rounding also affects a downstream alert threshold. |

### How far does the discovery take you?

Suppose a user asks whether a failed import could have left files behind. You find a partial dataset
under the expected name. Separate three questions as you investigate.

- **What have we noticed?** The command failed and the directory contains some samples, which a previous run might have left.
- **What have we established?** Repeating the failure in an empty destination leaves new samples. So this importer can leave partial output under these conditions, and we still do not know which run wrote the user's files.
- **What should another contributor inherit?** Someone adding retries needs to know what can survive a failure and how to reproduce it.

Choose separately how far to investigate, what to repair now and
what to preserve. Reproducing the partial output may answer the request.
A quick look at the next processing step might reveal a more serious
risk. Could it silently accept incomplete samples? If pursuing that
question would expand the undertaking, explain the risk to the person
who asked and discuss the scope before proceeding. Keep the observation
and the suspected consequence distinct when describing the risk.

As the main session, consult [recording](handbook:methods/record.md) if a result surprises you, contradicts the record or took real effort
to establish, while the evidence is available, even if the request was just for an explanation.
A lead can stay tentative.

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

%% See `design@methodology@delegating-investigations`, and `design@methodology@what-a-method-keeps` for why this part stays in the method.
### When should the main session delegate?

Prefer delegating a substantial search when you can give someone
the context they need and use their findings without following every
step. A survey, tracing an unfamiliar subsystem, exploring an alternative
design or recovering earlier reasoning can involve many reads that
would displace the discussion you need to keep in mind. You would also
carry them through every later turn, when you need only the conclusions.
So such a search usually costs less in an agent. For a few lookups, briefing
someone costs more.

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
If `{{command}} partition` warns that citations name nothing, an investigator can take
an entry for unused although something still cites it. Repair the citations first, or name
them in the assignment. The warning is not part of a share.

Check what the investigator can actually use. A survey may require
web access. A question about the owner's intent may require an
exchange missing from the checkout. Supply the relevant material
or handle that part yourself.
For an independent reading, consider what seeing another investigator's
conclusion would give away.

Explain what you will use later. Evidence to preserve needs the version, settings, samples and observations. To judge a proposal, ask
which existing assumptions it would break and what input shows it.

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
investigator where the project keeps temporary files. Two agents sharing one
would replace each other's `report.md`. Ask for the complete report in that file, by its path. The investigator then only reads the
checkout.

In Codex an agent receives your whole conversation unless you pass
`fork_turns: "none"`. An investigation can use what you know. For an
independent reading, start fresh and check whether the assignment gives
your own answer away.

It replies with a summary and leaves the full report in its scratch
directory. Collect the report before you release a slot. See
[Review](handbook:methods/review.md#collect-the-report-before-releasing-the-checkout)
for what to check first. If the agent stops without a report,
read [how to continue it](handbook:references/setup/harnesses.md#an-agent-stops-without-a-report).

%% See `design@methodology@investigation-and-review-reports-kept-with-the-plan`.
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

%% See `design@methodology@weighing-investigation-results`. A check of every report was dropped as too costly. For surprises, see `habit@agents@reasons-from-a-wrong-premise`.
### What can you rely on?

Compare the scope of a report with the conclusion you need, as for
[any earlier investigation](#can-you-use-an-earlier-investigation).
If a disagreement turns on one test input, examine that case. Use the
report directly where its evidence and limits already settle the question.
If a claim in it surprises you, open the passage it rests on.
For unresolved choices, take the evidence and
its limits into [design](handbook:methods/design.md).
