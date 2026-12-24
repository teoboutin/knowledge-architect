# How classifying foundations changed outcomes, and where our tests failed

This report supports a future revision of the foundations reference and its
reviewer role. It covers how we decided what kind of claim something was, who
could change it, whether it belonged to the project or to the product we ship,
and what the owner's review contributed.

**Sources.** L numbers locate messages in the text-only discussion archived at
9f2fed3d1. Q numbers follow the main series. An earlier series in the same
archive reuses Q1 to Q14, so use L numbers for anything that low. Q1024 also
appears twice, at L81645 and L81685. File paths are relative to the repository
root at fac1c2216. The three independent reviews cited below are in
`docs/plans/engineering-knowledge/material/foundations-review/`.

**Labels.** Unlabelled statements were checked in the source. *Inference*
marks my reading. *Gap* marks something I could not establish.

## Conclusions

1. **Asking who can change a claim, and on what grounds, worked better than
   asking how abstract or important it is.** It removed accidental limits and
   allowed specific goals. It needs a second look at cost, scope and origin.
2. **Every sorting test we used failed on some real case.** The failures teach
   more than the final table. The current reference carries several repaired
   tests without the cases that broke them.
3. **Kind, worth and home are separate questions.** Agents treated “this is an
   assumption” as nearly enough reason to register it. Asking what could safely
   leave corrected part of that bias.
4. **Our largest mistake was a starting question.** We asked where each existing
   principle should go. The owner saw that many should not be local principles.
   The set went from 30 to 15 once we asked what the shared handbook already owed
   its readers.
5. **Authority can be lost while every link resolves.** An owner ranking and a
   reservation over irreversible loss both weakened during an approved move. The
   approvals did not mention either change. Independent readers found them.
6. **The owner corrected us most when shown a finished passage, a concrete case
   or a visible consequence.** Taxonomy questions mostly produced agreement.
   This is an inference from the exchanges, not a measurement.

## How the understanding changed

| When | What we believed | What changed it | What replaced it |
| --- | --- | --- | --- |
| L27209 | A goal is “higher” than a principle and cannot be defended. | The agent offered specific goals, such as running offline (L27231). The owner agreed abstraction does not decide (L27238). | Ask whether the owner wants the property itself. |
| L27238, Q2 | A session can argue against a principle. A point against a goal “is not receivable”. | The owner noticed that wrong goals therefore never surface. | Goals stay binding, and agents must raise conflicts (Q1298, L94767). |
| L27929, L27970 | Precise goals leave one reading. | Three review rounds gave 9, 13 and 6 findings while adding design. The owner recognised a contractor's specification (L27936). | An ambiguity matters when it changes what the project owes, forbids or preserves (Q41). |
| L27999, Q48 | Assumptions are deliberate operating conditions. | The owner tried “most design discussions can fit within one session” and it fitted nowhere (L28006). | Expectations can be assumptions. Their evidence is grounding (Q49, L28028). |
| L28751 to L39732 | Expectations about owner behaviour can mostly be retired. | The owner explained that they once stopped agents designing for an “adversarial owner” (L39668). | Individual rules retired. Two premises kept, on identifiable authority and on cooperation. |
| L27717, Q12 | Assumptions need a built-in register beside principles. | The owner suggested tagged entries inside design subjects (L69168). The old objection had expired (L69196). | Declarations live with their reasons and are collected for reading (Q782 to Q808). |
| L69910 | Relocate each principle to its proper home. | The owner said several were “more methodology that applies in any project” (L69976). | Judge first whether a local principle is warranted (Q827 to Q833). |

Read later rulings before quoting an earlier one. Q12 and Q68 describe a
separate register and component lists that Q782, Q793 and Q814 retired.

## Which tests failed, and what repaired them

### Remove the implementation and see whether the statement survives

The old goal standard used this test. Detailed requirements about which rival to
consider and which files a reader would have consulted all passed (L27929). The
test detects references to today's code. It cannot detect a method described in
general terms.

