# Designing with the owner: what earlier methods knew

Independent historical investigation at `engineering-knowledge` 01f78b862.
Nothing in the working tree was changed. Extracts and two small scripts are
in `target/method-recovery/design-src/`.

Labels used below: **evidence** is something I read or counted at the cited
place. **Report** is an owner or session account. **Inference** is mine.

Short names for the sources:

| Name | Where |
| --- | --- |
| old skill | `v0.12.0:crates/agent-skills/content/skills/design/SKILL.md` (933 lines) |
| primer | `v0.12.0:crates/agent-skills/content/PRIMER.md` |
| plugin | the predecessor, `~/.claude/plugins/marketplaces/designing-together/` (version 0.7.0) |
| first guidance | `25ec38900:crates/methodology/src/guidance/design.txt` and `bounded.txt` |
| lighter guidance | the same two files at `34f0dd3dc^` |
| today | `.knowledge-architect/handbook/methods/design.md` (232 lines) |
| foundations transcript | `3cf8078f3^:docs/plans/project-foundations/material/transcripts/1.txt`, cited by its L numbers |
| retrospectives | `~/Documents/retrospectives/` |

## 1. What I would discuss first

1. **The strongest unmet need was depth in implementation design.** The old
   skill never taught it. The owner named it as the root cause of wrongly
   argued decisions. Today's method teaches it, and has no occasion that
   makes a participant notice an interface left undecided. (§3.1)
2. **Today's method says little about conducting the exchange itself.** The
   ledger could go. Four things it carried have no clear successor: testing the
   owner's proposal and one's own alike, checking what an accepted choice
   entails, reading a partial yes, and asking questions that invite reasoning.
   (§3.2 to §3.5)
3. **Premortems stopped reopening designs and kept improving them.** This
   answers a question the old record left open, and it argues for keeping the
   technique optional and changing what we expect from it. (§3.6)
4. **A route outside the repository still delivers the retired protocol.** The
   owner's global instructions prefer a `knowledge-architect-design` skill and
   fall back to `designing-together`. This project no longer has the first,
   so the wording selects the second. (§3.7)

Most of the old skill should stay retired: thread states, the ledger, the
convergence computation, the bounded classification and the mandatory search.

## 2. How the method developed

| Period | What a session received | What drove the change |
| --- | --- | --- |
| August 2026, plugin 0.1 to 0.6 | An argued exchange with threads, states, criteria, premortem | Menus that fabricate options to fill a quota (plugin `docs/decisions.md:239-285`) |
| 2 October, 53fe2d9dd | A fork in this repository, 612 lines | Hand-off to planning, typed slugs, goals that bind |
| October to 12 December | Growth to 933 lines plus 7 hosted fragments | Authority routing, record search, bounded path, code-split scout, operating conditions |
| 17 December, 25ec38900 | 17 dense paragraphs that kept the state machine | Port to executable guidance |
| 19 December, before 34f0dd3dc | 16 lines without the states | Procedures "should not dictate how we reconsider them" (`3cf8078f3^:docs/plans/project-foundations/lighter-methods/README.md:12`) |
| 19 December, 34f0dd3dc | The first handbook method, 122 lines | Q394 to Q413 in `3cf8078f3^:docs/plans/project-foundations/design-engineering/README.md:174-374` |
| 20 December to today | 232 lines. All 114 added lines concern preservation, emerging areas and cross-references | Engineering knowledge, Stage I |

Two observations about this sequence.

**The first large loss of rationale happened on 2 October, not in the recent
transition.** Commit 403ea0a6d lists the plugin's 161 record items with an
outcome each. 146 are marked dropped. Among them is the argument for testing a
material finding "by naming rather than by judging". Six days later an issue
reported that this duty had no recorded reason
(`v0.12.0:crates/agent-skills/docs/open-issues/the-material-finding-duty-has-no-head.md`).
The reason still exists, in the plugin's `docs/decisions.md:761-802`. The
migration from v0.12.0 could not recover it, because it was already absent there.
The literature mapping survived to v0.12.0 (`crates/agent-skills/README.md:346-494`)
and a search at HEAD for its authors finds nothing.

