# Review of 0109270d5, "Teach adopters to put quality before a rule"

Scope: HEAD against origin/main, sole reader. Questions: (1) does the AGENTS.md section work on cases, can it excuse
skipping, can a worker use it; (2) fit and length; (3) is the Author section useful and true; (4) is the record true,
did closing the issue lose anything. I had received the owner's personal instructions and AGENTS.md in context.
I read the new section before the design, but the diff's source comment and the issue soon after.

## Findings

1. **Demonstrated, repair before merge. author.md: "An agent broke a manifest on purpose to have one."**
   States a motive the record refuses. `design@knowledge@value-of-guidance` (guidance.md:130-134): the owner saw a mutation
   of Cargo.toml, and "This mechanism does not establish why a contributor chose that mutation." The table in
   `agents-stretch-rigid-rules` says only "A mutation of `Cargo.toml`". Consequence: shipped to all adopters as our experience,
   an invented reason inside the text that warns against inventing reasons.
   Possible repair: "The owner then saw a deliberate mistake put into a manifest, and asked what it was for."

2. **Demonstrated. guidance.md, "What do adopting projects receive?": "Both keep the limit that matters most".**
   Only AGENTS.md does. The new Author section never says that an existing essential responsibility still binds. The principle's
   sentence "For someone who meets an existing rule, this changes nothing" was not carried over. The Author method's own list of
   essential responsibilities (lines 15-16) has the owner-exception formula for that list only. Consequence: a false statement in the record;
   and an author revising rules lacks the limit. Repair either the sentence or the section.

3. **Credible risk. AGENTS.md says "Do not invent it" and gives no honest way to comply.**
   Case: a mandatory field asks for alternatives, none were weighed. Row 2 forbids bypassing, the text forbids inventing, so the agent
   stops and asks. The principle has the answer, "If nobody weighed the alternatives, say so", and the delivered text dropped it
   (design.md:317 and record.md:86 have it for their own cases). One clause would restore it: "Say that there is none."

4. **Credible risk. The last row lost two of its four cases**: a goal, and a risk of losing someone's work for good.
   Case: a local convention says to keep others' scratch directories; it clutters the tree. Row 1 lets the agent depart. "Irreversible actions
   need appropriate authority" covers part of it later in AGENTS.md, and the register table sends goal conflicts to the owner.
   So the harm is partly contained. Adding "a goal" and "losing someone's work" costs a few words.

5. **Credible risk, minor. "Then question the rule itself ... Propose a change or open an issue" has no end.**
   It follows every row, so one sensible departure from optional guidance also owes an issue. That is the
   overextension the Author section warns about ("what is enough"). The internal principle says "In each case" too. Limiting it to a rule likely to cause the
   conflict again would do.

6. **Minor. Workers.** "Ask the owner" and "open an issue" are not open to a worker. The paragraph just above says workers raise conflicts with the
   main session, and roles say so, so I expect most to cope. "Or, as a worker, the main session" would settle it.

## Cases tried

| Case | Result |
| --- | --- |
| Tedious but useful check | Kept. "Tedious is no such harm" and row 2 agree. |
| Mandatory review late in the day | Kept by row 3. No loophole found. |
| Convention that spoils a page | Departs and says why. Good. Then owes an issue (finding 5). |
| Wrong rule stated as mandatory | Not bypassed, brought to the owner. Good. |
| Mandatory field with nothing to say | Stuck (finding 3). |
| "Nobody fears this mistake", to omit a required test | Row 2 stops it if the rule is mandatory. If only recommended, the agent may omit it, which guidance allows anyway. |

The text does not license skipping a responsibility. Whether agents will use it to avoid work is untested, as the record says.

## Fit and length

No contradiction with the surroundings. The last row repeats the paragraph directly above; keep it, since the table is what gets
used, and it completes the scale. Could go: "Rules are there to improve the project." The two closing sentences can become one.
A project rule stated as mandatory also fits the handbook table's "explicit requirements", so rows 2 and 3 overlap, with
nearly the same action.

The Author section adds something the section before it lacks: what overextension looks like, when a rule earns its place, and
the need to say what is enough. The review example is true to the design. The four cases are the principle's; the design marks them as our reading
and the text hedges with "tends to".

## Record and closed issue

- Leads of the issue are carried out or kept, except one: watching in the migration whether agents use the principle to avoid work.
  The design keeps the uncertainty, but nothing now prompts anyone to look. The running assessment in the plan could take it.
- Plan: I compared the answers to Q1528-Q1530 and the quotations with the session transcript. They are faithful. Pull request 187 merged and the five
  readers match what the session told the owner.
- The closed issue is still cited in docs/work/record-migration/material/review/two-principles.md:116 and reading-testing-record.md:104.
  I could not establish whether `check` accepts that. The only binary in the slot predates the commit, and it stopped at an unrelated phase.
- Bundle sources and the generated AGENTS.md and author.md agree in the diff.

## Not examined

No build, no gates, no trial with fresh agents.
