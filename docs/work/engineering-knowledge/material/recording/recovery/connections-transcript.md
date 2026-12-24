# Connections: what the owner discussions add

## What this changes for you

The three subjects are sound, and I found no later owner statement that reverses them. The gaps are about use:

1. **The repeated-explanation argument has lost its history and its most usable test.** The owner moved from "strongly advise against" to accepting independent accounts. `shared-premises` gives only the end point.
2. **The impact-analysis route is weaker than `direct-reliance` suggests.** A lookup on a design or grounding subject lists reliance and ordinary citations together, unlabelled.
3. **The declarations we have are thin evidence.** By my count there are 444, of which 434 target design subjects and only 2 carry an explanation.
4. **The owner's own example of a bad citation is missing**: citing a goal because it is about authority, not because it supports the argument.

I read the record at `4d52c485b`. `L` numbers are native transcript lines. Many owner replies are a bare "agreed" to an agent's wording, so I mark those as agreed.

## How the owner's position moved

### Repeating an explanation

| When | Position | Source |
| --- | --- | --- |
| Early | A restatement drifts even with a reference beside it. If it is never reliable, the reader must follow the reference anyway and the restatement wastes tokens. "I would not prohibit that, but I would strongly advise against." | Owner, L27806 |
| Q255 | Explaining why a fact matters locally is knowledge in itself. | Agreed, L40054 |
| Q493 | "Explain the local consequence. Refer to the maintained premise." | Agreed ("I think it does"), L43014 |
| Q666 | The cost of maintenance is acceptable; forgetting it is not. Restating with a reference is probably fine if changing the fact would already require revisiting the local explanation. | Owner, L63343 |
| Q880 | Relax the rule "a lot". A fact may serve one subject after another stops needing it. | Owner, L73226 |
| Q883–886 | Sharing a premise differs from depending on another explanation. Drop the general presumption against restating, but keep stronger guidance against maintaining one evolving standard twice. Judge a separate account on its merits, not on how many uses it has. | Agreed, L73356 |

L27806 and L63343 are superseded as rules, but they explain the risk. Don't quote either as the current position.

### Citations and reliance

| Point | Source |
| --- | --- |
| Most citations are "semantic-less"; `Relies on` was the only exception. | Owner, L3068 |
| Past instructions probably caused excessive citations. | Owner, L27571 |
| "Bear" was a stopgap from early record searches; nearly everything bears on everything. | Owner, L27718 |
| The model can never guarantee that a detected meaning is correct. Relationships are probably optional. | Owner on Q88, L29041 |
| Follow citations to find impact; don't rely on a checker failure. | Owner on Q486, L42978 |
| Reliance usually needs no second mention in prose. This corrected the agent's proposal to keep that rule. | Owner on Q494, L43014 |
| Consider citations from implementation and methodology too. | Owner, L73691 |
| Usefulness in either direction justifies a citation. Don't require one at every implementation. | Agreed, Q890–891, L73766 |
| Methodology deserves more maintenance citations, because its edits are easy and their effects unforeseen. Wording tests would not help. | Owner on Q892, L73766 |
| A reliance cycle is "probably a sign that the record is ill formed", though cycles stay permitted. | Owner, L69463 |
| Revisiting affected knowledge is an essential responsibility of any record edit. A rename tool could make agents stop paying attention to it. | Owner, Q1024–1025, L81693 |
| Reviewers need specific direction to check that structure is used "not too little and not too much either". | Owner, L95550 |

## Where the record stands

| Reasoning | Current home | Gap |
| --- | --- | --- |
| Two tests: replace a solution, correct a premise | `shared-premises`, `record.md`, `organisation.md` | None |
| The Q666 test: would we revisit this anyway? | Only by example (checkout disposal) in `organisation.md` and `design@methodology@partition-by-argument` | The question itself is not stated |
| Forgetting, not cost, is the danger | Implied in `shared-premises` | Not given as the reason |
| Evidence of drift: nine inconsistencies in about ten texts, ten missed repairs | `partition-by-argument`, `grounding@methodology@shared-wording` | No link from `shared-premises` |
| Citing for either direction, six purposes | `citation-purpose`, `record.md` | None |
| Citing a goal for its topic or authority | `record.md` covers only owner authority over a tradeoff | Missing from Connections |
| Methodology citations and wording tests | `writing-and-testing-methods.md` | No link from `citation-purpose` |
| Reviewers check use of structure | Knowledge review role | None |
| Automation can hide the occasion to revisit | `design@knowledge-architect@attention-after-automation`, `design@methodology@maintaining-affected-knowledge` | No link from `direct-reliance` |

