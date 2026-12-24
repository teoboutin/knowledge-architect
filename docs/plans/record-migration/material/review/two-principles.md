# Foundations review of two principles

Commit 016848da7, slot 4. I changed nothing in the slot. The owner's reply "Q1505 yes thanks exactly what I had in
mind" was copied into my context. It is about the AGENTS.md text on launching agents, not about either principle.

## Questions

1. Does each say what the owner wants, no more and no less?
2. Do they fit the goals, other principles, assumptions and essential responsibilities? How does the first live beside
   `rules-serve-quality` and mandatory reviews? Is one redundant?
3. Two further cases each. Where do they mislead, and is the limit stated?
4. Could an agent use the first to skip a mandatory responsibility?

## Conclusions

- Both follow a real request of the owner. Neither is redundant. Neither conflicts outright with a goal.
- `teach-methods-before-rules` needs edits before it is relied on: findings 1 to 3. No goal has to change.
- `git-is-reached-through-the-shared-library` is faithful in substance. Its scope is missing from the declaration: finding 5.
- Both contain wording the owner has not confirmed: findings 2, 3 and 7.

## `teach-methods-before-rules`

### 1. Read alone, it can be used to set a mandatory rule aside (risk, wording defect)

The declaration never says that it addresses someone writing or revising guidance. It says "Leave the choice to the
agent" and that a rule should state its purpose "so that a reader can tell when a case is outside it".

Case: an agent finishes a small code change and wants to skip the independent reader. From `docs/principles.md` or
`klarch show principles` it can argue "the review rule exists for risky work, this is outside it, and the choice is
left to me". AGENTS.md says that only the owner can make an exception to an essential responsibility.

What protects against this today:

- AGENTS.md puts essential responsibilities above local principles. A careful agent is therefore stopped.
- `rules-serve-quality` has a table that says who may depart from what. The new declaration does not point to it.
  Its own text says it applies "once the requirement exists", but only in the prose after its declaration.
- "Too little is a failure as well" names the mandatory review. It is outside the declaration, so the collection omits it.

Foundations asks for enough context in the declaration to judge when it applies, even when it is read apart. I have
not seen an agent misuse it. Two sentences would do: this is for whoever writes or revises guidance, and an existing
mandatory rule stays in force, with `principle@rules-serve-quality` for a conflict.

It should also separate two things. A case the rule does not cover, by its own words, needs no permission. A case it
covers but where it seems pointless is an exception, and for an essential responsibility that is the owner's.

### 2. The test for when to use a rule is narrower than the rules the project needs (defect)

"Use a rule where the result itself must never be missing, or where a mistake cannot be undone." The owner did not say
this. The agent derived it from the review example and reported it at L9756. The owner answered only Q1505, on another text.
The record does not say that the test is ours.

Legitimate rules fail it:

- Asking before more than about ten agents, which the owner suggested in the same message. It protects a budget.
- One worktree per task and other shared conventions. The goal `common-development-workflow` wants
  contributors to "rely on common ways". Their value is that everyone does the same thing.
- A choice the owner reserves or rules on.

It is also hard to apply to existing essential responsibilities. "Identify opportunities for improvement as you work" names no result
that must never be missing, and does not say what is enough. The principle then reads as a verdict that it should not be a rule.

`preserve-opportunities-for-judgement` and the Author method use a graded test: the more a rule costs and rules out,
the stronger its case must be. `conventions-for-modelled-knowledge` allows one required spelling where alternatives mean the
same, which is again a shared convention. The owner's words are a preference as well ("we prefer teaching methods and leave a lot
to agent discretion"). Presenting the two conditions as the clearest cases, beside coordination and the owner's
reserved choices, would fit all of these.

### 3. The exemption for mechanical checks is too broad (defect)

"A mechanical check or a tool can be strict about a form it can verify." The owner did not say this, and it is stated
without a limit. The project's own evidence goes the other way:

- The internal heading check verifies a form. Under `rules-serve-quality`, passing it at once would have meant
  repeating 265 titles as headings. It is the reason for the 170 expected findings on this branch.
- `preserve-opportunities-for-judgement` asks what would go wrong before adding any "gate, refusal or mandatory step". `structure-for-judgement` says to weigh a check's benefit against its upkeep.

Case: a check that every test comment has a "Mutation checked:" line. The form is verifiable. It would bring back the
invented mutations that this subject gives as a failure. Being verifiable shows that a check is possible, not that it is worth having.

### 4. Smaller points in the surrounding subject

- **The owner's hedge is lost.** The page says the owner "described on 18 December 2026 how we got there". They wrote
  "Those are just reflexion about what adding such requirement can lead to. I have not measured, but I think this has probably
  happened several times" (codex 01a27ad6 L32215). The section heading "A good method turns into a bad rule" also states it as fact.
