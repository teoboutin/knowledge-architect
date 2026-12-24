# Review of `principle@rules-serve-quality` (66ccd68aa against origin/main 4a2278cbe)

I started without the conversation that produced the work. I had the two owner
statements quoted in the assignment, not the question on the branch merge that
the first one answered, nor the replies between them. "Demonstrated" below means
I read or ran it. "Judgement" means a reading someone could dispute.

## Verdict

The principle says what the owner asked for, and its table fits AGENTS.md. Repair
findings 1 to 4 before integration. Put finding 5 to the owner.

## Findings to repair

### 1. The example conflicts with the plan and its reason does not hold (demonstrated)

The principle ends: "Making each one pass would mean writing headings with no
thought behind them. The owner agreed to leave the check aside on that branch and
to merge a few commits that each pass".

- **The plan still calls this open.** docs/plans/record-migration/README.md:142
  has "Open, Q1492: what the branch becomes at the merge", and line 134 has Q1491
  open too. The commit edits process-notes.md beside it and leaves both lines.
  The principle and the plan now disagree on whether the owner has decided.
- **The agreement is wider than my evidence.** As quoted to me, the owner agreed
  to one commit per part. Ignoring `commits` was their recommendation "for
  consumer projects". The full exchange may cover our own branch. The caller can
  settle it. The owner's words are not cited in the subject.
- **Passing does not require filler.** The tree passes `cargo klarch check` today
  with 294 subjects lacking a heading, because knowledge-architect.toml:18 sets
  `legacy-records = true`. I set it to false in the slot: 294 findings, and
  `show principles` refused. I restored it. The check fails only because we
  choose to turn the setting off from the first commit (Q1486).
- **"That each pass" depends on that same setting.** With it off, a merged
  commit for the first part fails, since later parts still lack headings. With it
  on, each part can pass, and so could the working commits.

Consequence: the one worked example teaches "this check forces filler" where a
supported setting avoids it. A reader applying the principle's own question, what
does following the rule do here, would reject the example.

### 2. "Name what a reader would lose" can be read two ways (demonstrated in the text)

It follows "Ask what the rule was meant to protect and whether following it does
that here". It can mean what a reader loses if I comply, or if I depart. The
next sentence suggests the first. This is the only test standing between the
principle and an excuse, so it matters.

Case: an agent does not want to write a regression test. It says "nobody fears
this mistake" and, reading "lose" as the cost of departing, answers "nothing".
On the first reading it would have to show harm done by writing the test, and
could not. "A reader" also fits a page or a commit, but not a test or a work
practice, where the loss falls on a maintainer or on the time spent.

### 3. The account of 0.12 claims more than its sources (demonstrated)

What holds:
- Both owner quotations are exact, and the owner's account is attributed.
- The recording skill at v0.12.0 says to "search for the arguments for and
  against it, its costs and its rivals, and record what the search finds".
- The development skill says each claim has "the test that could refute it",
  "observed failing before its code exists" or with "a recorded mutation check".
- "We have not measured how much" is there, and is right.

What does not:
- **"We can trace some of it"** follows the owner's claim that agents
  manufactured arguments and tests. The rules show how that could happen. The
  subject cites no invented argument or test, and the plan still lists an
  example from our record as something to choose.
- **"a practice that new tests copied from their neighbours after the rule had
  gone".** `design@knowledge@experience-into-guidance` says: "We cannot tell
  whether precedent determined the choice". The new text states the cause.
- **"describes mutations aimed at odd targets".**
  `design@methodology@choosing-verification` reports this as the owner's
  observation, says some had a purpose, blames a tool that made mutations cheap
  as well as the rule, and says requiring a mutation first had helped. Citing it
  as our own trace mixes the owner's account with our findings.
- **An omission.** The recording skill sent equal rivals to the owner as a tie.
  The plan says so. Without it the rule looks more one-sided than it was.
- The commit message states the cause as fact: "Version 0.12 had agents invent
  arguments and tests because a rule asked for them".

### 4. The changelog states the owner's judgement as an observed fact (demonstrated wording)

"We think" covers only the first sentence. The next, "Over time agents complied
by inventing what a rule asked for, and carried its form to parts of the project
it never covered", has no qualifier. The evidence is the owner's experience and a
mechanism in the rule text. An adopter cannot check it, and may take it as
established for their project. The first part of the entry says "could produce",
which is accurate.

