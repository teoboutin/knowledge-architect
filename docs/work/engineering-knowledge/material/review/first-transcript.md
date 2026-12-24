# Transcript review: Q929–944 and the delivered account of `01f78b862`

**Overall.** The owner's main decisions reached the tree, and I found no claim in the delivered account that the tree contradicts. The account does leave out one correction. The owner agreed to Q941–943 after being told that a hosted project need only replace integration. Work on this commit showed that was incomplete. The repair went into this repository, but adopters got little of it. One agreed safeguard for local integration was also mostly lost.

## Findings

### 1. The premise "replacing integration alone should suffice" failed, and the owner wasn't told
*Demonstrated omission from the account, with a consequence for adopters. Most important finding.*

**What the owner heard**
- Before Q941, the agent said a project could keep the default worktrees and integrate through GitHub: "That is precisely what knowledge-architect would do. Replacing integration alone should suffice."
- It also proposed leaving out any update of `main` from the remote, because that "serves little purpose under the default convention". The owner agreed.

**What was found afterwards**
- The working document's last paragraph, in `docs/plans/engineering-knowledge/first-contact.md`, records it: "A hosted merge leaves the principal checkout behind. Refresh local main here before creating a worktree and after a merge."
- `docs/design/reaching-main.md` ("How can the next task start from what landed?") adds that a rebase before final review comes "too late to inform the investigation".

**What this project received**
- The introduction in `AGENTS.md` now requires a fetch and fast-forward before creating a worktree. The local integration text refreshes `main` again after a merge.
- So this project uses the shared worktree procedure plus a necessary local precondition.
- The account says only that it "uses the shared worktree procedure and its own GitHub integration procedure". It adds that review "identified several gaps, now addressed", without naming this one.

**What adopters received**
- The replacement section of the handbook reference (bundle `authoring.md`) recommends exactly the incomplete setup: "keep linked worktrees and change integration". Its advice for hosted projects covers the current base, checks, rewritten commits, merge authority and a moving base. It never mentions where the next task starts.
- The only shipped hint is one sentence under "Upgrade deliberately" in `setup.md`: "Check what starting revision a fresh task will see after a merge on the host." A new adopter has no reason to read that section, and it gives no remedy.

**Concrete case**
1. A new project runs `klarch init`, later adopts pull requests and follows the reference's example.
2. Its first pull request merges on the host.
3. The next session runs `worktree feature <branch> --at main` and investigates code and records that lack the merged change.

**A related gap: the gates base**
- The generated gates check local `main` (`rust_project(checker, "main")` in the scaffold). This project's own gates use `origin/main` (`tools/xtask/src/gates.rs:33`).
- In the case above, `--merge-ready` can therefore accept a branch that lacks the host's latest changes.
- Setup says to adapt the base "if it differs from main", but only under adoption in an existing workspace. A hosted project whose branch is also called `main` could reasonably conclude that nothing differs.
- The replacement section doesn't mention the gates base. The owner was told at Q939 that CI projects would configure it separately.
- The example CI workflow does set its base from `origin/main`, so a project using it would catch the problem there, though late.

**Suggested repair.** Tell the owner that the premise changed. In the replacement section, state that hosted integration also needs a refreshed starting point and a matching gates base. I wouldn't add a fetch to the shared worktree default. The reasons for keeping it independent of a remote still hold.

### 2. The agreed convention for an unfinished integration is reduced to a heading
*Demonstrated loss of an agreed instruction. The failure it allows is a risk I did not reproduce.*

**What was agreed**
- Q937 settled that integration is sequential and that "a session encountering an unfinished integration should establish what is happening before proceeding with its own". The stated reason was the interval between fast-forwarding `main` and pushing it.
- The draft the owner approved at Q943 said "Take turns integrating contributions into the principal checkout."

**What shipped**
- The default has the heading "Integrate one contribution at a time". The text below it covers only a session that has already integrated.
- The parent commit's shipped introduction said "Take turns integrating changes on main". This commit removed that sentence, and no equivalent remains in the bundle.

**Concrete case**
1. Session A fast-forwards `main`, and its push fails.
2. Session B sees that `main` moved, rebases, verifies, fast-forwards and pushes.
3. B has now published A's commits while A is still diagnosing, and possibly without authority to publish A's work.

Nothing tells B to check for this state. The working document does preserve the rule: "Keep publication and cleanup in the same integration turn" and don't assume every unpublished commit is yours. Contributors following the method won't see it there.

**Suggested repair.** Restore one or two sentences in the default. No locking is needed, and the owner accepted leaving enforcement to agents.

### 3. Some shared readiness conditions were narrowed without comment
*Partly an omission, partly a design judgement. Lower consequence.*

The shared requirements proposed before Q932 included resolving consequential review findings and "outstanding decisions reserved to the owner".

