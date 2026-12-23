# Foundations review of docs/plans/native-delegation/README.md at d2f24a6da

Line numbers are in the slot's files. "Plan" is docs/plans/native-delegation/README.md.
"ARCH" is `git show 9f2fed3d1:.knowledge-architect/history/engineering-knowledge/README.md`.

## Starting point

- Role read whole with the file reader. My first attempt printed it with `cat` beside CONDITIONS.md and lost
  about 15,000 characters from the middle: a live instance of the owner's Q1451 concern.
- I could not see the implementer's replies, reasoning or tool calls at the start. The harness had copied in the
  owner's messages, including "I would remove that goal". So the expected answer was known to me before I read
  the goals. My view of what the goals commit to comes from their text, read before the plan. It was not blind to the ruling.

## What each goal commits to (derived before reading the plan)

`former goal independent-agent-delegation` (docs/goals.md:198-204)
1. The main agent stays available to the owner and free for other work.
2. Independent agents work concurrently.
3. An exchange continues without repeating the investigation.
4. Quality comparable to the harness's own delegation.
It does not say who supplies delegation. Native delegation can satisfy it. Its title is "Preserve the practical
benefits of native agent delegation".

`former goal compose-agent-and-mechanical-operations` (docs/goals.md:206-212)
Our developers can combine agent judgement, project knowledge and mechanical steps in a program, reusable across
harnesses. Only this one requires software of ours.

## Findings

### 1. The plan's reason for removing the delegation goal is wrong, and hides what goes with it (defect in the plan)
Plan:96-98: "We stop providing delegation, so a promise about its quality has nothing left to govern. What mattered in
it becomes the principle below."
- The goal governs outcomes, and our methods still shape them: what review.md says about resuming a reader (:291),
  whether the main session waits, how many readers run. The capability study shows live cases: `codex exec` ends when the root
  answers even with a child running; both harnesses can continue a finished agent (harness-capabilities.md section 4).
- The principle covers none of availability, concurrency or continuation. It covers reviewers' starting context, which the goal
  mentions only as "investigate independently".
- The owner had called resumption a "first class capability", parallel workers "very important" and operating quality
  "equally important" (ARCH L38706), then agreed to Q198-Q201. Q1452 described the goal to them only as "delegation as
  good as the harnesses' own, which we would no longer provide". Neither that question nor the plan named the other outcomes.
The removal itself is an explicit ruling and is not in doubt. Whether the owner knew these outcomes went too is not established.
What remains without the goal: goal@extensive-agent-assistance covers substantial delegation; goal@lifetime-economy and
principle@lifetime-cost-of-work cover avoiding repeated investigation. Staying available to the owner and concurrency have no
explicit home. So removal is defensible, but the plan should say this and the owner should confirm it once.
Test case: someone rewrites review.md:291 and drops continuation because Codex and Claude differ. Today the goal objects.
Afterwards only a cost argument does.

### 2. Independent agents then disappear from the goals (for the owner to weigh)
Search of docs/goals.md for independen/scrutin/review: every mention of independent agents or findings is in the two goals
being removed (:200, :203, :209). `branch-work-shaped-for-review` concerns people. Independent review survives as an
essential responsibility in the methods and in design, both revisable without the owner.
A principle is revised "through ordinary design authority" (references/foundations.md:93); a goal needs the owner's ruling. That page (:274-277) asks that
the owner rule on that change of who may revise. The owner chose "design principle" explicitly at Q1452, but the
question did not state this consequence, and they call the matter "very important to me" and want it for every review (Q1450).
Ask: may a later session weaken this on its own argument? If not, it needs an owner reservation or a goal. If yes, the principle is right.

### 3. The statement misses its own main case: "implementer" (defect in the wording)
Plan:110-111. For a plan, a design or a goal change there may be no implementer. A reviewer forked from the design conversation
satisfies "without the implementer's conversation" literally, and the stop test at Plan:134 does not fire. This review is such a case:
nothing has been implemented. The owner's own words were "a review from a fork of a conversation is mostly useless".
The conditions given to today's reviewers already say it better: "the conversation of the session that wrote this work".
The same applies when a designer dispatches an implementer and then a fork of itself as reviewer.

### 4. It is a guarantee about one mechanism, not yet a principle (defect in kind, repairable)
references/foundations.md:110-114 asks a principle to say when to act, how and why, and to survive a second use and a counterexample.
The draft states a property of dispatch. Three things are joined:

| Part | What it is | Better home |
| --- | --- | --- |
| Judge the result before being shaped by its author's reasoning | A real principle. It also decides what a brief may contain, who reassesses a disputed repair, whether to use a continued or fresh reader, and what a new harness must offer | The principle |
| The agent has its whole role | A delivery requirement. It applies equally to investigators, since the argument at Plan:119 and the owner's Q1451 reason concern any worker | Design of generated definitions |
| On every supported harness | A support commitment. principle@consider-portability says to set support commitments in design so a preference creates no implicit promise. goal@supported-agent-harnesses already asks to preserve essential capabilities across harnesses | design@knowledge-architect@supported-clients |

The owner asked for this content as a principle, so splitting it needs their agreement. The minimum is to lead with the reasoning and
state the limits in the declaration: transcript reviewer, a reviewer continued on a repair, investigators, reviews briefed without a published role
(allowed by design@orchestration@review-scope), owner's messages.

