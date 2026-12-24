# Review of 9ad178bff, Design method and one row of AGENTS.md

Questions: the six in the assignment (try five owner exchanges; harm from faithful use; the example;
fit and cuts; what of the 0.12 skill is missing or came back wrongly; were removed passages worth keeping).

Method: read the delivered page whole, tried the cases by reading, then the diff and the 0.12 skill.
No agent was run on the text, so "risk" below means a plausible reading, not observed behaviour.
My context held one copied message of the owner (0.12 skill good, smoke test later). I also saw the
design record and the issue, in the diff, after reading the page. Fragments included by the skill were not expanded.

## 1. The cases
| Case | What the page makes me do | Good partner? |
| --- | --- | --- |
| Workable but weaker proposal | l.186: argue for the better one, after improving theirs | Yes |
| Wrong fact | l.189: check, tell them | Yes. AGENTS.md also covers what cannot be checked |
| Removing an option | l.627-643: why unused, what it was for, cost of keeping | Yes, the best part. It sits under "Keep the discussion coherent", an odd place |
| Trivial name | l.70, 238, 573: decide and report, or recommendation plus reason | Yes. A public name goes to l.250 |
| "Sounds good" to four choices | l.582: state what I take as settled. I can declare all four settled and go on | No. See A |

## Findings
A. (gap, l.582) Silence after the agent's own reading becomes consent. The page never says what to do with a
   choice the answer did not clearly reach. 0.12 "Who moves what": a vague word "closes nothing", but a positive word
   to a displayed list does close it. l.80 covers unanswered proposals only.
B. (gap, l.697-731) No recap before the end. 0.12 showed every thread, assembled from all rounds, for contest.
   Dropping states is fine; the recap itself protected early choices lost in a long talk. Transcript review happens after,
   and compares; the owner does not get the list from it.
C. (contradiction, l.200) "An explicit ruling ends the argument within its scope, until they revise it" against AGENTS.md
   "Raise evidence that calls its grounds or consequences into question". The next sentence speaks of what was "agreed",
   which AGENTS.md distinguishes from a ruling. A reader can stay silent about new evidence. Previous wording was "Respect".
D. (risk, l.31-34) The mandatory bullet requires "the strongest other way you know" with no exit. The exit (none found,
   say so) is at l.235, as guidance, which AGENTS.md ranks lower. This invites the invented rival.
E. (risk, l.172-184) The commit removed "Use the questions that illuminate the choice". The table now reads as five answers owed for each
   proposal, with a drawing and a comparison with doing nothing. "Match this to the choice" comes 60 lines later, in another section.
F. (defect in the example, l.213-227) "the average flow moves by 3%" has no baseline: malformed rows have no usable value.
   "have not checked whether the archive is a third" models leaving a checkable premise open, right where l.32 and l.233 say check first.
   The rest is believable and teaches well: purpose kept, cost, rival, a question only the owner can answer.
G. (weakened, l.588) "say once what it breaks". 0.12 kept an unacknowledged finding visible into the plan or commit, and held
   irreversible parts. Here a missed warning disappears.
H. (minor, l.153-156) "sets no limit on what you may propose": 0.12 asked that bundling be cheaper or shape this work.
   Proposing is not doing, and AGENTS.md limits scope, so small.
I. (minor, l.195) "The owner insisting is no argument, though they may be deciding" gives no way to tell. Ask which it is.

## 4. Fit and cuts
Repeated: pausing on a reserved choice at l.81, l.204 and l.719; tracing a changed premise at l.201, l.285, l.587, l.601.
Cut first: "Try separating responsibilities" (353 words) and "Would a module split help" (204), which overlap
references/architecture.md. Keep two sentences and the link. Loss: the Model/Input/Logic/Outcome/Render table and split table
must move there, since that reference has only parts of them, and fewer agents will open it.
The record says the owner saw weak architecture advice as a root problem, so ask before that cut.
Second: Premortem (432) to about 200: keep the thought experiment, one example, no table. Loss: the prompts by kind of failure.

## 5. The 0.12 skill
Back: symmetric argument, better shape against a working one, drawings, checked premises, pre-committed evidence, ties.
Missing: A, B, G; "Compress before concluding", one sentence naming the mechanism that produces recurring failures;
no redesign pushed while the incident is open. Direction before migration cost survives at l.98.
Came back and should be softened: D and E. Thread states, tables and closure rules stayed out, rightly.

## 6. Removed passages
Worth restoring: "Use the questions that illuminate the choice"; "invite answers outside the alternatives you proposed";
a recommendation for every choice (now stated only for small ones, l.238); "identify what changed your mind".
Rightly removed: continuity/consistency/convergence table, question ranges, the importer paragraph (record.md l.303 covers it).
A better alternative found after approval, with nothing undermined, is now only in AGENTS.md (Approval row).