- **"Over many sessions"** is not in the message of 24 December. The owner says agents are "quite prone" to it. Drop it or source it.
- **A fear is listed as an outcome.** The third row of "What it looked like" sits under "What followed", but the owner
  wrote "I fear this might led agents to". The row's text says so. The sentence below then calls all rows "observations".
- **The review summary drops the deadline.** "Who answers, when, and whether a repair is read again is left to the
  agent" omits "before integrating", which the goal and AGENTS.md require. An agent could read it as allowing review after the merge.
- **"A new rule is the last remedy"** is ours and stronger than the owner's preference. Their review example is a case
  where light guidance fails.

### Other cases tried

- **Briefing a less capable worker.** "Leave the choice to the agent" relies on
  `assumption@independent-engineering-judgement`, which is about the main agent. The subject on precision says the main
  session can settle a choice before dispatch when a worker lacks the ability. The principle does not state this limit.
- **How to investigate a bug.** It works as intended: explain techniques, say where each stops helping, impose none.

### Relation to its neighbours

| Principle | Who uses it | When |
| --- | --- | --- |
| `teach-methods-before-rules` | Author of guidance on development | Deciding whether to require something, and how to write it |
| `preserve-opportunities-for-judgement` | Designer of a tool or method | Adding a gate or automating a step |
| `rules-serve-quality` | Someone following an existing rule | The rule makes the work worse |

The first two overlap on mandatory steps, with different emphasis. The only real duplicate is the end of
`rules-serve-quality` ("When you write a rule, say what it is for and where it stops"). It could cite the new principle.

Mandatory reviews fit. The rule names a result, says what is enough and leaves the rest open, as the owner's example
asks. `independent-review` says the same.

I also checked whether it belongs in the handbook rather than in a principle. On 20 December (L69977) the owner said that
methodology which applies in any project should ship as instructions. This principle governs how we write our methods,
and they asked to record it "in the project". It is fine here. `issue@methodology@teach-that-rules-serve-quality` covers adopters.

## `git-is-reached-through-the-shared-library`

It is declared in crates/version-control/**git**/docs/design/calling-git.md, not in crates/version-control/docs/design/.

The owner's words (codex 01a27ad6 L69463) support the substance: a centralised wrapper, a principle so that future
work follows it, nested in this very subject.

### 5. The declaration omits its limits (defect in the collection, minor on the page)

- **Rust.** The owner spoke of driving Git "from rust code". The declaration says "When a tool needs something from
  Git". `.github/workflows/release.yml` line 37 runs `git merge-base` in shell, reasonably. Only the sentence above the declaration mentions Rust.
- **What belongs in the library.** "Add the operation there if it is missing" would send "choose which commits to
  fold" to the library. The page rules that out two sections later. The collection shows no trace of it.
- **Tests.** Case: a test of a history command reads the result with `git rev-parse` directly, as
  `crates/testing/tests/history.rs` does. Through the library, a defect in the library could hide in both the command
  and the check, which `one-computation-per-answer` and the oracles reference both warn about. The issue counts every test as code to
  move and says the owner admitted tests as users of the library. Being allowed is not being required. Neither
  text says when a test should stay independent.

### 6. The example suggests a repair that has not happened

"`mutate` once ran Git by itself [...] The library removes those variables from every call." `mutate` still runs Git by
itself. It has no dependency on the library. `run.rs` line 618 keeps a copy of the variable list, and `harness.rs` line
419 removes none. These are the only two production calls outside the library.
The page ends with "Some code still starts Git without the library, mostly tests", which hides that the motivating example
is the exception. The issue states it correctly.

### 7. The owner has not seen this wording

They said they would reword the title. An earlier draft shown to them on 20 December (L69533, `principle@shared-git-access`)
drew no comment on its text. On 24 December (L9448) they were told its title and that "The wording is mine". Their
reply (L9450) answers another question. Show them the text. The earlier draft gave the reason more concretely: a private call
"can silently bypass the rules that keep callers in agreement about which repository and index they are operating
on". "Misses what the first has learned" is vaguer.

Small attribution point: the owner's reason was that tools "need to read or modify git history". The page widens it to
"read or change a Git repository" and attributes that to them.

It fits `one-computation-per-answer` and `protect-project-work`, and I found no conflict with a goal. As a principle it
can be departed from with a reason, which leaves room for the cases above.

## Coverage

Read: both subjects whole, the exchange of 24 December from the requested line, L69454 to L69980 of the Codex session in
part, L32215, the goals, AGENTS.md, the foundations reference, part of the Author method, the neighbouring principles
and the issues cited.

Not established:

- I read the goals and the other principles in full, except the end of `migration-by-hand`. I read the assumptions except the end
  of `cooperative-participants`.
- I did not find where the owner admitted tests as users of the library. The issue gives no source.
- I ran no agent on the text to see whether it misreads the first principle.
- I did not run `cargo klarch check`.