Usability for someone who sees only the changelog: "look at the instructions you
wrote yourself under 0.12. Ask what each one protects and whether it still does"
can be acted on. Two gaps remain. "Carried its form to parts of the project it
never covered" has no example, so a reader may not know what to look for. The
entry does not say what to do with an instruction that protects nothing, or that
one with a forgotten purpose needs investigating before removal. The entry gives
that warning for tests and not for instructions.

Telling adopters the diagnosis now fits "Shipping it can come later on". The
plan requires the lesson to reach them with its reason, and the entry does not
ask them to adopt the principle.

## For the owner

### 5. The table is a limit the owner has not ruled on

The opening says quality comes "before any rigid rule we have". The table then
lets quality win at once only in the first row. For a failing check or an
essential responsibility, the contributor asks first. That narrows the owner's
literal words. I think it is right: AGENTS.md says only the owner can make an
exception to an essential responsibility, and that these take precedence over
local principles. Without the third row the principle would contradict it.
The owner should see the limit, since they said "any kind of rigid rule".

Points in the table that need a decision or a repair:

- **Many of our rules fit no row clearly.** The guide has mandatory rules that
  are neither an essential responsibility nor merely a convention, for example
  pushing only after `cargo klarch commits` passes, or no operation that can lose
  content. AGENTS.md also counts "explicit requirements in the instructions you
  receive" as essential responsibilities. One agent files the push rule under
  "convention" and departs alone. Another files it under the third row and asks.
  These rigid rules are the ones the principle is about. Say which row covers a
  mandatory project rule.
- **"A safeguard for someone's work ... Only they can make the exception" is a
  new restriction.** `principle@protect-project-work` is a principle, and
  foundations.md lets a contributor "explain an exception". The table reserves
  it to the owner. That may be wanted, but nobody has said so.
- **"If it happens again, change the rule" is weaker than "I'd rather question
  their existence".** It waits for a second case and speaks of changing, not
  removing. The next contributor may not know of the first case
  (`assumption@no-prior-context`), and a departure is explained only "where
  someone would otherwise take it for a mistake". Recurrence can go unseen. It
  also names no owner involvement, though changing a handbook rule reaches adopters.
- **"Work" in the title is wider than "documentation and readability of
  commits".** The second statement names arguments, tests and work practices, so
  I read this as faithful. Confirm it extends to code.

## Delivered alone by `cargo klarch show principles`

It can be used. The occasion ("producing something only because a rule asks for
it") is recognisable and the four symptoms are concrete. The table says what to
do. Weak points:

- The example says "a check" and "that branch" without naming either. A newcomer
  cannot follow it, and it shows only the middle row. The first row, where the
  contributor acts alone, has no example.
- The caution that removing a rule "can bring back the problem it solved" and the
  comparison with `principle@preserve-opportunities-for-judgement` are in the next
  section, which this command does not deliver. foundations.md asks for enough
  context in the declaration itself. One clause would do.
- It says not to invent, but not what to write instead. design.md:303 already
  has it: "If nobody weighed the alternatives, say so."

## Cases tried

| Case | Result |
| --- | --- |
| Skip independent review because "it adds nothing here" | Stopped by row three. Holds. |
| Skip a boring but useful check | Stopped by "merely tedious". Holds. |
| Skip a regression test by saying nobody fears the mistake | Depends on finding 2. |
| Write "Placeholder" headings to pass `check` | Stopped by row two. Holds. |
| Leave a table or list convention that hurts a page | Allowed at once by row one. Holds. |
| A check that rejects correct text | Row two gives a route: propose a change or ask. Holds. |
| Drop a step that costs effort and protects nothing | "Merely tedious has not made the work worse" gives it no support here, though the owner also blamed the "overly procedural shape". `principle@lifetime-cost-of-work` covers it, but nothing points there. A possible false stop (judgement). |
| Depart from a mandatory guide rule | Unclear, finding 5. |

## What holds

- It agrees with the goals. The preamble puts the owner's authority first and
  quality before efficiency. `##branch-work-shaped-for-review` supports readable
  commits and row three protects `##independent-review`.
- It does not duplicate `principle@preserve-opportunities-for-judgement`, which
  concerns adding a requirement. The subject says how they differ.
- "Say what it is for and where it stops" answers the owner's point about agents
  generalising rigid rules.
- The issue is accurate on what Author and AGENTS.md say, and keeps shipping open
  as the owner did.
- `cargo klarch check` and `cargo klarch commits` passed, so the generated copies
  match their sources.

## Not covered

I could not read the owner exchange itself. I did not search the record for an
invented argument, or test the wording on fresh agents. I did not run the gates.
The slot is clean and no process of mine is running.
