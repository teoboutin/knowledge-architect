# Independent review: shared reviewer teaching

**Subject:** staged tree `67f2f3a12` on `engineering-knowledge`, compared with `9dc623a9b`. The staged tree was unchanged when I finished.

**Verdict:** the direction is sound. Placing each specialist opening before one shared brief keeps the nine jobs distinct. I'd repair finding 1 before integration, because it can reverse a verdict. Findings 2 to 4 are smaller wording changes. These are readings of the text and I launched no reviewer, so the failures below are predicted, not observed.

## Findings

**1. The brief doesn't say which standard applies when the contribution changes the standard.**
- **Location:** `findings.md`, "Use the assigned checkout's AGENTS.md…", "Judge the work by the criteria applicable to its authors" and "Continue to judge the work against the commitments in force".
- **Evidence:** the assigned checkout already contains the change. The plan covers this in "Where prose alone is insufficient": examine a changed standard against its previous purpose before judging by the revised text. No reviewer role carries that. `methods/review.md:66` says "Compare editions when guidance itself changes", but in the section on dispatching workers.
- **Case, any role:** a branch weakens a verification requirement and skips that verification. The reviewer reads the amended rule, finds the work compliant and reports nothing.
- **Case, foundations:** the owner agrees to narrow a goal. One reader treats the old goal as in force and reports the agreed change as a violation. Another treats the proposed text as in force and misses an unauthorised narrowing. The role's opening, which starts from the owner's statements, reduces this risk but doesn't resolve the wording.
- **Repair to consider:** one shared sentence. If the contribution changes a standard or commitment, compare it with the previous version and the authority for the change before using the new text as the criterion.

**2. The test for findings fits software and documents better than conversations.**
- **Location:** `findings.md`, "Test your own finding" and "Preserve the value of your starting point", as assembled in `roles/transcript.md`. The starting-point problem also affects `roles/foundations.md`.
- **Case:** the main session tells the owner that all checks passed, but one was skipped. It would have passed. Asked who meets the problem and with what consequence "through the actual caller", a reviewer may drop the finding because the code works. The owner still approved on a false account.
- **Related wording:** both roles start from the discussion, yet the shared text treats a conversation as something to consult after forming a view. It also asks for a caveat about explanations already seen. That could produce routine disclaimers that say nothing about the review.
- **Mitigation already present:** the transcript opening asks what would change the owner's understanding. This is a risk, not a demonstrated defect.
- **Repair to consider:** say in the transcript opening that a misled owner is itself the consequence, even when the result works. Say in both openings that the exchanges are primary evidence, not contamination.

**3. The main example gives cold readers a known answer.**
- **Location:** `findings.md`, "How to challenge a convincing result", and the second paragraph of `cold.md`.
- **Evidence:** both describe a plan whose report links work but don't show what is current. That is the defect found in this project's own plan (`material/investigation/preservation.md`, finding 2).
- **Consequence:** a cold reader of this plan is told where to look. Reporting the ambiguity would no longer show that a newcomer notices it. In other roles, the same example may draw several reviewers to one documentation concern. A correctness reader gets no worked software failure in this section.
- **Repair to consider:** use a neutral example in the shared text, such as a writer that rejects duplicates while an import path bypasses it. Keep the cold example general, and avoid counting these roles as fresh evidence on the archive question.

**4. The brief encourages deeper pursuit without mentioning the time limit.**
- **Location:** `findings.md`, "Pursue important doubts while another check could change the answer".
- **Evidence:** managed workers get 900 seconds (`operation/processes.rs:97`). Neither the worker prompt nor the report contract states this. The plan and the earlier critique both record the gap.
- **Consequence:** a diligent reviewer can be stopped before replying and lose an established finding. The new text makes that somewhat more likely.
- **Repair to consider:** state the limit at launch, which is a runtime change. Until then, advise reviewers to report established findings with their gaps instead of exhausting every doubt.

## Gaps in the rationale and plan

- **The benefit is untested, and the design doesn't say so.** `##review-axes` says the opening question "gives reviewers a way to start even when the change looks right". The plan calls comparative trials proposals. Record that status, the cost of repeating the brief in every role, and what would prompt tailoring or shortening it.
- **Agreement is unclear.** The Q1072–1079 sections don't separate what the owner settled from what the session proposes. The README does this for Q1068–1071. I didn't check the conversation.
- **Direct readers get no working conditions.** The managed prompt says checkout edits are disposable. The correctness role invites checks "in the checkout", and a directly dispatched reader may be in the author's worktree. This predates the change, but matters if the role is meant to stand alone.

## What held up

- **Assembly:** the shared section is identical in all nine generated roles. No source comments leaked into them, and each specialist opening comes first.
- **Cold reading:** the opening explicitly defers the journal and earlier verdicts even when access is offered. It still allows ordinary project references, as Q1072–1075 intends.
- **Specification:** deriving cases before reading the implementation survives, and the shared example reinforces it.
- **Transcript:** following claims to evidence in both directions survives, as does the later check for lost knowledge.
- **Challenging a rule:** a reviewer can question a commitment without excusing nonconformance to it. Finding 1 is the exception.
- **Excluded conditions:** the brief asks whether ordinary use could still reach an excluded case, which answers most of the earlier critique's concern.
- **Reporting:** findings are separate from repairs, "nothing to change" is legitimate, and useful knowledge from sound work now has a place. That last point was agreed earlier but had not reached the roles.

## Limits

I read the staged diff, all nine roles, the review method, the relevant design sections, the worker prompt, and the plan's review chapter. I also read the critique, the role history and most of the review history, where part of section 8 through section 10 was truncated. I ran no gates or project checker, and made no edits. As requested, I left out how the project introduction is delivered and which specialist techniques to add.
