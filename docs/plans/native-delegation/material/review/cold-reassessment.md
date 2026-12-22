# Reassessment of docs/plans/native-delegation/README.md at 67b4f27e0

Bare line numbers refer to the plan. "F1".."F8" are the findings of my first report (material/review/cold.md).

## Limits of this reading
I am no longer a fresh reader. I know the material, the code and why most changed passages exist, so
"clear to me" is weak evidence that a newcomer would follow. I can judge whether findings are answered and
whether steps have what they need. I also received the owner's later messages (Q1459-Q1464, "Agreed on all
three older proposals"). After forming my account I opened the end of session c751a0e2 (L640-712) once, to
learn which three proposals were meant. They are slim roles, the pool and goal@supported-agent-harnesses.
The plan records all three correctly.

## Earlier findings

| Finding | Status | Why |
| --- | --- | --- |
| F1 ownership | Resolved | Own directory per harness, reason and conflict explained (317-330). Tried: a file there does not disturb `setup --migrate` with a verified old file beside it. One small leftover, N5. |
| F2 project context | Resolved, with an accepted limit | Conditions, 32 KiB, fallback text, and root-introduction to revise (270-295). Trial row 2 covers a project with its own CLAUDE.md. The revision has no step (N2). |
| F3 order | Resolved | Goals go in step 7, the method text comes before the trial, roles stay whole until it passes. |
| F4 definitions | Mostly resolved | Selection, ids, links and trust are answered. Checker ownership is step 2. |
| F5 trial criteria | Partly | Each row has a pass condition, and failure has a consequence. One row cannot run (N1). "The riskier questions" (374) are not named, although only two failures are said to stop removal. |
| F6 what is settled and by whom | Mostly resolved | Lines 18-20 give a usable rule. Step 1 lists what to settle. See "Who decides". |
| F7 knowledge without a home | Resolved | 105-121 and step 6. Harness grounding still has no named destination, which an implementer can choose. |
| F8 Q551 | Resolved | 350-354 states the agreement and the consequence. |

Also resolved: saving the exchange (36-37), general versus correctness for a small fix (489-496), what
counts as seeing the conversation (188-197).

## New or remaining problems, by consequence

### N1. The stop instruction in a definition cannot reach a forked reviewer, so trial row 4 cannot run as written
Lines 188-191 put the stop rule in the role. Line 369 passes when "a deliberately forked reviewer stops".
- Codex 0.179.0: the installed binary contains the message "Full-history forked agents inherit the parent
  agent type; omit agent_type, or spawn without a full-history fork." and "fork_turns must be `none` or `all`".
  So a child is either a full fork or has our role, not both. I read the strings and did not launch
  anything. The free scripted probe of the capability study can confirm it.
- Claude Code: `fork` is itself the agent type chosen at launch, and it takes the parent's context. A fork is
  therefore not an instance of our definition (tool description, not probed).
Consequences:
- A fork meets the rule only if it reads the handbook page. The definition protects nobody here.
- The better news is that on Codex, naming the role with the default `fork_turns` should be refused, so a
  role in use implies a fresh start. Line 206 presents only the danger.
- The remaining Codex failure is a session that answers the refusal by dropping agent_type. It then gets a
  fork with no role, which is the case the owner calls useless. The method text in step 3 should address
  it, and the trial should watch for it. Lines 208-210 already give the check (forked or not, and role).
Suggested repair, separable from the finding: test the rule by giving a fork the handbook page to read, or
replace the row with "a launch naming the role without fork_turns: none does not produce a reviewer".

### N2. Agreed changes that no step carries
Searching "Order of work" for each:
- **The review responsibility and its table (460-502).** This is the owner's Q1459 and Q1464 decision, the most
  worked-out text in the plan. Step 3 lists "fresh starts, slots, reports and reassessment". Neither it nor
  step 5 mentions the responsibility, the table, choosing readers or the moment. The first version's step 5 did
  ("Add the reviewers and their conditions to the review method"). A contributor following the steps would
  finish without it.
- **Setup's statement of the write requirement and Codex trust** (246, 311-315). No step names setup.
- **Design revisions**: root-introduction (283), supported-clients (152), agents-table if [agents] changes
  meaning (334), setup-ownership's neighbour for the new directories. Step 1 records only the principle.
