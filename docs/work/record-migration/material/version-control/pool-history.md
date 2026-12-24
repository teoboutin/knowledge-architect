# How the worktree pool came to its shape, and which problems were real

Read at 6e6121841 on 24 December 2026, pool slot 2. The first stage (loss, release, leases without
timeout, pruning, scratch retention) is not redone. One of its attributions is corrected in section 1.

**Grades.** *Happened*: an incident with a place to read it. *Asked*: the owner's words, read with the
question. *Agreed*: the owner accepted an agent's proposal, often several in one message. No reason of his own unless given.
*Measured*: tried on purpose. *Feared*: argued or constructed by an agent, no incident found.

**References.** `session Lnnn` is for `cargo klarch transcript show SESSION --from-line nnn`. Add `--all-projects`
for `98cff759` (thaum), `e9a98dbf` and `04ad352c` (a second clone, since deleted). `codex` is
`codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42`. "Retro" is a file in ~/Documents/retrospectives.

**Two transcripts the first stage reported missing are on this machine.** The feature worktree discussion is
`e9a98dbf`, complete with the implementation and the reversal that followed. The ruling on `reword` is `04ad352c` L6139.

## The account in short

Real problems, in the order they appeared:

1. Every reviewer built cold. Ten reviewers a branch, in a project where a build is heavy.
2. Those builds filled a RAM-backed disk (6 and 7 November) and exhausted memory (16 November).
3. The dispatching session made and removed the checkouts by shell loop, and nobody knew afterwards whose scratch was whose.
4. Several sessions wanted to work from one checkout and still share the warm slots.
5. The place chosen first, under `.git`, stopped agents from working: once in Claude Code (6 December), once in
   Codex (15 December), and once because a trial project cannot live there (14 December).
6. A new package in scratch joined the main checkout's Cargo workspace (7 December).

Much of the rest is caution about cases nobody met. The largest block is coexistence with binaries of the older
layout. The owner has since said that such conflicts belong in changelogs (section 3).

Three facts about use that no document states:

- **No slot has ever been made at the new location** in this clone. All 20 slots here are still under
  `.git/klarch/worktrees/`, because a take prefers existing ones. The other user, thaum, is on 0.12.0, which knows only the old place. The reason for the move is unmet here for slots.
- **Kinds are almost unused**: 28 of 837 agent entries here, 3 of them a probe. I found no mention of kinds in the handbook today.
- **The owner agreed on 19 December to drop the division of build jobs** (codex L41243). It was agreed for the
  worker manager, which is gone. The pool still prints the count, and no handbook page tells anyone to use it.

## 1. Why are slots kept between uses, with their builds?

**Happened. Asked by the owner.**

- 2 December, thaum. The owner asks whether reviewers' worktrees build from scratch, "are some build directories shared
  to reuse already built things ? at least external dependencies can be reused this way" (98cff759 L1281). Then whether
  Cargo has a user-level shared store of dependencies (L1433). Then he proposes the pool: "keeping permanent worktrees
  ready for spawning reviewers there, named after each reviewer, and numbered for mutli reviews like adversarial, instead
  of temporary throwable worktrees", in something the project ships and "which would not rely on user config" (L1686).
- 5 December, on persistence: "The disk space of persistence is needed in any case (even if only temporarily) so no cost is actually added
  by persistence. And it gains on build times. This is probably more significant for larger projects too" (5cd482cf L204).
- Same day, a second reason that is easily lost: it "saves on the amount of actions and choices the orchestrating session has to do" (L722).
- 6 December: without the pool a branch cost "many cold builds per branch (usually 10 to 15)" (e9a98dbf L143).
- 22 December: "building a project takes cpu time, but it also takes vast amount of ram, and that is a resource harder to acquire" (codex L101185).
  He asked for these arguments to be recorded (L101197).
- 18 December, when an agent told a reviewer to skip builds in its slot: "you've wildly misunderstood the intended usage of slots. They are
  meant to allow local builds, and the slots are permanent with a lock release mechanism so that this local build can be reused.
  There should never be a need for explicit allowing of a local build" (codex L37910). The best single statement of the purpose.

Incidents (removed issue, `git show 7f12ce8eb^:docs/open-issues/the-review-s-worktrees-and-scratch-directories-are-made-by-hand.md`):