**The preservation material now takes 99 of 232 lines** (today:78-176).
Conducting the discussion takes about 50 (15-44 and 213-232). That reflects the
order of our stages and is no defect in itself. It does mean Stage III starts
from a method whose centre of gravity has moved away from the conversation.

## 3. Findings

### 3.1 Implementation choices left open during design

**The problem.** Owner reports, both on 17 December:

- Decisions discussed in design are, as far as the owner knows, never the ones
  recorded with an invented argument. That "arises as you pointed when
  implementing a plan", because "the exact implementation shapes do not get
  sufficiently discussed" (L27317, transcript line 1839).
- "the root cause IMO is always that the design discussion does not go
  sufficiently deep in the implementation details". The owner sees less of this
  in Thaum, where discussions "focus a lot on code architecture" (L27754, line 3830).

**A concrete instance.** A discussion settled the properties of a worktree
command and showed its command line only as an illustration. A cold reader then
found eleven places where an implementer could not act: flags, JSON fields,
the identifier format, where state lives. They became six defaults and a second
ruling round (retrospective
`archives/2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow.md`, W2).

**What the old method offered.** Very little. "Architecture", "algorithm" and
"data structure" do not occur in the old skill's body. Its nearest tools
were a scout for module splits (lines 592-620) and a thread on operating
conditions (705-712). The planning skill had learned the lesson from the case
above: a decided interface "is no snippet: it is stated as text"
(`v0.12.0:…/skills/planning/SKILL.md:232-235`).

**Today.** Clearly stronger. Lines 176-211 and the architecture reference teach
Model, Input, Logic and Render, effects as data and a representative change.
Lines 226-228 ask where two competent implementers would differ. So this is
a gain of the transition.

**What remains.**

- The two-implementers question sits at the end, as a check before delegation.
  The worktree case failed earlier. Participants believed the interface settled
  because they had both seen an example of it.
- The planning distinction between an illustration and a decided interface
  weakened. Today `plan.md:60` says an example is illustrative and
  `plan.md:12` asks to distinguish examples from requirements. Neither says which
  parts of a shown command line are decided.

**Suggestion, adapt.** Teach it where examples appear in the design method.
Illustrative wording:

> When you show a command, a file or a type, say which parts you are proposing
> and which only make the example readable. A discussion can agree on
> `take --json` while each participant imagines different fields.

**Counterargument.** The owner also says design "can never anticipate every
thing", and that agents forced bad snippets into code (L27780). The distinction
above serves both concerns. It asks what is decided, not for more code in plans.

