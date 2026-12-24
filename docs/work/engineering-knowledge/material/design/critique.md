# Critique of the design proposal

Subject: `docs/plans/engineering-knowledge/design.md` (285 lines, untracked,
read 21 December at 2b648f591). Line numbers prefixed `D` refer to it.
`H` refers to today's `.knowledge-architect/handbook/methods/design.md`.
"Message N" is an index into `target/method-recovery/discussion` split on
`\n=== `, counted from 0. Owner statements are paraphrased.

## Judgement

Worth discussing after revision. The diagnosis is right and most of the
history checks out. The central proposal does not yet do what the diagnosis
asks for. The document says today's method lacks help with "the next two
turns of an actual disagreement" (D231-232), then offers an example in which
nobody disagrees and the owner never speaks. Sections 2 and 3 mostly repeat
today's chapter without saying so, which hides the few real additions.

I would repair concerns 1 to 4 before the first discussion.

## Material concerns

### 1. The worked exchange has one speaker (D38-75)

Opening, development, rival, judgement and invitation are all the session's
moves. No owner reply occurs, so nothing shows a session changing its mind,
reading a reservation, finding nothing against a proposal or holding its
position. The invitation comes after the recommendation. A session could
follow it faithfully by writing a longer monologue that ends in a question.

**Ordinary case tried.** An owner says "cache the parsed files, startup is
slow". The example tells the session to develop the idea, name a rival and
recommend. The owner answers "I'd still rather have the cache, but it must
never show stale results". The dialogue stops before this point. The useful
help is what comes next. Does the reservation change the comparison? Does it
create a new choice, such as how staleness is detected?

**Repair.** Add two owner turns with different effects. For example:

> Owner: I'd still rather have the cache. Results must never be stale.
>
> Session: That rules out comparing timestamps alone, since a checkout can
> restore an old time. Hashing contents keeps your guarantee, and reading
> every file is about half of today's startup. So the cache saves half, not
> nearly all. Parsing on demand saves more when you open one file and
> nothing when you search. Which do you do most?
>
> Owner: Search, nearly always.
>
> Session: Then I was wrong to favour parsing on demand. I'd build the
> cache keyed by content. I am taking the guarantee as settled and the
> on-disk format as still open.

The figures are invented for the example. It shows a reservation doing work,
a fact only the owner had, a reversal with its reason and a restatement
of what was settled.

### 2. The example misstates where the owner stood (D45-63)

"The owner's direction" is given as handing reviewers the project entry page,
and the "rival" as a complete standing role with an introduction and pointers.
In messages 476-482 the owner first remarked that the harness should already
inject AGENTS.md and that generic reviewer instructions were warranted. They
then chose the introduction with pointers, and a complete standing brief.
So the "rival" is what the owner selected. Stage II in the plan's README
already adopts it. Before the first discussion, an owner would see their own
answer presented as the session's counterproposal.

The example also asks the owner to walk through what "the particular harness
actually supplies" (D49-50). That is a fact to look up. The managed Claude
launch sets `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` and empty setting sources
(`crates/harnesses/claude/src/lib.rs:50-73`), so the entry page does not
arrive. This defeats the first alternative for that route.

**Repair.** If the case stays as an account of the failure, state the actual
sequence and the established fact. For the handbook, use an ordinary software
case. Adopters' newcomers need not know reviewer roles or harness delivery.

### 3. The menu exception readmits the failure it follows (D88-92)

A short menu is allowed "once the options and consequences are shared". The
session judges whether they are shared. The rejected forms contained a lean
and a reason (messages 480-482), so their author could have claimed the
exception. The owner still objected that arguments and rationale were not
exposed (message 483).

The v0.12.0 rule was more discriminating
(`design/SKILL.md`, "No selection dialogs", about lines 529-534). Dialogs hide
reasoning beside each option and collect a click where an argument is needed.
They stay legitimate for practical choices outside the design whose options
are closed and without consequence. The proposal omits this history.

**Repair.** Tie the exception to something observable. For example, use a form
for a practical choice outside the design. For a design choice, ask in the
conversation after the owner has had a chance to answer the argument, and
leave room for an option you did not list.

### 4. The document does not separate additions from restatement

An owner cannot tell what is being proposed. Compare:

| Proposal | Already in the handbook |
| --- | --- |
| Compare two cases for one word (D97-100) | H54-60 |
| Continuation after an interruption (D117-131) | H179-182, and "effects as data" in the architecture reference |
| Model, Input, Logic, Render (D133) | H189-205 |
| Pseudocode, practical exceptions (D140-146) | H184-187 |
| Live explanation, look at the whole (D153, D171-175) | H215-219 |
| Faithful implementation disappoints (D175-179) | H221-224 |
| Two implementers (D180-181) | H226-228 |