- **Shipped Contribute:** it requires verification before review, coverage of the integrated result and established authority. It states neither of those two conditions.
- **This project:** its replacement keeps both, including "Wait if … a question put to them remains open".
- **Mitigation:** `AGENTS.md` separately requires independent review and owner involvement, and the review method covers judging findings.

The shorter draft shown before Q942 had already dropped the explicit wording, so the owner had a chance to notice. An adopter with standing authority to merge could still miss that an open question should hold the merge.

### 4. The teaching about replacement is thinner than what was promised
*Opportunity for improvement, apart from the gap in finding 1.*

The owner asked for "what to be careful of, the potential consequences of replacements". The agent then promised six items for each procedure, including what later instructions assume and the important consequences.

- **Delivered:** where each procedure appears, what to provide, an example, the maintenance cost, when an addition is enough and a two-contributor exercise.
- **Missing:** what the surrounding text assumes once each procedure finishes, and how the two procedures interact. Finding 1 is what that omission costs.

The account's statement that the references "explain adoption and replacement" is true but doesn't mention the reduction.

### 5. An existing issue now describes the project incorrectly
*Demonstrated stale record.*

`the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow.md`, among the methodology issues, still says "Today no installed text relies on" the merge invocation. The default integration procedure now does. This commit settles much of that issue but doesn't update it, and the account doesn't mention it. A later contributor could reopen a settled design. Branch and history preparation do remain open.

### 6. The shipped review example assumes a remote
*Pre-existing, but it now sits on the default path.*

The bundled review method's example uses `--base origin/main`. The accepted default is local `main`, possibly with no remote. The text does say to replace the base with the branch's actual one, so the consequence is small. Contribute now links to that method for final review, which makes the mismatch more visible.

## Claims in the delivered account

| Claim | Assessment |
| --- | --- |
| The two procedures are independently replaceable | Supported by the assembler and both manifests. Unknown names are refused. |
| `AGENTS.md` carries the checkout instructions and warning | Supported. The warning sits outside the replaceable fragment, as agreed. |
| Contribute covers verification, review, integration and cleanup | Supported, with the limits in findings 2 and 3. |
| All four replacement combinations passed in a scratch project | I found no supporting evidence in the commit. The added unit test exercises the default and one replacement. "Passed" doesn't say whether pages were generated and checked, or whether anyone followed the procedures. Finding 1 suggests a second hosted task was not part of it. |
| Workspace tests, Clippy, documentation and commit checks passed | Not checked. I ran no builds, and tool events are absent from the extraction. |
| Independent review found gaps, now addressed | The working document confirms at least the stale starting point. I can't tell how many others there were or how they were resolved. |

The account also doesn't remind the owner that projects merging on a host must act before upgrading. Otherwise their agents will be told to advance local `main`. The changelog and setup reference both say so clearly, so adopters are warned.

## What held up

- **Single-checkout warning:** it appears at entry, in setup and in the default procedure. It covers separate clones on the same machine, as the owner asked.
- **Local rebase:** when another session integrates first, the branch is rebased onto local `main`. The base is checked before review and again at integration.
- **Failed publication:** the default investigates before retrying, consistent with the owner's later clarification that a moved remote violates the operating assumption.
- **Authority:** the shipped text leaves it to the owner. This repository's standing permission to merge stays in its local text.
- **Declared replacement:** it is explicit, limited to two procedures and applies to each as a whole.
- **Host independence:** GitHub commands stay out of the shipped default. The CI rationale is parked in an issue, as requested.
- **Setup prerequisites (Q944):** the initial commit, ignored `target/` and missing gates under `--docs-only` are all covered.
- **Moved GitHub instructions:** the watch, merge predicate and platform check survived the move. The rule about empty commits and branch SHAs moved earlier in the guide, where authors need it.

## Knowledge at risk

- **The hosted starting-point lesson** is explained in this project's design and plan, but not where an adopter writes a replacement.
- **The condition for revisiting Q944** is missing from the record of applied decisions. The owner agreed to avoid configuring the verification command until replacing integration for that reason alone proves cumbersome. The plan still says such projects "should have a simple way to say so", which reads as an unmet requirement.
- **The caution about `gh pr merge --delete-branch`** lost its specific reason. The old text said its behaviour in a feature worktree, while the principal checkout holds `main`, was unmeasured. The new text says only to keep cleanup separate.

## Coverage and limits

I read the whole extraction in order. I then compared it with the commit's changes, the shipped sources, this project's assembled method, setup, scaffold, designs, plan and related issues at that revision. I saw the working document's explanation of the stale checkout during this comparison, so finding 1 is not an unaided discovery.

I reproduced none of the Git scenarios. The extraction contains no progress messages or tool events, so the owner may have heard about the stale starting point in a message I can't see. Checking the progress messages between 02:24 and 02:31 would settle that. The original review report and the scratch-project output would settle the two unsupported claims in the table.