**Repair.** Ask whether the owner would still want the property if a better
solution served everything else (L27231).

### Imagine a better solution with all the same benefits

At Q64 the agent imagined a record stored outside the repository with every
existing benefit. The owner called the experiment “kinda flawed”, because two
services to manage would bother them “more than anything else” (L28758). The
question had assumed away the cost that decided the matter (L28809).

**Repair.** Include what people would actually have to run and maintain. The
current reference does this with its separate-service example.

**A further lesson.** A strong preference did not become a goal. Repository
storage was called a principle at L28809 and stayed a design decision at Q251,
although one independent reader wanted it stronger (L40003, L40010).

### Ask whether the owner would refuse a compatible contribution

The agent asked whether Git and linear history were independently wanted (Q19).
The owner answered with a new test. They would merge an outside contribution
supporting other conditions if it did not conflict with the rest. The limit was
added “so that design would not get argued as wrong because it would not work
outside these conditions” (L27729).

This changed a real decision. The history tool refuses to rewrite merges because
replay would lose ancestry. That argument stood without the scope goal, so the
goal could go and the refusal stay (L28596).

**Limit.** The old reading came back twice. A pilot searcher recommended keeping
the exclusion of merges (L28298). Later reviewers found one passage saying every
project must use Rust exclusively and another using a merge anywhere in history
to dismiss a failure (L50644).

**Gap in today's record.** The two assumptions in `docs/assumptions.md` still do
not say they exist to stop designs being faulted outside those conditions. The
foundations review reported this omission.

### Classify by whether an argument can defend it

The owner first thought a goal cannot be defended. By Q39 they had refined this.
A goal stands without an argument, and explaining its purpose “is not an issue”
(L27936). Facts offered in support can be corrected without reopening the goal.

### Treat owner approval as evidence of a goal

Several entries mixed three facts. The owner had asked for a tool, there was a
good reason to provide it, and admitting such tools was reserved (L28596). A
feature worktree command kept its technical argument once the reservation went.

**Repair.** Ask separately what was requested, why it helps and what remains
reserved. P3 and Q248 extend this to preferences, delegation and technical
claims (L39812).

### Treat recurrence as evidence of a principle

Thirteen entries in three components implied one rule about checking references.
Repetition showed that the reasoning needed a home. It did not show why the next
case should follow the rule (L69148, L69196).

### Use transferability to recognise a principle

At Q45 we agreed that reasoning useful to future decisions was the main sign of
a principle. That admitted almost any sound engineering advice. The agent
suggested, and the owner agreed, that the register had partly served as “a
second, project-local handbook” (Q830, L70009, L70016).

**Repair.** Imagine a contributor who follows the shared methods perfectly. What
more would they need to make good choices here (Q827)? General usefulness does
not settle the answer. Distinguishing incomplete verification from success is
useful anywhere and still governs how this project designs its tools (L70009).

**A caution.** The comparison must be with guidance that readers actually
receive. The agent later widened it to methods still to be written (L70112). That
only works if the local text stays until its replacement arrives, as Q829 agreed.

### Omit reasons a reader could reconstruct

The writer always finds the reason obvious. The owner pointed out that the next
reader can derive “a completely different reason” with the same result (L40010).
Lacking a tracker, wanting offline search and avoiding another service all
explain repository storage, and each would justify a different change (L40046).

**Repair.** Ask whether another plausible reason would lead to a different
decision when circumstances change.

### Treat every unlisted situation as supported

An old principle put every situation in scope unless a limit was written down.
That made exhaustive exclusions necessary to defend ordinary choices (L39812).
Q247 replaced it with ordinary intended use, including mistakes and
interruptions, while keeping guarantees that hold regardless.

**Residual loss.** The knowledge review found that no surviving text says plainly
what to do when nobody has stated the boundary (`knowledge.md`, finding 5).

### Give every kind the same fields

A table once had a “when it leaves” column that suited issues and plans. Agents
filled it for goals with “when the goal is achieved”, as if a goal then stopped
mattering (L75317). A blank cell invited an invented answer (L75366). Try a shared
template on the kind that fits it least.