## Counterexamples worth using

**1. A valid citation that supports nothing (owner, L29142).** Decisions resting on owner authority often cited the owner-authority goal. He called this meaningless: that goal grounds how the methodology is written, and a target project has no such goal to cite. Q492 agreed a test for this: complete "the cited knowledge matters here because…" (L43005, L43014). I found neither in the maintained record.

**2. Lookup hides the distinction we ask authors to make.**
- `cargo klarch show design@history@old-head-kept` lists `the-old-head.md:131`, a prose citation, and `:136`, the reliance bullet, in the same way.
- `show grounding@transcript@codex-history-discovery` lists four sites. Only `the-transcripts.md:52` declares reliance.
- Principles and assumptions do get a separate "Declared applications" list.
- The impact-analysis row in `direct-reliance` says to start from the finding and examine what relies on it. Today the reader must open each site.

**3. Declared reliance misses real dependencies.**
- In an early experiment, following only reliance lists cut neighbouring entries from 152 to 85, but missed 11 of 28 reversal candidates (agent, L3059). That was a retrospective script on the old record.
- `issue@knowledge-architect@heads-stand-on-heads-they-do-not-cite` lists thirteen possible undeclared dependencies. The pass that created the lists marked only what prose already cited.
- `issue@query@the-selection-could-follow-the-relies-on-lists-alone` covers the same question, and nothing references it.

**4. An uncited caller, still live.** `issue@git@rev-parse-answers-none-for-every-git-failure` names three affected callers. Only `snapshot.rs:76` cites it. `check/src/commands/history.rs:343` and `check/src/extension.rs:165` do not. The issue body finds them; reverse lookup doesn't.

**5. Closing an issue without removing the workaround.** At `63b674506` the scanner learned balanced parentheses to a limited depth. The angle brackets stayed and only the comment changed. This shows that "revisit" does not mean "remove". `implement.md` teaches the rule, but the case itself is only in the plan (`recording-examples.md`).

**6. The reflog pair.** `shared-premises` handles this correctly: independent tools are hypothetical, and our own history design is the dependent case. Keep both halves. An earlier draft had it backwards, and two reviewers caught it (L73636).

## Recommendations (mine, not agreed)

1. **`shared-premises`:** state the Q666 question, and say that forgotten maintenance is the danger. Explain briefly why the stricter rule was attractive and what defeated it: treating one user of a fact as its owner creates a false dependency. Link to `partition-by-argument` for the drift evidence.
2. **`citation-purpose`:** add the authority-goal example with the "matters here because" test. Add the parentheses case. Link to the methodology subject instead of repeating it.
3. **`direct-reliance`:**
   - Say what lookup shows today for each kind of target.
   - Link both open issues.
   - Say that a missing explanation is normal, but existing lists came from an older practice and deserve a check during migration.
4. **Open an issue in Query** for labelling reliance in incoming references. Q803 agreed to show the explanation with incoming reliance (L69463), but the discussion was about principles and assumptions. Extending it to design and grounding is a new choice.
5. **Keep the three subjects separate, but place `shared-premises` beside the other two**, as `recording.md:59` already plans. They answer different questions: what is shared, why point, and what depends.
6. **Leave out** new relationship kinds (deferred, Q888), required explanations, and any rule to cite every caller.

**One case could run through all three subjects:** the checkout disposal policy. The reviewer's advice relies on it, a comparison may only cite it, and copying the directory layout adds a needless dependency.

## Coverage and limits

- **Conversation:** I extracted the full view through L96516 and keyword-searched all 562 owner messages. I read the main exchanges around Q486–495, Q666, Q787–804, Q879–893 and Q1024–1028. Some long agent messages were cut, and a point made in other words could be missing.
- **Transcript gaps:** the tool reports one call without a result, at L96535, and 888 context or unattributed observations were omitted.
- **Earlier reports:** I read report 2132 and part of the exposition-boundary record review. I only keyword-searched the other saved recovery and discovery reports, and did not open every worker report through 2332.
- **Counts:** the 444 covers tracked Markdown under `docs/`, excluding plans, test projects and the handbook. I did not judge whether individual declarations are right.
- **Not checked:** the 46% and 50% sample figures in `direct-reliance` against their source. The "missing" claims rest on text searches plus reading the relevant subjects.

I made no project edits, and nothing is still running.