| Date | What | Condition to keep |
| --- | --- | --- |
| 6 Nov | Twelve reviewers under /tmp met "Disk quota exceeded". Two mutations read as caught because of it. | Leftovers of our own test helpers were a second cause |
| 7 Nov | Eleven reviewers, 0.7 to 2.3 GB each, filled a shared tmpfs. Three had build failures. | |
| 16 Nov | Eleven parallel builds, out of memory, restart. All eleven stopped. | The owner's other processes were running. At `CARGO_BUILD_JOBS=3`, with those stopped, all finished. Two things changed at once |
| 25 Nov | 32 GB of builds left in one session's scratch | |
| 7 Dec | In a small cloud machine, ten slots each building the checker "did not fit the machine's memory" (Retro planning-split, W2) | After the pool existed. The pool does not remove the cost of the first builds |

**Measured once.** Retaking a slot at a commit that changes one file of `check` recompiled 3 crates, against 61 cold
(commit 29859ff6d, 4c2ca87f L1998). Trust the crate counts. The 0.33 s printed with them seems too short for three crates and
nobody questioned it. Nobody has measured reuse across an ordinary week.

**Correction to the first stage: who wrote the proposal.** The text the owner pasted at 5cd482cf L13 is mostly an agent's, from
98cff759 L1919 ("My first take on the shape"). I compared the two. The agent wrote the lock "so that two sessions don't take the same one", the check
that a slot "holds no change", the deletion of untracked files, the `cargo clean` argument, "Giving it back would leave the slot as it is" and the commands.
The owner added a preference for `.klarch/worktrees/`, a checker rule that it is ignored, "automatic task" beside "command" for pruning,
and the last line: "This proposal might hold for every subagent that needs to work in the project with a worktree actually, not just reviewers".
He endorsed the rest by bringing it. It is no sign that he had met those problems. loss-history.md cites L13 as "Asked" for the lock, the change check
and `cargo clean`. Those are *agreed*.

**Alternatives really looked at**