**A caution for the owner's hope of cheaper implementers.** The same account
wants design to leave "as little as possible open". The owner later reported that
agents following the old workflow adapted less well to surprises (Q854 in
`crates/knowledge/methodology/docs/grounding/workflow-experience.md`, "Owner
reports"). Depth of discussion and rigidity of the result need separate treatment.

### 3.2 Testing proposals from either side

**The problem.** The plugin was built against agreement as a default. Its record
calls "test the user's proposal rather than building on it" a rule that earns its
place because "the assistant is entirely capable of testing and will not by
default" (plugin `docs/decisions.md:1005-1012`). The balancing half matters
as much: "Objecting to a proposal you have no argument against damages the
discussion the same way" (old skill:750-752).

**Why it matters more than courtesy.** The owner reported that their rough
designs are most often the better direction, with the agent refining them, though
sometimes the better idea is the agent's or a fusion, and that the format of
the discussion drives the quality (`v0.12.0:crates/agent-skills/docs/design/owner-and-intent.md`,
`##owner-rules-at-a-fork`).

**What it looks like when it works.** In the history-commands discussion the
owner argued that one command duplicated a git one-liner. The agent showed
four aspects of added value and the owner reversed: "you've shown there is
added value on 4 aspects, this is good"
(`docs/plans/history-commands/material/previous/transcripts/1.txt`, L556 and L600).
In the same exchange the owner moved a concern from the git crate to its callers,
and the agent's shape changed.

**Today, by route.**

| Route | What it carries |
| --- | --- |
| `goal@design-with-agents-as-counterparts` (docs/goals.md:73) | The whole intention, "proposals from either side" |
| `principle@scope-of-a-decision` (docs/principles.md:138) | Separates what the owner wants, chose and believes |
| today:48-52, 69-71 | Check premises. Explain what favours the strongest alternative. |

The intention survives. The method never says to develop and test the owner's
proposal, or what would justify changing one's mind. Goals reach readers of this
project only, so an adopter's agent does not receive that sentence. I also found
no maintained record citing either design goal, so a reader of the method has no
pointer to it.

**Suggestion, recover the capability without the slots.** For example:

> Develop the owner's idea as far as your own before comparing them. What would
> it cost, enable and rule out? Change your position when an argument explains
> something yours cannot. Say so when you tested an idea and found nothing against it.

**Counterarguments.** Newer models may need this less, and I have no
measurement of current behaviour. The evidence is an owner's sustained experience
with earlier ones. The plugin's own fixture results do not transfer. The proposed
text is short enough that I would still include it.

### 3.3 What an accepted choice entails

**The problem.** A choice can be made to shorten a discussion before anyone has
looked at its consequences. The plugin's example: the owner simplifies by dropping
the local database after making offline use a core requirement
(plugin `tests/scenarios/unexamined-consequence/scenario.md`). The same thing
happened for real. The owner approved a proposal that contradicted a decision
nobody had read (`workflow-experience.md`, "Owner reports").

**What the old method did.** "Never assume the decision saw all its consequences"
(old skill:55-60), then a long protocol: bring a finding back once, name the
reason, premise or criterion it defeats, state a default, hold what cannot be
undone (71-122). Naming what is defeated replaced a test on whether a finding
"would plausibly" have mattered, which readers applied by confidence.

**Today.** Partly displaced. `principle@scope-of-a-decision` asks to name the
premise that changes. `implement.md:13-15` returns a failed premise to design.
today:24-27 keeps irreversible acts separate. Missing is the moment itself: right
after a choice, compare it with what was already agreed. The current text reacts
to a premise that changes. In the offline example no premise changed. Two
accepted choices conflict.

**Suggestion, adapt.** One short passage: after a consequential choice, trace it
through what you already agreed. If it undoes something, say which reason it
undoes and what you would do unless told otherwise.

**Let go** of "exactly once", the closed list of cases and unacknowledged
findings marked on a ledger. They regulated a ledger that no longer exists.
The once-only rule still holds a useful idea, that repeating a settled objection
wears the owner down. A sentence can carry that.

### 3.4 Reading a partial or friendly answer

**The problem is well evidenced across periods and models.**

- An audit judged about two in five citations of the owner as authority to be
  approvals of the agent's own position, often a batch word
  (`workflow-experience.md`, "Consistency and attribution").
- Ventus, 1 December: the session "twice read a positive word of the owner as
  approving items it did not name" (retrospective
  `archives/2026-12-01-ventus-setup-to-protocol-design-klarch-workflow.md`, standing questions).
- The owner reported approving defaults without deep analysis
  (owner-and-intent.md, `##fork-choice-names-whose-ranking-it-was`).

**Today, retained in good form.** today:127-130 checks an attribution against the
question and reply together and distinguishes accepting a trial default from
sharing the reasoning. The principle adds that silence supplies no approval.

**What is missing is timing.** That passage is in the part about what to
preserve. The old `presumed-settled` state acted during the exchange: say how you
read the answer, so the owner can correct it (old skill:391-403, 490-499). The
cheap substitute is a habit. Restate in the next reply what you now take as
settled and what the answer left open. The live document can hold it.

### 3.5 Questions that invite a reaction or an approval

This is the finding I did not expect.

The old skill called a yes/no question inviting assent "an approval question"
and banned it (old skill:401-405). The long discussion that designed the present
methodology used that form for most of its questions. I extracted 96 numbered
questions from the foundations transcript. 26 contain "agree" near the start.

| Form of question | Answers matched | Median length | Four words or fewer |
| --- | ---: | ---: | ---: |
| Invites assent ("Would you agree…", "Should we…") | 76 | 15 words | 31 |
| Open ("How broad…", "What authority…") | 18 | 69 words | 5 |

Reproduce with `design-questions.py` and `design-answers.py` on the extracted
transcript. **Limits:** the classification is a pattern, topics differ, an answer to
the last question can include general remarks, and one discussion is one
case. It shows an association, not a cause.

**The content tells more than the counts.**