## Kind, worth and home

### What the record-wide search showed

The search read 700 entries. Of 636 design entries, 432 cited neither a goal nor
a principle, and some held fundamental reasoning (L28122). Following citations
would have missed them.

Two design choices mattered.

- **Classify pieces of knowledge, not entries.** One short entry on tool
  permissions held an assumption, an explanation of a goal, a scope choice and a
  principle (L28122).
- **Ask what can leave as well as what is at risk.** The owner expected the
  question about threatened knowledge to give “excessively conservative
  conclusions” and asked for its opposite (Q54, L28129).

The bias appeared as predicted. Searchers proposed a parser library's release
cadence as a project-wide assumption (L28370, L28596). The remedy was to separate
three judgements, which the owner accepted at Q55.

| Judgement | Failure when it is skipped |
| --- | --- |
| What kind of claim is this? | A preference gains the force of a commitment. |
| Is it worth keeping? | Being classifiable is taken as being valuable. |
| Where and how widely should it live? | A premise of one choice becomes everyone's reading. |

**The opposite failure.** One searcher would have removed an explanation because
another passage used the same technique. The passage recorded a separate Git
failure, in which the branch is created before the path is refused (L28596).
Similar solutions can have different reasons.

**When to classify.** At Q653 (L63203, L63210) we put discovery first. Sorting
helps decide how to keep knowledge and does little to reveal what matters.

A single comparison with a second model gave broadly similar caution about loss.
The owner asked that it not be taken too seriously (L28479), and I give it no
further weight.

### Displaced knowledge needs a destination and a reader

The first pass accounted for all 40 principles in an explicit table (L28751). The
second did the same for 30 and found a missing draft and a stale citation
(L92188, L92211). Accounting was useful and insufficient.

- **Collective purpose can vanish.** Every owner expectation had a destination,
  yet the reason for having them together was lost until the owner told the story
  (L39668, L39732).
- **The right words can miss their reader.** Automation advice moved to a method
  that someone writing a one-off documentation script may never open (L92491).
- **Some knowledge should end.** Removing a constraint can simply restore freedom
  (L28122, investigation D).

Five ways guidance can weaken while its wording survives were agreed at Q832.
They are discovery, timing, authority, applicability and understanding (L70063).

## Changes of authority

### From goal to principle

Moving a goal down frees later designers. It can also leave a promise behind. An
old goal owed users a tool under certain conditions. Its citation was replaced by
one to a principle about dividing work between tools and agents. The sentence
still claimed an obligation, and the new target made none (L80484, L81645). The
issue about renaming entries carried that false claim.

What helped was to recover what the citation once established, then compare its
authority with the new target (L80702). Following only the known destinations was
not enough. The agent repaired two, and an independent reader working from the
original goal found a third (L81987).

### From binding rule to guidance that can be challenged

At Q46 the owner favoured ordinary design authority for revising principles. The
reasoning was that anything the owner insists on should already be a goal
(L27999). Protecting every principle would recreate a second set of goals.

The owner added that agents often count reversing a recorded choice as a cost in
itself, mostly during implementation (L28006). Permission alone would not fix
that. Q50 therefore separates the better design from the cost and timing of
moving to it. The owner's refinement was that documentation work can delay a
better idea and never justify dropping it (L28035).

### Authority lost during approved moves

| What weakened | What the owner had been told | How it was found |
| --- | --- | --- |
| Migration ranked the lowest cost during 0.x. The new text only put capability above migration. | Q1267 described three decisions and did not mention the ranking. The agent reported that drafts matched their active counterparts (L91848, L91908). | Two of three reviewers, independently (L92547). |
| “Only the owner can authorize irreversible loss” became “respect decisions reserved to the owner”. | Q1274 proposed reconsidering “conservative wording”. It did not mention who decides (L92031). | The foundations reviewer, finding 1. |
| Independent review became an example in a table. | The change was meant to prevent lost authority. | The correctness reviewer (L70367, L70477). |