| Alternative | What came of it |
| --- | --- |
| One target directory for all (the owner's question, 98cff759 L1433) | Not tried. One build lock, so reviewers wait on each other. Crates tied to their checkout rebuild at each switch |
| sccache | Tried on 2 December. A fresh worktree with `CARGO_TARGET_DIR` set per worktree got 0 hits and 82 misses. Unset, 62 hits and 20 misses, all of them thaum's own crates (L1919). Needs user configuration, which the owner did not want to rely on. The wrapper line in his Cargo config is commented out today. I found no record of why |
| Fresh worktree each time | The previous practice. See above |

**Missing from the record**: the sccache measurement, and above all its cause. Exporting `CARGO_TARGET_DIR` changes the cache key of every crate. In a slot the
path is stable, so the cost is one miss per slot. The agent did not raise this when the owner proposed dropping the variable three days later (section 6).

## 2. What are slots named after, and what is a kind?

- **Names of reviewers were the owner's wish** (98cff759 L1686), and he gave the reason later: "you know who's scratch dir it is, and
  no risk of overlap [...]. Not sure it is enough to defeat the currently chosen shape though" (5cd482cf L722). *Asked.*
- The agent argued for numbers: two sessions would compete for `adversarial-1`, and each name would keep its own build. Then it answered the wish by
  naming the *scratch directory* after the agent (L727). *Agreed* in the final table (L737). This is a real design exchange and worth telling whole.
- **Kinds exist because** the owner objected that "adversarial reviewers will build the whole project, while others might need only the checker.
  Maybe a separation into whole builds vs partial builds would do" (L204). The agent offered a preference in place of two classes. "slot-naming agreed on --kind" (L537).
- **Use.** 28 of 837 entries here (`review` 9, `build` 9, `full` 6, `ac1-probe` 3, `adversarial` 1), 15 of 192 in thaum. No current slot has a kind.
  A repair followed on the day it was built, because an entry without a kind could take the slot a later one preferred (5e08c6ca4).
- **What the disk shows today**: 20 slots, 163 GB, of which slots 9 to 11 hold 51 GB and slots 18 and 19 hold none. In thaum 23 slots, 124 GB.
  So builds do differ by a factor of a hundred, and a take without a kind picks the lowest number whatever its build. The need was real. The answer is not used.
  Whether that matters is a question for the owner: remove the kind, or let the tool choose.

**Growth.** The pool grows to the peak number held at once, 20 here. The median lease lasted about 5 minutes (381 takes). Nobody chose to limit growth, and nobody discussed it.
Creating slot numbers and take ids exclusively answers a race imagined in the premortem (P3, L727). *Feared*, cheap, and there is a test of it.

## 3. Why does the pool live where it does?

A sequence of real corrections. The current text gives the end of it without the incidents.

| Date | What | Kind |
| --- | --- | --- |
| 2 Dec | Owner: "under the target/ directory for example, or another gitignored path" (98cff759 L1686). Agent: `cargo clean` would delete it | Proposed |
| 5 Dec | Owner prefers `.klarch/worktrees/` with an ignore rule. Agent proposes `.git/klarch/`, to save the rule. Owner asks if there is "no quirk or issues that could arise due to writing things into .git ? If it has no unforeseen consequences, I agree on this" (5cd482cf L204). A probe finds none in Claude Code | Agreed, on a condition |
| 6 Dec | A session that used Claude's `EnterWorktree` found its reviewers refused at every path under `.git/` (e9a98dbf L6961). First branch after the merge | **Happened** |
| 6 Dec | Owner would move "the full worktree pool under .claude/worktrees if that can solve the issue" (L7357), then: "Now I favor dropping the EnterWorktree and if we pick that I'd withdraw the move" (L7444) | Asked |
| 14 Dec | A reviewer could not make a trial project in scratch, since `klarch init` refuses a path in a Git directory (issue a-take-s-scratch-directory-cannot-hold-a-project, `git show 4e35caffa^:`) | **Happened** |
| 15 Dec | Owner: "I have to approve all of your commands since the begining of this session" (codex L540). The agent traced part of it to `.git` being protected by Codex's sandbox | **Happened** |
| 15 Dec | Owner: "I agree this location is poorly chosen. It was partially chosen because it avoided requiring a specific gitignored path." And a pool in an ignored directory of the principal checkout could be shared just as well (L562). The ignore rule is "a relatively cheap cost" (L644) | Asked |
| 17 Dec | Moved to `.knowledge-architect/worktrees/`. Leases and records stay under `.git/klarch/` (b8cb78a59) | Built |

**One pool per clone.** *Asked*, as a need: a session in a feature worktree must take from the shared pool, otherwise "this whole reviewer slot thing no longer
serves any purpose" (e9a98dbf L143). It already worked through Git's common directory, which was measured (L209). He asked to record that dependency
(L219). It now rests on finding the principal checkout.

**The 5 December condition failed.** "No unforeseen consequences" was false within a day. The rejected `.klarch/worktrees/` with an ignore rule was the owner's preference and is
essentially what we have now. A good example for the record: a probe answered "can an agent write there today", and the location failed on other harness states.

**Costs that remain, all met**: Cargo reads the principal checkout's configuration (measured, and accepted by the owner in e9a98dbf L2778, D5);
the harness may list a project's skills once per slot (happened 5, 6 and 14 December, the last in thaum, Retro thaum-audit-session W5). The move did not change either.

### Coexistence with the old layout

*Feared.* Every new name is also reserved with a file at its old place, because an older binary might allocate the same one. A second marker sits in each slot's Git directory.
Legacy slots, features and scratch are looked up in parallel. This came from the plan and two reviewers on 17 December. No collision between versions was ever observed.
It has had costs: a Windows failure on main (eede2c504, the reservation file over an old directory), a repair of 23 December that still had to work through
it, and long passages in three design subjects. 72 of the 932 lines of pool.rs name it.

What the owner has said since, in general terms:

- "agents tend to really excessively focus on preserving backward compatibility at all costs" (codex L69071, 20 December, on migration tools).
- Agents "bloat code to add retrocompat that we never promised" (L75318, 21 December, on an example for the handbook).
- "Everything that is related to a potential conflict with what we shipped in v0.12 should not be handled by code or instructions in shipped methods
  and roles, instead it should be reached in changelogs" (c751a0e2 L782, 23 December). The question before it was about old reviewer definitions, so its application to the pool is my reading.
- Against: "we can say that we do not engage in changes that break compat with persisted state on a machine with multiple sessions working on separate
  features" (codex L43792, 19 December). That is a rule for our own development, and he calls such state not worth preserving "at all costs".

The old layout did ship, in 0.12.0 (14 December). **A question for the owner**: may 0.13 ask users to release and prune their slots with the old version, and drop the coexistence?
Here and in thaum that would also free up to 287 GB and move the slots at last, at the price of one cold build for each new slot. Old scratch directories hold reports, so `prune` stays his decision.

**No format version.** An agent decided it, as thread pool-version-skew, on "the pool already skips unreadable state". The owner never commented on it. *Nobody weighed it* beyond the agent.

## 4. What does a take do and check?

The reset itself belongs to the first stage. What remains:

| Behaviour | Where it comes from |
| --- | --- |
| Everything ignored goes, except the assigned target | *Agreed* 18 December (q147, codex L34506), from an agent's trial. No contaminated investigation was reported. It replaced the first rule, which kept all ignored files |
| Refuse if the project does not ignore `target/` | *Feared.* 5cd482cf L504: a target ignored only by a global file would be wiped. No one met it. The original reason went when the clean began to name the target itself. The reason given now is an agent's |
| Refuse `GIT_INDEX_FILE` | *Agreed*, default (4c2ca87f L2003). From a record search. No case |
| Checks for links, unfinished operations, sparse checkout, per-worktree configuration, second identity check after the checkout | *Feared*, reviewers of 17 and 18 December |
| A failing `post-checkout` hook | *Measured* with a hook made for it. Git LFS is named only as an example. Two repairs (1a88eac7c, then 1e0271968) |
| One odd slot must not stop the pool | *Measured* 23 December by an investigator (loss-today.md, D2). The defect was real, since an agent need only run `git switch`. I found no session that met it |
| Works with Git 2.43 | **Happened.** A take failed outright in a cloud session on 7 December (Retro planning-split, W2). Ten worktrees were made by hand. *Asked*: "we need at least 2.43.0 support, because ubuntu 24 comes with it. Earlier is not vital" (4e3e57ce L725) |

**Chain of repairs to one guard.** a6ad71396, 49f617e67, 2517fcb44 on 5 December, 1e0271968 and 6d519f5be on 17 December, then removed on 18 December (3051ed523).
The owner had said on 6 December, about the history commands, that "the worktrees of the pool are nearly never expected to be holding valuable content" (04ad352c L4606). Twelve days
and two more rounds of guards followed. The remark was recorded for `history` and not applied to the pool.

## 5. Build job counts

- **Happened**: the 16 November memory exhaustion. *Agreed* "though tbh this is mostly solved by permanent worktrees" (5cd482cf L204).
- He questioned threads against physical cores and declined a measurement: "we can trust the default behavior of cargo I think on this" (4c2ca87f L2111, L2130). So logical CPUs were never weighed by measurement.
- **Superseded in another place.** 19 December: "I think the slot pool would work better if we were to build each taken slot sequentially before starting the workers. That would
  avoid the need for distribution of resources for builds, and less worry about when such builds happen" (codex L41208). Asked "Would you agree to dropping automatic build-job distribution under this design",
  he answered "yes, occasional builds would be less costly in any case" (Q318, L41243). Which preparation to run is the dispatcher's to choose (Q317). Recorded in docs/working-design.md (2f24b116b), then lost with the worker manager.
- **Use.** Briefs passed the count to agents from 5 to 15 December, hundreds of times. After the handbook replaced the skills, almost never. Agents still set `CARGO_BUILD_JOBS` by hand.
- The memory exhaustions of 21 and 23 December did not come from builds of several takes.

The open issue on counting every lease asks how to refine a number the owner agreed to drop. Bring him that before refining it.

## 6. What does a take print?

*Agreed* as defaults D1 to D6, "agreed on the d1-d6 defaults" (5cd482cf L1498). No reason of his. Nobody weighed the take id, the JSON shape, the fields of `list` or the 24 hours beyond an agent's sentence.

- **Target path.** The owner proposed dropping the `CARGO_TARGET_DIR` sentence, and took a shared target for "an environmental defect of the user". The agent kept it for users with a
  shared target set at user level: in a project whose builds are not tied to their checkout, one checkout could run another's build. "agreed to keep" (L302). *Feared* for others. The cost for compiler caches (section 1) was not told to him.
- **Copy mistakes.** **Happened**: a text substitution corrupted `CARGO_TARGET_DIR` in seven assignments (`grounding@methodology@assignment-mistakes`). The review method now says to copy the paths `take` printed.
- **`--json`** was for saved Claude workflows, which cannot run commands. I find none in the tree today. 23 of about 700 takes in tool calls used it.
- **Warnings once.** **Happened**, twice on 6 December: 24 and 21 lines for three facts. Fixed (51a46b3a3).
- **Warnings on stderr**: agent's default. No event.
- **Old lease warning.** Imagined in the premortem (P2, leases piling up). One lease was forgotten in 383 takes, for 27.8 hours, and freed on the owner's word. A small need, truly met once.

## 7. The `Cargo.toml` in each scratch directory

**Happened**, 7 December. Two reviewers ran `cargo new` in scratch and changed the principal checkout's `Cargo.toml` and `Cargo.lock`. The risk had been written down on 5 December and closed with the issue on slots' configuration.
Nobody saw the change until a later pull refused, because the review looked at the feature worktree only.

- The owner proposed one empty `[workspace]` file at the scratch root (137579f3 L1666). Measured, it broke every build once a take listed in it was pruned. One file per agent replaced it.
- He stopped the work to ask whether builds would now go to scratch: "The point of this pool is that these worktree have a permanent target dir and the whole dependencies do not get rebuilt at every review" (L2047). Then: "it is the right fix I think" (L2075).
- `resolver = "2"` came from a reviewer. *Measured*, no one met the difference.
- **Git has the same problem and no such file.** See the open issue on Git in scratch. The two incidents have one cause: scratch lies inside another project.

## 8. Feature worktrees

**The problem, missing from the record.** *Asked* on 6 December: "multiple sessions working in parallel from a single checkout directory, and still share the premanent worktrees that reviewers
can use" (e9a98dbf L7). Two or three sessions usually, five at most. "I've been using multiple checkouts but that is not very convenient. I want to be able to use `claude rc` and spawn multiple sessions from
one checkout" (L143). He modelled it on a script of his in endless-engrenage. Mandatory for every project: "One advantage of no optin is that this simplifies how we write instructions".

| Choice | What happened |
| --- | --- |
| A command or two Git commands? | The agent recommended text alone and he agreed: "it does not look like this needs much of a command at all" (L219). It became a command through the hook: "I agree on (a), take this task in" (L444). The hook was dropped, and the command stayed as default D3. The reason that holds is the agent's: one home for the location. The move of 17 December proved it useful |
| Hook input | Built only as a trial. The owner: "it serves no intended use case" (L759), since he would "probably not use its automatic worktree feature" (L444) |
| Enter with `EnterWorktree` | Shipped on 6 December from a `cd` that seemed to revert and a sentence of documentation. Reversed the same night after the refusals of section 3. The owner: "It all looks like made up arguments on facts that do not bear on how we intended this feature to be used" (L7415). The `cd` had not reverted. Commands sent in the same message had started before it (L7917) |
| Own cold build | "The single cold build per branch is nothing" (L143). He suggested linking to a slot "if there is a shape that is convenient", then reserving one, and set it aside as "too much machinery" (L219) |
| Seeding from a slot | *Not tried.* Argued from the checkout tie and from 5 to 6 GB copies |
| No removal command | The owner's argument: the session's judgement and one instruction are easier and more reliable (L143) |
| Transcripts | After a `cd` the harness records the wrong branch, so `--branch` also matches the directory. *Measured* the same night (L7741) |
| `+` for `/`, refusal of `@`, exclusive create, undo after a failure | *Feared*, from the scout and reviewers. Shared names remain an open issue, constructed |

**What use showed.** Works, with no complaint from the owner about the command. Two frictions:

- `feature` starts at the HEAD of the directory it runs in. Run from another feature worktree, the new branch started there, and had to be reset (**happened**, Retro thaum-game-fuzzer-design). The default was chosen for consistency with `take`, from a scout's remark.
- Agents that must commit have no place. On 7 December a session made 13 worktrees on branches by hand for implementers. They ended with 91 GB, and the harness reset its directory four times (**happened**, Retro structured-findings, W3).
  It proposed `take --branch`. No decision found, in the record or with the owner.

## 9. Dependence on `git` alone, and a crate of its own

An agent's proposal, "pool-component agreed" (5cd482cf L537). The owner chose the names (L578). The argument was one of building little for the tests, and saving one copied function. The copied writer is still there, src/output.rs. No problem was ever attached. **Nobody weighed it** as a constraint on future changes. It describes what the crate needs.
The grouping under `version-control` was the owner's idea (codex L75076, c751a0e2 L5751).

## 10. What the current subjects claim that I could not support

Read after the account above.

| Subject | Finding |
| --- | --- |
| `slot-persistence` | Sound. Lacks the saved actions, the sccache trial, and the 18 December statement that local builds are the purpose |
| `pool-location` | Gives the Codex case as "a harness can require permission". It happened. Omits the two other incidents and that the owner called the first place poorly chosen. "The owner accepted the ignore rule" understates it: he had preferred one from the start. Half the text is coexistence, which no incident supports |
| `slot-naming` | The rival it defeats is the owner's own proposal, and the text does not say so. Its reason was knowing whose scratch it is |
| `kind-is-a-preference` | The reason for having kinds at all is missing. "Loses on two facts" are an agent's arguments, never tried |
| `clean-under-the-pin` | Long, and no incident. One reason is stated to be gone, and others were added after the fact |
| `take-resets-slot` | "One agent that switched its slot to a branch once stopped every verb for everyone": the source is an investigator's trial, not a session. The commit 6f7516e34 reads the same way |
| `build-jobs-bound` | Does not know of Q316 to Q318 |
| `take-output`, `warnings-on-stderr` | Rivals are invented for the form. The reader the JSON was made for no longer exists |
| `pool-depends-on-git-alone` | See section 9 |
| `feature-worktrees-under-the-common-directory` | The identifier names the old place. "Interfered with access to the shared pool in a historical trial": it was a real branch whose reviewers were refused. Does not say why sessions need a worktree |
| `feature-worktree-verb` | "The owner requested this capability." He asked for the procedure, first agreed that no command was needed, and accepted one later. `pool-component` at the root repeats it. The passage on plain Git losing nothing is already listed as wrong in the plan |
| `feature-worktree-takes-no-hook-input` | "could want to use that spawn mode later": he said it to keep an instruction on renaming the branch (L444), before dropping the hook as serving no use |
| `pool-holds-no-format-version` | No request or event. Much of it answers its own earlier versions |
| `scratch-in-command` | Its rival `--scratch <root>` was real but brief. The owner replaced it: "make it simpler by putting the scratch dir beside the worktree [...] it makes finding it later easier" (5cd482cf L204). The text gives the reason without him |

**What the record led me to**: the refusal of `@` with its Git measurement, the late registry read (a prune that would delete an active take's scratch, constructed on 17 December), the Windows reason for the denied file, and the
`--add-dir` measurement. None changes the account.

## 11. Knowledge worth restoring, by where a reader would look

1. **Purpose**: a slot is a place to build freely, and the build is the thing kept. The owner's sentence of 18 December.
2. **Why numbers, with named scratch**: the exchange of section 2. It shows a wish met in another way.
3. **Why not under `.git`**: three incidents, and a probe that could not have shown them.
4. **Memory**: prepare slots one after the other, then start the agents. Agreed on 19 December, written nowhere a dispatcher reads today.
5. **`CARGO_TARGET_DIR` defeats sccache**: 0 against 62 hits.
6. **Why feature worktrees**: several sessions, one checkout, shared slots.
7. **Agents that must commit**: an unmet need, with 91 GB and 13 branches as its evidence. Worth an issue.
8. **A trial project in scratch**: the enclosing project catches Cargo, Git and our own commands alike. Three subjects and issues describe one cause.

## 12. Tests, briefly

I ran none. Backed by an incident: `a_take_of_several_agents_warns_once_on_a_skipped_slot`, `a_package_made_in_a_scratch_directory_leaves_the_main_workspace_unchanged`, the takes under Git 2.43.
Only the coexistence argument stands behind most of src/pool/placement.rs, such as `legacy_feature_keeps_its_identity`. Decide these with section 3, not one by one. The job tests pin a division the owner agreed to drop.

## 13. What I examined, and what I could not establish

- **Examined**: 5cd482cf and 4c2ca87f, all their conversation lines. The rest were read in part: most of e9a98dbf (little of its implementation), the passages on worktrees or pools in 98cff759, 04ad352c, 137579f3,
  1da400a0, 4e3e57ce, codex and c751a0e2, found by keyword in the owner's lines across projects. The two pool plans, of which I read the start of one and the headings of the other. The messages of about 20 commits, some cut short, and 7 removed issues. Retrospectives from 2 December on, by keyword.
- **Counts** come from the take records under `.git/klarch/takes` on this machine (383 takes, 837 entries; 48 and 192 in thaum) and from tool calls in local transcripts. The latter count retries, quoted commands and some
  sessions twice, so read them as orders of magnitude. The second clone's records are gone.
- **Not found**: any complaint about numbering, about the number of slots, or about the scratch layout. Any person who met a race, a version collision, a linked target or an ignored-only-globally target. Silence is weak evidence.
- **Not established**: how much warm slots save in ordinary use; whether a user of 0.12 other than the owner has a pool; why sccache was switched off; whether Codex asks for approval when a slot lies at the new place.
- The remark on the skill listing may be stale: this repository no longer ships skills.