- "How broad do you intend delegated discretion to be?" (Q26) produced the root
  cause in §3.1. "How restrictive should the Rust scope be?" and Q19 produced the
  external-contributor thought experiment now used in the foundations reference.
- Assent questions also drew real corrections. Q48 got "I have a hard time
  understanding the exact consequences", which reopened the point.
- Some of the best contributions answered no question. L27239 brought the split
  between methodological and project knowledge.
- Agent messages ran about 1,750 to 4,100 words between owner replies. The later
  rounds put three to five questions each. Owner replies in the first four
  question rounds averaged about 610 words. In the last six they averaged about 155.
  Agreement settling naturally would also produce that.

**What this means for the owner's preference.** Small numbered batches in a live
document solve the addressing problem that thread slugs solved. In the old
protocol the owner answered by slug and in the new one by number, and both worked.
Batching alone does not decide whether the question exposes a choice. The
plan already names the risk, "a menu of approvals can crowd out design discussion".

**Suggestion, new guidance.** Give the reader an ordinary contrast:

> "Would you agree to keep partial results?" asks for permission.
> "A failed import leaves samples nobody can date. Would you rather lose them
> or have to judge them?" lets the owner tell you something you did not know.

Offer it as a way to try a question, with room for plain confirmations. Facts
the project can answer should be looked up instead (primer:31-49).

**A related old rule worth one sentence:** avoid selection dialogs for design
choices. They hide the reasoning beside each option (old skill:529-534). I found
no equivalent today. The harness offers such a tool readily.

### 3.6 Did premortems change designs?

The old record asked whether any premortem still reopened a decision, and
described the reading that would settle it
(`v0.12.0:…/open-issues/whether-a-premortem-cause-still-reopens-a-decided-thread.md`).
The transition retired the question without measuring
(`3cf8078f3^:docs/plans/project-foundations/knowledge-recording/README.md`, Q505-509).
I took a partial reading.

**Corpus.** 252 deleted Markdown paths under docs/plans, of which 81 contain a
premortem section. Moves and paired deliberations mean fewer than 81 distinct
premortems. I then searched those documents and commit messages for effects and
read the promising passages.

| Work | What the premortem did | Place |
| --- | --- | --- |
| Agent configuration entities | **Reopened** an approved choice of source | `e31916807^:docs/plans/milestones/agent-configuration-entities/README.md:388-390` |
| Agentic workflow audit | Added clauses from causes 3, 5 and 6. The last was voided two rounds later. | `39bf4fba2^:docs/plans/specs/agentic-workflow-axis.md:673,725,739` |
| Dispatch judgement | Added a case for unfinished work | `f9137c976^:docs/plans/specs/dispatch-judgement.md:476` |
| Split guidelines | "It produced two clauses, P2 and P3, and no reopening" | `7e180a767^:docs/plans/milestones/split-guidelines-and-plan-directories/deliberation.md:670` |
| Record search workflow | Split one overloaded worker prompt, removed a restatement | `8c994ace2^:docs/plans/specs/record-search-workflow/deliberation.md:391-405` |
| Slips are no findings | Named the fatal cause and left the design standing. A plan reviewer then reopened it on that cause. | `9f2abcf47^:docs/plans/specs/slips-are-no-findings/README.md:1089` |
| Bounded path by scope | Added three clauses, including one for projects with no stated purpose | `40928be51^:docs/plans/specs/bounded-path-by-scope/README.md`, Premortem |
| Scoped record search | Added a label for reviewers | `0a871d97b^:docs/plans/specs/scoped-record-search/deliberation.md:167` |

**What I conclude.** The owner's recollection fits. The one reopening found inside
a discussion is from the earliest weeks. The value moved to improving a
design that stood: missing cases, checks and overloaded steps. The slips case
suggests naming a cause is easier than judging it against one's own design.
Another reader took the same cause and drew the consequence. One case only.

**Where the cost came from.** Most of the burden was the procedure after the
imagining: four admission conditions, tripwires, horizons, criteria and a recorded
outcome per cause. The owner dropped 23 of 66 causes and about 45 of 64 standing
tripwires watched failures caught anyway (`workflow-experience.md`).

**Today.** today:221-224 keeps the technique without its name or its paperwork. I
would keep that and add what it is good for. Look for a case the design omits,
a step that carries too much or a check to build. When one cause would
defeat the design, consider asking someone else to judge it.