The first two have been restored in `docs/principles.md`. The owner answered both
proposals with “agreed on all” (L91845, L92038). Six passages still cited the old
ranking, and the checker passed because every citation resolved (`knowledge.md`,
finding 1).

**The lesson.** Agreement covers what the proposal disclosed. When a rewrite
changes who decides, what ranks first or what is forbidden, show the before and
after together.

### Discretion can be lost too

An unanswered suggestion about a delegated choice had begun to block integration.
Asking for advice was surrendering authority the agent already had (L92719).

## Principle or product

This project uses the methods it ships. A local reminder can hide a defect that
every adopter meets. The owner argued that without such reminders we would “truly be
able to assess how well our own methodology performs” (L70016).

The work separated three things (L70009).

| Kind | Example |
| --- | --- |
| Product design | Why contributors act on unsupported premises and how we help |
| Shipped method | How to decide whether a premise needs checking |
| Local principle | Route Git operations through one library |

Generating a fresh adopting project gave an honest comparison during the
foundations work (L91373). The owner questioned doing it for every edit, and the
agent kept it for changes to assembly or delivery (L92703, L92719).

**What transfers to consumer projects.** Most do not ship a methodology, so the
self-assessment argument is local. The owner accepted Q1017 precisely because
we develop the methodology (L80295). The simpler question does transfer. Would a contributor following the
handbook already do this? If so, a local principle adds reading and a second
version to maintain. If the handbook falls short, a local addition may be right,
and the gap is worth reporting upstream.

## What owner review contributed

### Material that drew out a correction

| What the owner saw | What they supplied |
| --- | --- |
| A question about Git scope with three positions (L27722) | The outside contributor test and the real reason for the limit (L27729) |
| A complete draft of the goals (L39385) | Team size and project scale matter more than Rust, so split them. Also a request to check for lost motivations (L39392) |
| A proposed assumption about owner availability (L39661) | The history of designing for an adversarial owner (L39668) |
| A recorded policy on migration (L69063) | The behaviour that prompted it, which the record had omitted (L69070, L69089) |
| Three relocated principles with destinations (L69969) | The product and principle confusion (L69976) |

### Finding a missing purpose

Two exchanges found a separate goal by imagining its neighbours fully satisfied.

- Excellent explanations could give owners full understanding without
  participation. Would that be as good (Q101, L32111)? The owner said
  participation itself matters (L32118). It became a goal at Q226.
- Every project could have excellent procedures of its own. The owner would still
  want a common way of working (L75865). It became a goal at Q922 (L75872).

I found no equivalent prompt in the current reference. It tests whether a proposed goal
is really a goal. This finds one nobody has proposed.

### Independent readers with the original discussion

The goal draft had already passed one reading and the mechanical checks. Two
further readers with the discussions found missing motivations and two weakened
commitments. One was making contributors aware of constraints they had no reason
to suspect. The other was letting adopters build their own tools (L39541). The
same exercise on principles restored lost reasoning (L40003).

The brief mattered. Readers were asked what the draft had lost, with the owner's
words as the standard. An earlier process that asked whether wording had several
readings produced more wording.

**Limits.** Readers propose more than should be accepted. One doubted that
programmatic composition deserved a goal, and the owner had already ruled on it
(L39364). Reviewers also disclosed reading only part of the discussion, so an
earlier ruling could change their findings.

### Settling enough to begin

The agent first proposed redesigning goal setting before applying it. The owner
preferred recording the foundations early and reopening them later, because
reviews judged against outdated goals would be weak (L39071). A preservation goal
was then reworded with the owner's agreement (Q669, L63396) and a goal was added
(Q922). The count went from 26 to 27.

## Comparison with the current handbook

The reference already carries the challenge table, the cost of alternatives,
required and excluded support, principle exceptions, expectation against evidence
and examination against original statements. The role asks for missing purposes,
accidental exclusions and mechanisms posing as requirements.