### 5. "Stop" contradicts guidance the same roles carry (defect in the plan)
design@methodology@independent-judgement already owns this question (independent-scrutiny.md:234 on). It says that if exposure matters,
"have the reviewer explain the limit". The shared text in every review role says that if a separate explanation supplied a premise,
"say how that limits your assessment. You can still examine the premise". Plan:134 adds "stops and says so" to those same roles. Plan:139 cites
the subject only for keeping access to transcripts and does not mention the conflict.
A reader who sees part of the author's reasoning, for example quoted in a brief, gets two instructions.
Say which case stops (the authoring conversation is in context at the start) and which continues with a stated limit (anything else).
Declare the principle inside that subject. A separate one would leave two accounts of the same question. The plan names no home.

### 6. Can it be delivered? Not yet shown, and Codex depends on each dispatcher
- Claude Code: yes for a named agent, as far as the material shows. Copying the owner's messages is undocumented.
- Codex: the default is the whole parent conversation, a definition cannot change it, and 52 of 144 local native children were forks.
  The tool text discourages passing an agent type unless asked, and no local session has used a custom agent.
  An untrusted project gets no custom agent at all.
- The stop instruction relies on the compromised reader noticing. It is a second line, not a guarantee.
- Useful and absent from the plan: Codex rollouts record `forked_from_id` and `agent_role` on their first line (harness-capabilities.md section 5).
  A caller or transcript reviewer can check the start mechanically afterwards. Add it to the trial and perhaps the transcript tools.
- "Complete role" weakens with slimming. About 16 KB moves out of the guaranteed text into AGENTS.md. Codex cuts that at 32 KiB
  (ours is 23,922 bytes; an adopter's grows with its project map). The study documents Claude reading AGENTS.md only when no CLAUDE.md is in or above the directory, and its own probe
  sessions did not receive it. An adopter with a CLAUDE.md that does not import it could lose the shared context silently. I did not test this.
- Claude uses the start directory's edition, so a branch that changes a role can be reviewed with a complete but wrong one. The plan lists this as open.
State the principle as what we aim for and record the gap until the trial succeeds.

### 7. Order of work contradicts itself (defect in the plan)
Plan:16 "Nothing is removed before that trial succeeds." Plan:383-385 removes both goals in step 1; the trial is step 3 and can send
work "back to the design". For that period the manager exists without a goal and the principle is recorded without a route that delivers it.
Say either that the goals go regardless of the trial, which matches the owner's reasons, or move their removal.

I removed the two entries in my slot and ran `cargo klarch check`: 6 findings, in orchestration-ownership.md:14-15,
docs/plans/engineering-knowledge/investigation.md:1223-1224 and this plan:93, 96. Restored afterwards. The plan does not mention these.
The issue asks exactly the question now being settled, so resolve it in the same commit.

### 8. Other foundations rest on what leaves, and the plan does not list them (omission)
- assumption@main-session-coordination: "The journal can start with this session", "journal discovery".
- assumption@cooperative-participants: its declared application design@orchestration@review-scope goes with the crate. That subject also
  holds the reason for using the role at the reviewed revision, which the replacement still needs.
- principle@managed-resource-lifetime: reuse requires evidence that the previous user stopped. Plan:61 drops process-tied leases with no replacement
  while keeping the pool. The principle still holds, but the main session now has to supply that evidence. State it in the review method.
- principle@consider-portability: example of Linux worker supervision.
- The kept transcript and worktree-pool components rely on `grounding@harnesses@claude-worktree-transcript` and `claude-worktree-entry`,
  which sit in a crate marked for removal. Move them.
The inventory names only managed-resource-lifetime among these principles and assumptions.

### 9. Remaining goals already demand something the plan leaves optional (risk)
goal@usable-development-methods: owners can "examine the instructions that apply to a particular activity or assignment".
The manager kept the delivered prompt. Codex encrypts native briefs. Plan:362-364 calls saving the brief "a possible answer".
This goal, and goal@visibility-of-delegated-decisions more loosely, support making it a requirement on Codex.

goal@supported-agent-harnesses says several harnesses "in combination". design@knowledge-architect@supported-clients reads this partly as one main session
using another harness for workers. The owner barely needs that (Q1448), so the plan can leave it to external tools. Revise that sentence
as well as the one about installed agents, and confirm that "in combination" now means sessions of different harnesses on one project.

## Challenges the proposal withstood

- Removal of the composition goal: explicit, with reasons (session L270). The part still wanted, tools that select and combine project
  knowledge, is in goal@discover-and-use-project-knowledge, and supports transcripts, partitions and record queries.
- No design subject cites either goal, so no recorded argument loses a declared ground.
- No remaining goal requires a manager or forbids generated definitions. "Allowing each harness to use its particular strengths" supports them.
- The introduction, group introductions and AGENTS.md opening promise no orchestration and need no edit.
- The two arguments for the principle are sound for a cold judgement. "The defect is then invisible" overstates: it becomes easier to miss.
- Accepting the owner's messages matches what they said ("not that bad tbh"), and the plan keeps the caveat about agreements.

## Questions for the owner
1. The delegation goal also covers the main agent staying available, concurrent work and continuing an exchange. Do these go too,
   as good practice in the methods, or do you want a short goal for them? I would let them go: nothing here needs a goal to keep them in the methods.
2. May later sessions revise the rule about reviewers through ordinary design, as a principle allows, or is it reserved to you?
3. Does it cover every review of a plan, design or record, whoever wrote it? The wording should then name the authoring conversation.

## Not examined
Harness behaviour beyond the saved study (no probe or paid run). The full ARCH discussion, beyond L38706 and Q198-Q201 and a search for Q227.
The other material reports beyond history, usage, capabilities and inventory sections 4-7. Code.