**Counterargument.** Extra clauses were also how the old skill grew. Some
additions above belong to machinery we have since retired. An added clause
counts as an effect here, not as a benefit.

### 3.7 The retired protocol still has a way in

**Evidence.** `~/.claude/CLAUDE.md`, "Design discussions", prefers "the
`knowledge-architect-design` skill when available in the project, or
`designing-together` skill if not". This checkout has no `.claude/skills`. The
plugin is installed and its description triggers on open design questions.

**Consequence (inference).** A session here can load the state enum, the delta
tables and the convergence rules while the handbook describes a live document.
AGENTS.md lets outside skills fill gaps and puts its responsibilities first. It does
not say that the design method replaces this skill. The old primer
did rule this out: an outside skill never takes the place of the project's own
(2cdf95fc5, commit message).

**Options for the owner.** Update the global instruction to name the handbook, or
state in the generated introduction which outside method the design method replaces.
I recommend the first. It is one personal file, and adopters are unlikely to
share it. Other adopters migrating from v0.12.0 might have similar wording.
The file is tracked in the dotfiles repository.

### 3.8 Naming concepts

**Old method.** It named the discussion's subjects, never taught discovering a
concept. The word appears once in its body, about metaphors. So today:54-60 and the
transition's Q256-261 and Q399-403 are new capability, and should stay.

**Two kinds of name were confused.** Slugs for threads grew into entry
identifiers. fbed9d66b named a thread by the decision it would record. 2627d87a8
undid that tie two months later. The owner recalls threads turning into individual
decisions that reviews then asked to split
(`docs/plans/engineering-knowledge/recording.md`, Q879-882). An address in a
discussion, a concept and a recorded subject need separate names. Today's text
says the first two apart. Recording deals with the third.

**When a missing concept costs something. Ventus, W1.** Goals used the generic word
"result" on purpose, because goals should avoid design terms. The design adopted
it as protocol vocabulary and lost "artifact", the earlier tool's settled word
for the subset a study declares for checking. Seven reviewers missed it. The
owner noticed. Repair took a vocabulary commit and six goal rewordings.

| What transfers to technical design | What the case shows |
| --- | --- |
| Collect the terms an earlier system or its users already distinguish before inventing new ones. | "Artifact" existed. Nobody had to discover it. |
| Try the word in the interface. Would two fields with this name need different handling? | "Every result" and "the results we check" differ in the protocol. |
| Follow the concept into a type when misuse should be impossible. | Inference. A slot and a lease became separate lifetimes in code. |

**Where naming gets in the way.** Naming every topic, making a term for one use, or
turning illustrative categories into a form. The owner found named discussion
subjects useful and got confused when unlike things were listed as peers
(design-engineering README:241-248). A general word can be right in a goal and
wrong in an interface.

**Suggestion.** Add the ventus lesson as a second example at today:54. The present
one teaches splitting a word. This one teaches recovering a distinction somebody
already made.

### 3.9 Questioning an existing design

The old "keep or change" section (old skill:869-934) held several separate ideas.

| Idea | Today | Judgement |
| --- | --- | --- |
| Argue direction before migration cost, and count the cost before deciding | Retained, today:35-40 and `principle@judge-design-and-timing-separately` | Keep. The principle adds the owner's observation that agents treat reversal itself as a cost (L28007). |
| A run of repairs can be evidence about the design | Weakened. `audit.md:19` and `implement.md`, "When fixes accumulate at a boundary" | Recover in design. The first guidance still said "A repeated defect may challenge the design". |
| Name in one sentence what produces the recurring failures | Absent from design | Adapt as a technique. The plugin says itself that it has no direct support in the literature. |
| Avoid arguing for a redesign in the middle of an incident | Absent | Offer as advice. Its reasons are sound: the redesign looks like scope creep, and the pattern is forgotten once the incident closes. Drop the fresh-session rule. |
| Undocumented behaviour may still be relied on. Look for use, comments and commits. | Partly displaced to `investigate.md:59-66` and `principle@recover-the-problem` | Enough. |
| A form with a slot for each verdict | Retired | Let go. |

Design is where these help, since a reader fixing the fourth bug at one boundary
consults implementation and may never see the audit reference.