Only section 1 has a "Proposed change to the chapter". Sections 2 and 3 give
neither a location nor wording.

Additions I could identify: developing the owner's proposal as fully as one's
own, testing whether a distinction earns its keep, the counterexample where it
does not, stating how an answer was read during the exchange, checking an
accepted choice's consequences, discriminating artefacts, and naming the
mechanism behind repeated defects.

**Repair.** Open each discussion group with today's text, what a reader still
cannot do, the proposed wording and its place. Cut the rest or mark it as
"already holds".

### 5. The owner's main diagnosis is missing

Q26 (message 120) names insufficient depth on implementation during design as
the root cause of later invented justifications, contrasts this project with a
more technical one, and wants little left open to the implementer. The proposal
lists Q26-32 as a source (D203) but never states this. It is a stronger reason
for section 2 than the one given.

A boundary case shows the remaining gap. Both participants see a sample
command, believe the interface settled and leave its output fields undecided.
The two-implementers question is asked late, and neither has a reason to
suspect a gap. The history report traces this to a real worktree-command plan
where a cold reader found eleven undecided points (`design-history.md` §3.1).
I did not reopen that retrospective.

**Repair.** Lead section 2 with this problem. Add advice where examples appear:
say which parts of a command, file or type you are proposing and which only
make the example readable. Keep the counterweight that agents once forced poor
plan snippets into code. The advice concerns what is decided, not more code.

### 6. The scientific case is asserted and never worked (D140-146)

Q102 (message 168) asks for the most here: algorithms in pseudocode, strong
evidence that the code implements them, and visibility of practical departures
from theory. The proposal gives one sentence about a clamping step and defers
the trial to D2. This is also where "design with the owner" is hardest.

**Repair.** Work the clamp through. For example:

    variance = mean(x*x) - mean(x)^2
    if variance < 0: variance = 0      # rounding can make it negative

Ask what an owner should see. A tiny negative value is rounding. A large one
signals bad input or a defect, and the clamp hides both. Alternatives are a
tolerance scaled to the data, a different algorithm, or reporting the event.
A test on nearly equal large values separates them, compared with a
higher-precision result. The owner decides whether a reported zero may mean
"too small to resolve". The implementer can choose the loop structure.

### 7. The owner's doubt about naming concepts is not put to them (D93-113)

The heading asks whether a concept can change a technical design, and the
section proceeds as if it can. The owner's latest lead (message 737) says they
are unsure how naming transfers to code. Earlier they expected consumer
projects to need it less (message 276), and at Q401 warned against an
obligation to name everything (message 353). None of D1-D3 raises the question.

The evidence is thin too. Of four rows, two concern this project's
own methodology and tooling, one repeats the AGENTS.md importer illustration
and one is a negative example. The one field case is compressed into an
unattributed remark that "a system may produce many outputs" (D247-250).
The history report describes it (§3.8): a generic word replaced a term an
earlier tool's users already relied on.

**Repair.** State the doubt and make it a question. Put the field case in the
table with its source. It teaches something H54-60 lacks: recover distinctions
existing users already make before inventing new ones.

### 8. One settled direction is described as open (D194-197)

The proposal says moving to a maintenance reference "remains open in practice".
`recording.md:63-75` says folding preservation judgement into design and
replacing the recording activity with a reference are agreed and not yet
implemented. Q653 and Q860 (messages 508, 671) support that. What
remains open is the distribution of passages and the catalogue switch.

**Repair.** Say "agreed, not yet implemented", and name what is open.

### 9. Bare assent is used as strong ground (D95, D203)

The document opens by observing that agreement to short questions tells us
little about the reasoning. It then rests on Q394-413. In messages 351, 353,
355 and 357, 17 of 20 replies are a bare "yes". Two more add only mild
agreement. Q401 alone carries reasoning. The questions mostly asked "do you
agree" after a long exposition.

This does not void the direction. It means the architecture techniques
(Q404-408) and convergence ideas (Q409-413) are session proposals the owner
accepted, and few of their alternatives were heard.

**Repair.** Say so in the sources. In the first group, ask about one or two of
them openly. Prefer owner-originated grounds where they exist: Q26, the message
before Q101, Q401, Q623-627, Q860 and the two latest leads.

### 10. The continuation sketch ignores the existing answer (D115-138)

It "leaves open whether the backend can distinguish completion from silence"
and asks the owner to consider responsibilities first. The project has already
decided much of this. `former design conditional-launch (execution)` requires external
evidence of termination before a retry and says a lost reply cannot justify a
second paid launch. `former design conversation-order (execution)` keeps the original
exchange on a retry. `former design cli-supervision (agents)` and the Claude adapter
treat process exit and result as separate evidence.

