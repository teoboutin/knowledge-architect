# Losing the condition on an agent's permission to act

**Subject:** a39ecde7d, compared with v0.12.0 and 0f0fe26db

## Conclusions

1. **The risk.** An edit keeps a permission but drops its condition. The result still reads clearly, so readers gain authority nobody granted. This happened here on 2026-10-01, and reviewers rated it critical.
2. **The same condition is gone again.** The rule limited unrequested fixes to those that change "no behaviour, no decision and no test outcome". It was present at 0f0fe26db and left when 5f883f650 deleted `session.txt`. That commit message, the current handbook and the plan do not explain the removal. I consider the loss of authority unjustified until someone rules on it.
3. **The authoring method has a matching gap.** "What survives an edit?" checks for lost responsibilities, reasoning and capabilities. It does not check for a lost limit on a permission.
4. **A removal worth keeping.** Do not restore the v0.12.0 test that every statement must name an act that would differ without it.

## The historical case

| When | What happened | Source |
| --- | --- | --- |
| Before | An unrelated defect was not to be fixed silently. The agent finished, reported it and let "the owner decide". | `9630e7f14^:CLAUDE.md:358-360` |
| Ruling | The owner allowed autonomous fixes: "as long as it does passes the test you wrote, I have no problem with that level of autonomous fix". | `5ca741551:docs/plans/v0-1-extraction.md:283` |
| Edit, 23:48 | The new primer kept the full test. The root `CLAUDE.md` and the design record shortened it to "if the diff alone shows the fix right". | `9630e7f14` |
| Repair, 23:59 | Eight reviewers had read the change. The repair says the omission "widened what an agent may fix without the owner's word" and restores the bound in both places. | `5ca741551` message |

A small bug fix can look right from its diff and still change behaviour. It passes the shortened rule and fails the approved one.

**Limits.** The full rule stayed in the primer, and the repair came about ten minutes after the edit. I found no evidence that an agent acted on the short version. The message does not say which reviewer found it.

A second case has the same shape. An edit to the setup skill narrowed two design decisions and strained a goal, and "only the reviewers saw it" (`acbe96e19`). That led to the v0.12.0 rule that an edit changing what an agent is told to do is a decision.

## Who would avoid or detect it?

| Reader | v0.12.0 | 0f0fe26db | Now |
| --- | --- | --- | --- |
| **Author** | Must check goals, principles and design before the edit (agent-configuration skill, line 255). | Checks claims against goals and decisions (`configuration.txt:35`). | Must investigate, design and record before any change. `record.md:455` compares what a reader could conclude before and after. `author.md:536-560` omits permissions. |
| **Reviewer** | A relocation axis asks "was anything lost?" (review skill, line 40). Another axis judges removed statements. | Relocation and instruction reviews are named (`review.txt:13`). | The instructions role compares editions if a contribution "changes its own standard" and asks whether the change was authorised (lines 141-144). Its Authority row (line 28) misses widened permission. |
| **Adopter** | Rereads the primer and its own skills after an install. | Must never replace bundled text and raises conflicts with the owner (`configuration.txt:29`). | Rereads changed methods on upgrade (`setup.md`). The changelog entry says only "Complete refactor". |

**My prediction for today:** a reviewer given both editions would probably catch the 2026 edit. An author using only `author.md`, or a reviewer given only the new text, could miss it. The method suggests reading a shortened passage "without the original" (line 556). That exposes confusing text, but a permission missing its condition is not confusing.

### Mechanical checks do not catch it

In the disposable checkout I deleted two current limits from their sources:

- "This standing permission to integrate does not authorize publication."
- "Permission to run tools alone grants no authority over project direction."

`cargo klarch generate` removed them from Contribute, AGENTS.md and all eleven roles. `cargo klarch check` reported no findings. The tests for the methodology, testing and create crates passed. I did not run the full gates, and I have restored the files.

This supports the warning in `design@methodology@instruction-rationale`. Neither sentence has a maintenance comment beside it. I do not recommend pinning the wording in tests, for the reasons given there.

## What the current handbook lost

At 0f0fe26db, `session.txt:30` still carried the bound, along with the route for everything else: open an issue, or say what was dropped and why.

**What survives**
- Owners are involved in consequential choices.
- A separate defect found during a repair is recorded (`implement.md:247`).
- Incidental observations can be filed as issues (`record.md:505`).
- An investigation that would expand the undertaking is discussed first (`investigate.md:381-384`).