### 3.10 Evidence when a discussion stalls

**Old.** Build a failing test, prototype, benchmark or mockup. Each side says
beforehand which result would change their mind (old skill:764-790). A tie is an
acceptable end when discriminating costs more than the difference.

**Today.** `investigate.md:134-139` seeks an input that separates explanations.
`plan.md:46-47` seeks early the result that would invalidate most later work.
"Prototype" and "mockup" occur nowhere in the methods, references or roles.

**Field evidence for more than stall-breaking.** Before designing a game fuzzer, a
Thaum session wrote a throwaway program that played random legal games over
existing checks. It found defects that informed the design and later tested the
fixes (retrospective
`pending/2026-12-15-thaum-game-fuzzer-design-klarch-workflow.md`, last standing question).

**Suggestion, adapt.** Building something small deserves a place under Develop the
alternatives, including before positions form. Saying first what would change your
mind is a good habit for a costly test, not a condition for running one.

### 3.11 Learning from other systems

Two activities were joined under "prior art".

- **Surveying other projects.** The old rule limited it to projects facing the
  same question, after two fixtures where it over-fired, and required the owner's
  word (old skill:680-700). Its own literature notes warn that common examples can
  narrow ideas. The issue about how to run a survey remains open
  (`crates/knowledge/methodology/docs/open-issues/no-installed-procedure-runs-a-survey-of-prior-art.md`).
  Nothing in the current methods suggests a survey, so its opening premise, that
  the design skill says when to propose one, is no longer true.
- **Reading the system a design replaces.** Ventus compared every concept crossing
  the old tool's boundary with the new design and found three needed concepts
  missing, after an earlier partial reading. The history milestone ported from an
  earlier Python tool and rejected blind reimplementation for the same reason.
  The owner added a limit there: counts of what one project's history contains
  are no ground for what others will need (transcript L1014).

The second is the more valuable and is easy to teach. It applies
`principle@recover-the-problem` with a method. Our own transition is another case.

## 4. Disposition of the remaining machinery

| Old element | Problem it addressed | Real, or created by the procedure? | Judgement |
| --- | --- | --- | --- |
| Thread states, delta tables, checkpoints | The owner losing track of long replies | Real. The accounting was largely self-made. The plugin already called it a scaffold (`decisions.md:287-312`) | Let go. Live document, numbers, short restatements. |
| No ledger file | Stale document trusted after compaction | Real, argued with older models | Reversed by the owner at L27806. Keep the stale-document risk: say through which exchange the document is current. Proposed at transcript line 4873. Today's design and planning methods do not mention it. |
| Computed convergence, quiescence | Stopping too early or by exhaustion | Mixed | Replaced well by today:229-232. |
| "What was the last new argument you brought?" | Mistaking one's own silence for agreement | Real, cheap | Optional prompt. |
| Criteria table, binding or weighed | Forgotten constraint | Real | Keep the idea in ordinary prose. A constraint nobody mentions is the dangerous one. |
| Bounded path and its tests | Heavy process for small changes | Mostly created by the heavy process | Let go. Keep one test: a migration step that needs "decide how to" reveals a choice for the consumer. It fits the architecture reference. |
| Search before any closure | Approval against an unread decision | Real. Mandatory form cost about 3.4M tokens per search in one report | Let go. Keep checking a concrete proposal against the record, which lighter guidance had and today's design method only implies through investigation. |
| Nearest rival and defeating fact, always | Fabricated reasons | Backfired. Owner agreed to drop it at Q75-76 | Let go. today:119-125 is better. |
| Weak form, whose ranking | Attribution and flip-flop | Partly real | Attribution kept. Repeated reversals are covered in the design record (`design@methodology@fork-choice-in-weak-form`) and not in the method. |
| Code-split scout | The author judging their own shape | Real | Let go as a fixed step. The architecture role can read a draft design. Say so in the method, since today it is mostly reached through review. |
| "Decided" section every turn | Unseen decisions | Real. The issue lists five recent slips, of which three omitted the section and two misstated something | today:21 and AGENTS.md carry the outcome. A live document is a better place than a turn footer. |
| No bound on alternatives | Fabricated options | Real | Kept in today:64 and `design@methodology@structure-the-flow`. |
| One report for parallel investigations | Overload from separate arrivals | Real, observed once | Worth a sentence for sessions with workers: combine related results, but report a finding that invalidates the rest at once. |
| Assume the owner may be no expert | Decisions made without understanding | Real | Weakened. today:3-5 states the aim. Name drawings, sample output and pseudocode for proposals too, beyond algorithms at 185. |