As a teaching example it models design without first consulting the record.

**Repair.** Present it as a retrospective walk through a design we have, with
those citations, or choose a case whose answer is really open.

## Smaller concerns

- **Order.** The opening promises three discussions. "Historical tests" and
  "Questions for a later round" then follow the sources, and D1-D3 match the
  three sections only partly. Put each question and its evidence in its group.
- **The strongest techniques are buried.** The table at D234-240 holds the most
  actionable recoveries and has no proposed home. Move its rows into the
  relevant groups.
- **Premortems (D252-273).** The three citations support the described effects.
  No change is proposed, though H221-224 already covers the technique. Say
  "keep, and add what it is good at", or drop the section. Q505 (message 401)
  says a reopening had not been seen for a long time and that non-tripwire
  outcomes remained useful. "Concerned recent discussions" loses both points.
- **Small batches.** The latest lead values small batches because each round
  used to examine many threads at once. D156-159 gives the habit without that
  reason, so a later editor could remove it.

## Omitted history worth a decision

| What | Evidence | Suggested response |
| --- | --- | --- |
| A competing protocol is still delivered. The owner's global instructions name a skill this checkout lacks, then fall back to `designing-together`, which is installed. | `~/.claude/CLAUDE.md:1-7`; no `.claude/skills` here | Raise separately and soon. It can load threads and states beside the new method. The owner decides, since it is a personal file. |
| An accepted choice can conflict with another accepted choice although no premise changed. | v0.12.0 `design/SKILL.md`, "Decision authority", first bullet | D237 asks which premise failed. Add this case: trace a fresh choice through what was already agreed. |
| A friendly remark can rest on a false premise. | `e31916807^`, agent-configuration-entities README, R4 and "The premise of the owner's remark" | The proposal cites this premortem and stops at the qualification. The remark was later found mistaken, and the session had promised a check without reporting it in that round. A good example for section 3. |
| Objecting without an argument harms a discussion as much as untested agreement. | v0.12.0, loop step 4 | One sentence beside "develop its strongest realistic version". Otherwise the advice can produce ritual objections. |
| Avoid arguing for a redesign in the middle of an incident. | v0.12.0, "Keep-or-change", first bullet | Offer as advice with D239. Leave the fresh-session rule behind. |
| Related results from parallel investigations arrive together, except one that invalidates the others. | v0.12.0, loop step 5 | One sentence. This round of work is itself an instance. |

## What already holds

- The four sensible answers before Q623 and the immediate objection are
  accurate (messages 479-483).
- The questionnaire distinction is the owner's own. It is in the message before
  Q101 (166), so cite that message as well as Q101-102.
- The authority, participation, visibility and discretion table matches Q26 and
  Q101-102. It keeps the owner's point that past approval is no veto.
- Q623-630 is represented faithfully, including that nothing may need discussion
  and that independent review was retained.
- The account of v0.12.0 and 0f0fe26db is fair. The old opening did list many
  exceptions, and the later guidance did demand classification, search and
  thread closure. The slug commits say what is claimed.
- Retiring threads, states, the ledger and mandatory search is well argued and
  matches the latest lead. I found no old procedure returning under a new name.
- The "New file, old file" row, the stopping rule for ties and the limits stated
  on the premortem sample are good. Keep them.
- The document says its techniques are proposals and claims no experiment.

## Suggested first group

1. A two-sided exchange, with the reservation and the reversal (concerns 1-3).
2. What a shown example decides, and the worked clamp (concerns 5-6).
3. Does naming concepts help in code, using the field case (concern 7)?

Leave coherence and premortems for later. Today's text already serves them.

## Coverage and limits

I read the proposal, the plan's README, `planning.md`, today's author, review
and design methods, the architecture reference and the cold role. In history I
read the relevant sections of the v0.12.0 skill, the whole of `design.txt` at
0f0fe26db, the earlier plan at `3cf8078f3^`, the two slug commit messages and
the three premortem passages.

In the discussion I read both sides around Q26-32, Q101-102, Q256-261,
Q394-413, Q505, Q623-630, Q857-863 and the latest leads. For Q653-664 and
Q879-882 I read mainly the owner's replies. The extract omits commentary and
tool events, so a point made only there would be invisible to me.

I read `design-history.md` before finishing. Concerns 5 and 7 and the first
omission draw on it, so they are not independent confirmation. I checked the
global instruction and the missing skill directory myself, but not the two
retrospectives it cites. The v0.12.0 omissions I read at source.

I ran no gates and tried no text on a fresh reader. The example wording is
mine and untested.