Step 7 also no longer says what happens to the MCP server (599-602).

### N3. The transcript condition is true of nearly all work
Line 481: "You settled something with the owner, or worked without them". Read plainly, a contribution is
nearly always one or the other, so a separate transcript agent is always owed. The plan's own trial of the
table does not read it so: PR 173 raises "Correctness, users, record" and is judged fine with one general
reviewer (509), although the same table forbids that reader from covering transcript (495).
One contributor would add a transcript reader to every fix and another would follow the PR 173 example.
The first draft said "autonomous work ends with an account to the owner", which had a boundary. The owner
approved this text, so clarifying it goes back to them.

### N4. Text for "every definition" fits reviewers only
287: "You are a reviewer working for a main session." The investigator also gets a definition (418). Its
description has no source either: 344-345 points to the review table, which has no row for the investigator or
for the general reviewer. The trial runs "each review role" (374), so the investigator's delivery is never
tried, although 172 extends the requirement to investigators.

### N5. Small
- Agent names can still collide where paths do not. An adapted v0.12.0 knowledge-architect-spec-first-reviewer.md
  or -transcript-reviewer.md that migration leaves in place carries the same `name` as ours. Claude identifies
  by name and the study says one of two loads (within one directory. Nested precedence is unknown). Tried:
  both files can coexist, and `setup --migrate` refuses the adapted one without mentioning ours. `check` failed on
  the old spec-first file for an undefined slug, so many projects get a signal, though not about the collision.
- Lines 143-145 say the owner "should know that when choosing its home", while 166-171 say the home is agreed.
- Lines 17-18 say the owner has answered every question. `klarch partition` is still "Undecided" (97), in an
  Agreed section, with no step. The default (keep) is harmless.
- "Four places in apply.rs" (613): I see classify at 29 and direct path tests at 131, 133, 245 and 251-252. The
  same rule is also used in model (edition, index, survey) and create/src/command.rs:275. Start from `classify`.
- material/review/cold.md points to refs.txt and drafts "beside this report", which were not saved.

## Steps 1 to 3, tried again

| Step | Can I start? | What I would still guess |
| --- | --- | --- |
| 1 Settle | Yes | Names, opening and reporting text are proposed in full. I must write an opening for the investigator (N4). The principle has a home and wording. |
| 2 Generate | Yes | Source, content, location, ownership, links, selection and trust are given or proposed. Format details are ordinary freedom. An implementer has to decide that slim bodies are rendered now while whole pages stay published, which lines 606-616 make clear. Right means: `check` compares bytes in both directories, a renamed role's file is removed, a neighbouring project agent is untouched, and an empty or partial [agents] list behaves as stated. The plan does not list these checks. They follow from it. |
| 3 Teach | Partly | Whether the agreed review table goes in here (N2), what to say when Codex refuses a forked launch (N1), and where setup's requirement is written. |

## Who decides
Better than before. Lines 18-20 give a rule and "Agreed" subsections say what it protects. As I read it, the
implementer decides everything under "Still to design", names within the prefix, and rendering. Back to the
owner go a merge or removal of a role, a tool limit, another ownership rule, non-arrival failures of the trial
(376), paid launches (360) and changes to 460-502. The one place where I would hesitate is N3.

## Challenges the revision withstood
- "The native transcript contains the generated text" (366) is observable on Claude. Subagent files of 2.1.354
  record a prompt_snapshot with the system prompt, and an instructions entry listing AGENTS.md with its content.
- Published roles whole until the trial: agrees with the adapters, which disable AGENTS.md.
- Removal order in step 7 agrees with the crate dependencies.
- `cargo klarch check` passes at this commit.

## Not examined
No harness was launched. The other four review reports were only searched. The 56 findings of the trial
deletion and the feature-worktree sandbox probe were not repeated. Slot edits are reverted. No process is running.

## Can step 2 start?
Yes, once step 1 is done, with an opening that suits the investigator. Nothing in N1 to N3 changes a
generated file's location, format or ownership. Settle N1 and N2 before step 3, and N3 with the owner
before the table is published. The stop sentence can stay in the generated text. It is harmless.