| Finding | Reference and role | Elsewhere in the handbook |
| --- | --- | --- |
| Kind, worth and home are separate | Absent | Record covers worth and home without warning that classification biases retention |
| Ask what can leave safely | Absent | Audit asks what can disappear |
| Find a missing purpose through satisfied neighbours | Absent | Not found |
| Avoid principles that repeat the handbook | Absent | Not found for adopters. The local principle covers this project only |
| Compare authority before and after a move | Partial, through displaced knowledge | Author tests edited permissions. Record asks whether a rewrite suggests a stronger commitment and warns that links can resolve while arguments fail |
| Disclose changed authority when asking for agreement | Partial, by showing text and implications | Design asks for explanation of weakened guarantees |
| One flaw in reasoning can justify revising a principle | Partial, through a failed premise | Not found |
| Record why an assumption was introduced | Partial. It asks what the assumption allows | Record asks for its basis |
| Look beyond citations for affected decisions | Present | Investigate and Record |

“Not found” rests on reading the foundations, design, record and investigation
material and searching the rest. I did not read every chapter in full.

## Points worth discussing

These are options with their evidence and costs. None needs to become a step.

1. **Teach the broken cases beside the tests.** The all-benefits experiment and
   the Git contribution show a reader how a sensible question misleads. The cost
   is length. One or two cases may be enough.
2. **Add the satisfied-neighbour question.** It found two goals here. It could
   also multiply goals, so pair it with asking whether the owner could withdraw
   one and keep the other (L27929).
3. **Say that naming a kind does not earn an entry.** One sentence with the
   parser example might correct the bias. Decide whether it belongs in
   foundations or Record.
4. **Help adopters keep their principles few.** Ask what a contributor following
   the handbook would still get wrong. Check this against projects that
   deliberately restate a rule because contributors kept missing it.
5. **Show changes of authority as before and after.** This could sit in the
   reference, the reviewer role or both. Limit it to who decides, what ranks
   first and what is promised or forbidden. A full diff of every phrase would
   bring back the approval burden Q43 removed.
6. **Give the reviewer a downstream question.** Ask which decisions claim support
   from a changed commitment and whether it still says what they need. The role
   currently concentrates on the proposed text and the discussion.
7. **Ask for the story behind an odd limit.** The best explanations came from
   what went wrong before. Treat the account as the owner's testimony.
8. **Offer the owner something concrete early.** A draft or a boundary case drew
   more than category questions. Keep drafts visibly provisional so they do not
   anchor the discussion.

## What belongs to this project only

A consumer should not inherit these as method.

- Rust focus, Git, linear history and the 0.x migration ranking
- Repository storage of issues and plans
- The particular goals, 16 principles and 8 assumptions
- Testing our own handbook by withholding local help
- Two model families as reviewers, and the size of the record-wide search

The search cost was accepted for one large redirection (Q52). A small project can
apply the same questions to a handful of statements in conversation.

## Limits and open questions

- **One owner and one project.** The owner also develops the methods and knows
  them well. A less involved owner may answer differently.
- **Outcomes are mostly documentary.** I can show changed commitments, restored
  rulings and removed duplicates. I cannot show that later software improved.
- **Tool results are missing from the archive.** Where a claim rests on the
  agent's report I cite its message. I checked the restored rulings and current
  wording directly.
- **Counts differ between passes.** The owner expectations are given as 15 at
  L28751 and 16 at L39716. Principles number 40, 28, 30, 15 and now 16 at
  different dates, partly because new ones were added in between.
- **Silent acceptance is unmeasured.** Many replies are “agreed on all”. We know
  two approvals did not disclose a loss. Others may exist.
- **Coverage.** I read Q39 to Q72, Q226 to Q265 and Q780 to Q837 in full with
  their replies. I followed the origins at Q1 to Q38 and later consequences to
  Q1303 selectively.
- **Nothing was executed.** I ran no builds, tests or handbook trials. Whether
  the suggestions help a new project remains to be tried. The evolution of the
  linked-site goal would make a good trial. Publication should survive as a
  purpose while rendering stays open.