**What is missing**
- **The boundary.** Nothing says which unrequested fixes an agent may make alone. "Consequential" leaves a small behaviour change to the agent's own estimate.
- **The permission.** A cautious agent can no longer tell that a broken link may simply be fixed.
- **Visibility of small findings.** The owner had seen agents mention a small issue in one line, without fixing or recording it. The current duty covers "unresolved concerns" (`AGENTS.md:220`).

One entry example makes this worse. `AGENTS.md:163-167` describes finding a generator defect while correcting documentation. It says what to read "before editing that code", but not whether the fix belongs to the task. One reader may take it as permission, another as a reading instruction. I have not observed either.

**Earlier analyses.** I read these after forming my view.
- `material/first-contact/early-delivery.md` asks to recover the listing of side findings.
- `material/first-contact/history.md` calls the old sections obsolete, while noting that the duty to report choices survives.
- `material/implementation/history.md` §4.2 recommends recovering the question, not the table.
- None of them identifies the lost limit on authority.

**Evidence against restoring it.** The current design prefers judgement to closed rules. The owner may have meant "consequential" to replace this boundary, but I found no such ruling. I did not search the private journal or session transcripts.

## The removal worth keeping

v0.12.0 required each statement to "name the act of an agent" that would differ without it. It also admitted new behavioural instructions only on evidence from real use.

- `1fb77ccdc` reports deleting about 180 statements or clauses under that test.
- `97b133860` records deleting a lead because it "changed no act".
- An optional technique or a reason struggles to pass such a test, while a compulsory step passes easily (`design@knowledge@value-of-guidance`).

The replacement asks what knowledge, recognition or judgement a reader would lose (`author.md:55-72`). It also allows a reasoned prediction to justify offering help. These commits show that the old test drove deletions, not that the deletions harmed anyone.

The mandatory "Met outside the task" section and the separate commit for each small fix can also stay retired. One retrospective describes staging single hunks by script to satisfy the commit rule.

## Proposals

### 1. Teach authors to check permissions

Add a row to "What survives an edit?" in `crates/knowledge/methodology/src/handbook/bundle/author.md`:

| What might disappear? | How to check the replacement |
| --- | --- |
| A limit on what someone may decide | Compare both versions on a case that only the old condition excluded. Who could now act without asking? |

Follow it with this example:

> Suppose the owner lets contributors make unrequested corrections that
> change no behaviour. An editor shortens this to “fix it if the diff
> shows the correction is right”. The sentence is clear, and a small bug
> fix now qualifies. Reading the new version alone cannot reveal the
> change. If you widen or narrow a permission, find who granted it and
> settle the change with them.

This transfers to any project that delegates authority. Our own design record already teaches part of it. The table under "What can be lost when guidance moves?" (`methodological-knowledge.md:115`) includes Authority and Applicability, but `author.md` does not carry that comparison to adopters.

### 2. Extend the reviewer's Authority question

In `instructions.md:28`, add: "Could a permission lose its condition, or a limit become an absolute ban?" Ask for the earlier edition whenever an edit shortens or moves a permission.

### 3. Ask the owner to settle unrequested fixes

Suggested default, for AGENTS.md beside the generator example:

> You may correct an unrelated mistake when the fix changes no behaviour,
> decision or test result. Otherwise record it, or tell the owner why you
> left it. If the current work depends on it, treat it as part of that work.

The owner should confirm that the 2026-10-01 ruling still applies. If "consequential" was meant to replace it, record that reason in the design account.

### 4. Mark the limits that are easy to delete

Add a `%%` comment beside the two sentences I deleted in the experiment, pointing to `principle@permissions-and-authority`. Limit this to grants and reservations of authority.

### 5. Tell adopters

If the boundary stays retired, name that change in the release notes. An adopter upgrading from v0.12.0 cannot learn it from the current entry.

**Priority:** 1 and 3 matter most. Proposal 1 stands without the ruling in 3.

## Coverage and limits

- **Read in full at the current revision:** AGENTS.md, all eight methods, the instructions role, and the recovery and handbook references.
- **Read for the older editions:** the v0.12.0 agent-configuration skill and its agent-text reviewer source, and the session, configuration and review guidance at 0f0fe26db. I read other v0.12.0 passages selectively.
- **Searched only:** the other roles and references, the design record, plan material and retrospectives.
- **Not tested:** how agents behave under any edition. Statements about what readers would do are predictions from the text.
- **State:** no supplementary files, no paid work, no commits. The checkout is back at the input revision, and every command I started has finished.