## 5. Connections with other activities

- **Trigger.** Two sessions built owner requests without loading the old skill,
  when loading depended on judging the design unsettled
  (`v0.12.0:…/docs/design/design-skill-and-heads.md`, `##settled-means-recorded`).
  "Before any change" in AGENTS.md avoids that failure. Keep it when Stage IV
  shortens the introduction.
- **Implementation.** `implement.md:17-21` now asks for an alternative when a
  consequential choice appears. It is the right safety net. §3.1 is how to need it less.
- **Planning.** Rounds after convergence are normal. In ventus thirteen rulings
  followed plan assembly and had no recorded route (W4). A live document
  removes that problem if design and plan are the same document.
- **Goals.** Drafts of goals absorbed mechanisms until the owner stopped
  (`…/open-issues/goal-setting-draws-design-into-the-goals.md`). The
  foundations reference addresses this with "Try a different implementation".
- **Issues with a trigger** pulled unrelated work into a design at bad moments
  (`…/open-issues/a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment.md`).
  A design method that welcomes adjacent ideas should leave room to say "not now".

## 6. What I would propose for discussion

In small groups, in this order.

**First group, the exchange.** Two implementers and what an example decides (§3.1).
Developing both sides' proposals (§3.2). Checking a fresh choice against earlier
ones (§3.3).

**Second group, the conversation's form.** Questions that expose a choice (§3.5).
Restating an answer (§3.4). How current the live document is (§4).

**Third group, techniques.** Premortem as improvement (§3.6). Small builds (§3.10).
Reading the replaced system and its vocabulary (§3.8, §3.11). Repeated defects (§3.9).

**Separately and soon.** The global instruction (§3.7).

Together this might add 40 to 60 lines to the design method. Consider whether
"What should another contributor inherit?" could move partly to recording, where
the reader already goes alongside design. The argument for keeping it is strong:
discoveries are noticed while the question is open. Only the longer
examples need to move.

## 7. Search approaches, limits and leads

A `docs/plans/engineering-knowledge/design.md` appeared, untracked, while I was
working. I neither wrote nor read it, so agreement between the two accounts is
independent.

**What worked.**

- Following the problem to the predecessor plugin outside this repository. Its
  decision record explains rules whose reasons v0.12.0 had already lost.
- Reading the owner's messages alone, apart from the agent's.
- Testing a question the old record had declared answerable.
- Reading retrospectives from other projects, where our own machinery is not the subject.

**What misled me.** My first premortem extraction reported almost nothing, because
the `awk` here ignored a case option. A total too small for its corpus gave it away.
Reading final documents alone also shows causes and hides effects. Those are in
the deliberations.

**Limits.**

- Read whole: the old skill, both versions of the executable design and bounded
  guidance, today's design, investigation, planning and implementation methods, the
  plugin's decision record. Read in part: the primer, old design homes, most plans.
- I read the owner's side of the foundations transcript whole and the agent's side
  only around particular passages. The transcript for Q101 onward is not in the
  committed material I used, so Q394-413 rest on the design-engineering plan.
- I did not examine session transcripts on this machine, or Thaum's repository.
- Premortem effects come from searches for likely words. Others may exist, and I
  give no rate.
- The plugin's fixture results concern earlier models and synthetic cases.
- No conclusion here shows that a method caused better designs.

**Leads worth following.**

1. Compare one Thaum design discussion with one here for implementation depth.
   The owner sees a difference and nobody has explained it.
2. Find out which decisions made during implementation were later corrected, and
   whether the preceding discussion had shown an example of them.
3. Read the discussion since Q854 for the form of questions used now. This would test
   §3.5 on a live document with small batches.
4. The plugin's 18 scenarios are compact design situations. They could serve as
   cases for a reader examining a revised method, without treating results as proof.
5. Decide whether the literature mapping at v0.12.0 deserves a home in
   grounding. I found no other copy in this repository, and its
   "Watched, not acted on" part is candid about contrary results.
