# What the owner wanted this project to be responsible for, and how its tools came to share rules

Read at `767ec17aa` (pool slot 3, nothing changed there). The question and its scope are those of the assignment: what belongs in a
shared product, what we ask of consumer projects and when that is checked, agreement across tools, the branch base, printed
paths, writes that lose no work, handing over a resource in use, supported harnesses, where workflow findings stay, and the root issues.

How to check a quotation:

- `SESSION Lnnn` is a transcript line. Read it with
  `cargo klarch transcript show --all-projects --conversation SESSION --from-line nnn --to-line nnn`.
  `codex` stands for `codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42`.
- `goal review 1 Nov` is `git show 722eb9ed6:docs/goal-reviews/2026-11-01-narrowed-scope.md`.
  `goal standard 3 Nov` is `git show 208bf8df^:docs/goal-reviews/2026-11-03-goal-standard.md`.
- Spelling is the owner's. `[...]` marks what I left out.

The oldest transcript here is from late November 2026. Anything earlier survives only as quotations that agents copied into documents.

## 1. What matters most for the rewrite

1. **"Only the owner can authorise pruning" is an agent's inference, made twice.** The owner's only word was "slot-pruning agreed", to a proposal that
   never mentioned who may prune. An agent derived the reservation on 5 December from a goal. Another turned it into "Only the owner can authorise
   pruning" on 21 December. The owner had by then called its premise wrong, for slots. Section 6.
2. **The principle on protecting work is stricter than what the owner has since agreed to.** On 23 December they called this rule "a good improvement" (Q1493):
   protect unsaved work against ordinary mistakes, give a way back, say which places are disposable, and be no stricter than Git beyond that.
   `principle@protect-project-work` was written before that and does not say it.
3. **Git and linear history are a bound on argument, not a belief about projects.** The owner said why they are there, and that they would merge a
   contribution that lifts them. Neither current assumption says so. Section 2.
4. **The rule "an ask is checked mechanically only if that is cheaper and cannot be escaped" is the owner's, with an example.** When the other asks are read is an
   agent's addition, approved in a table. Nobody has reported an ask that lapsed. Section 3.
5. **The principles of 21 December are agent proposals approved in batches.** Ten lots of three or four were answered "agreed on all" in under half an hour (18:56 to 19:23). Some restate an
   owner's reason given earlier, some have none. Section 8 sorts them.
6. **Two of the owner's arguments are missing or thinned:** the "infinetely scaling cost" of checks that read history, and why the three
   independent tools are independent.
7. **Of 31 root issues**, I would close 7 now and 7 more after a small step each, merge 2, move 7 to a component and keep 8. Section 9.

## 2. What the project is responsible for

### The owner's own account

The strongest single source is the message that opened the goal work (goal review 1 Nov, "The owner, 2026-11-01, verbatim"):

> - The project should focus on serving a single type of project. It is made for my own use, in my own projects, and I aim at using a single, common
> toolchain as much as possible, because this allows me to centralize agentic instructions and mechanical tools, and be more efficient in each of my projects.

> Anyone stays free to employ it for their own projects, but if they do not follow the above conditions, the checker and/or the workflow are not
> guaranteed to function properly.

> Basically, what happens is that when working in a project, I will set up tooling that serves the project and improves it [...] or carry a procedure
> with agents which can be generalized [...]. I want them to be generalize, so that they can start applying in my other projects when it makes sense. This
> should go through integration into knowledge-architect.

The same message kept "exact publishing and versionning policy" local to each project, and wanted "generic guidelines, and mechanical tooling" shipped. It left CI and pull requests out,
because "in private projects were I am the only contributor, I prefer to avoid using CI for PRs".

Four later statements shape or limit it.

| When | The owner's words | What it settles |
| --- | --- | --- |
| Same day, round 2 | "Nothing should be removed/limited by arguements from what the current the current list needs or does." and "A target project is one that is Rust, linear history, with agentic driven development and which chose to use knowledge-architect. Other aspects are asked by knowledge-architect, expected to be followed, and the target projects have to get into conformance over time so that everything works out properly." | A present consumer's habits limit nothing. On an agent's proposal built on this: "Shaping the target consumer definition to all of the existing consumers was an absurd endeavor." |
| 17 Dec, codex L27730 (Q19) | "no, this only got added in order to bound the scope of the project, I would say. Like if an external contributor were to make a PR that enables the project to work under other conditions than git and linear history, I would merge it if it does not conflicts with the rest. [...] In the end it is that I only use git and prefer working with linear history, and I added that here so that design would not get argued as wrong because it would not work outside these conditions." | Why both conditions exist |
| 17 Dec, codex L27239 | On serving only Rust: "It can be a goal like it is right now, because I prefer not trying to expand in such a direction, it would be too much effort, and it is something I build for my own personnal rust projects. It is a subjective choice here IMO, even if there is an "argument"." | A preference, not a finding |
| 21 Dec, codex L81653 | "The difference in knowledge architect is that we ship those tools to consumers, when they are applicable to either generic development and knowledge preservation methodology, or to using and working under our own mechanical tooling." | The nearest thing to a test for "shared or local" |

### One way of working across projects

The owner wants more to be shared than the current text says (21 Dec, codex L75729):

> on this aspect of "how the work is done", I want to make it uniform and default behavior of target projects. The reason is that otherwise I have to
> redefine the procedures of how to use git, how to run the gates and how to merge, how to work in a worktree so that the checkout can be shared by
> multiple sessions, etc. / This is one of the reason why we used to **require** linear history methodology, rather than recommend.

They go on: "only the linear history one is debatable. TBH it could be an option in manifest that adds corresponding instructions, if that feels like excessive requirement." They also asked for "at
least one open issue describing my will to make the procedures of how the work is done shared, including the merge conditions". The agent found
`issue@methodology@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`, and `goal@common-development-workflow` now holds the wish.
The two scope subjects never mention either, nor the idea of a manifest option.

An earlier, smaller form of the reason, on making feature worktrees mandatory (6 Dec, e9a98dbf L143): "Adopting projects are mostly mine, and I want to be able to work there as I did in endless-engrenage. without an opt-in.
One advantage of no optin is that this simplifies how we write instructions to cover this process."

### Tools that stand alone

The owner named them and gave a reason for each (codex L27742, answer to Q21):

- **Gates.** "in a project developed by agents, if tests get all over the place, it can become hard for me to fing exactly how to launch all test suites. I've
  faced that in other projects, such as python tooling for triocfd: only the agents knew how to launch the test suite with all the correct requirements."
- **Mutate.** "here we have a really interesting tool that no one else provides afaik, and completely standalone."
- **History.** "a useful tool. Personally I have a klarch installed on most of my machines by cargo at user scope, and I'd probably use it in projects not using the workflow."
  Already on 5 December they asked to reword the scope goal "to admit a tool serving more than a target project. The key point here is that it must admit it, while a target project stays the main target." (7a1532b1 L600)
- **Not the documentation model without agents.** "no longer for documentation model without agents: tbh I doubt this is very useable. can be inferred from our discussion: I think what makes it possible to maintain such a documentation is only agents."
- **Not an instruction bundler.** "TBH I no longer believe this is very useful. Just a detailed --help would achieve that".

`goals.md` has the first three as goals. `development-scope` lists them without a reason. A search for the fourth in the goals and in the design of the root and of `knowledge` found nothing.

### Who judges what ships, and for whom we design

- The owner decides what is taken in. An approval of a default (Q20 of the goal review), not an argued ruling. It fits the owner's "when it makes sense".
- **Design from the adopter's side** has a real source (codex L43792): "Also, I think we should avoid choosing distribution methods and such only to ease development constraints. We have to reason from the experience of a target project first, then
  adapt our development workflow to fit. / For example we can say that we do not engage in changes that break compat with persisted state on a machine with
  multiple sessions working on separate features." `principle@start-from-adopter-needs` and its example come straight from this.
- **Recovering a project's lost knowledge is out of scope** (codex L27730, Q20): "helping a project recover is out of scope. This is far too hard to "provide". The point was to leave such a task to the responsibility of a project that wants to adopt klarch."
- **A hypothetical collision is no argument** (codex L27742, Q23): "the argument that an old project could have something sitting at such a path  is not a receivable argument."
- **Copying the methods without the model is allowed and unsupported** (codex L105492, Q1419): "copy pasting the methodology and editing it to make it fit a project without the documentaiton model is not forbidden. We certainly can't provide support to such a project."

## 3. What we ask of a project

### How the rule came about

| Date | Step | Source |
| --- | --- | --- |
| 1 Nov | The owner separates four conditions from what is "asked". Agents turn it into a closed list. | goal review 1 Nov |
| 3 Nov | "The checker only mode is kept as an exception to serve one kind of project, stated there. Nothing is done to cater to it. Consumers use it at their own risk." | goal standard 3 Nov, Q13 |
| 1 Dec | Discussion of an issue saying that no text argued what becomes an ask. An agent proposes "ask by reliance". | bd17b964 L1470 |
| 1 Dec | The owner agrees and adds the rule on mechanical checks. | bd17b964 L1471 |
| 12 Dec | A tool's operating condition counts as an ask. | 4428a073 L493, L517, L1754 |
| 19 to 23 Dec | The checker-only exception goes with the rewritten goals, and the setup skill that listed the asks goes too. | b587c252d |

**Ask by reliance** is the agent's argument, and it was tested: it reproduced every status then on record except one, where the
record contradicted itself. The owner's answer was "agreed".

**When to check mechanically** is the owner's (bd17b964 L1471):

> An ask becomes part of the klarch lint if it is easier to check mechanically than by an agent reviewing the project. / For example, checking that a project does use cargo x mutate cannot be done by the checker. There are too many possible shapes that would be able to put
> the command in a project, and everyone would allow escaping the checker, we can't have an absolute check. While it takes 5 seconds for an agent to verify by read that the ask is fulfilled.

They also wanted the list short: "this should not end up listing every lint that the checker reports. This is covered by a single ask, use and follow the klarch lints."

**Read at adoption and at each pin move, by no standing audit** is an agent's. It wrote "I fill in the two slots it leaves open" and "That is the session's ranking. Contest it if you want
more" (L1497). The owner answered "agreed on the table, proceed" (L1519). A reviewer split it into a subject of its own the same day. No other file cites that subject. I found no report of an ask that lapsed. The setup skill it relied on is
gone. Today setup.md says to read the configuration and `init` writes most of what is asked.

**Operating conditions.** The owner opened this on 12 December (4428a073 L7), about "tools driving git, and tools writing files", where there is "room for infinite adversarial cases that are hard to handle, and often not very likely". Points that matter here:

- "Whether to state any bound to operating conditions and which is each project's choice." and "no answer to it appies globally. This is something to decide per component and feature we (or a target project) ship." (L162). That is
  the ground of `no-root-operating-condition`. The current text argues it from examples and never says that the owner chose it.
- On letting reviewers stop at the bounds they hesitated: "I'm not compeletely certain, but a real issue could be found by attacking outside the stated bounds. So I'm not certain about your position."
- Why such a condition is an ask and an assumption about the owner is not: "the operating ocnditions are how an agent uses the tools that we ship in a target project. Hence the agents doing the work can follow it. They can't have any impact on how the owner chooses to act though." (L1754).
  This is the best argument for `shipped-tool-operating-condition-is-an-ask`, and it is missing there.
- "existing-guards: no sweep."

The worktree pool example in `no-root-operating-condition` is real history: an agent first drafted the blanket condition, and a reader noticed that it would put the pool outside its own conditions (L362).

## 4. Agreement across tools

**One computation per answer.** It began as "one question has one command", an agent's statement of November. On 18 December an agent noticed that, taken literally, it would forbid the same capability through two interfaces (codex L28750). The present wording is Q1271,
approved with three others by "agreed on all". The example behind it is real: `show` and `check` gave different answers on some references, tried on 21 December (codex L91968), and
`issue@query` still holds what is left. I found no owner statement of the problem.

**Answers come from the project's own files.** This has the oldest root here. The checker was written inside the owner's game project and extracted. The first goals said "Nothing about one project is compiled in" (831519e8b), in a document the owner wrote or ruled. The current subject
argues from an invented alias. The extraction is a better and true reason.

**An operation in Git's terms belongs to the library.** An agent's rule. One owner remark supports its second half (7a1532b1 L556): "our git crate has no reason to assume that the command must always work when used during a precommit execution. It is something for callers to determine and
control IMO." The other half, that one function is one Git-level operation whatever the number of commands, was never discussed with them. The owner's own wording of the need is in codex L69463, now covered by
`principle@git-is-reached-through-the-shared-library`. Someone looking for this would look in `git`.

## 5. The branch base, printed paths and history

### `[project] base` (613e6f6b, 14 December)

The owner had the problem and most of the design. `commits` judged only the range it was given, so a message citing an earlier commit of the branch by SHA passed locally and was refused after the push. They proposed to read the base from the manifest,
and to move the key from `[history]` to `[project]` "since it would gain a more generalized meaning" (L15).

The owner also proposed that the key "only name a branch rather than a remote, picking the remote from current branch", and gave the fallback at the same time: "requiring that target project work with the "default remote" being named the same in all of their developer checkouts is not a very big
ask tbh, its relatively easy for consumer project to adapt to such a small requirement." The agent showed that a new branch has no upstream and that CI has no branch. The owner: "branch-only-key agreed. origin is also the default name on a fresh clone. Most people work with that afaik, and personnaly I always do." (L161)

Both current subjects are accurate, hedges included. They could be one. The first alternative was the owner's own idea, which the text presents as a "rival". On the related choice of which manifest to read, they said: "this changes little in practice [...] Go with the easiest solution anyway." (L356). The cost for forks is an agent's
reasoning. I found no report of it.

### Paths printed with `/`

The owner's purpose was Windows for consumers (1e82b811 L209): "The goal being that a consumer project can keep building on windows (to deliver its product, not for development purposes) even when depending on knowledge-architect, and use its gates command to test itself there too".

The rule is an agent's proposal, approved in a table with others. It has the best measurement of this whole area: of 118 tests that failed in the first run on Windows, 60 failed because a printed path held `\`, and in a simulation "printing `/` everywhere took the separator failures from 98 to 7" (deliberation of `gates-on-windows-and-macos`, at eb9b12619).
The current subject gives the reason (a repair copied from Windows fails on Linux) without the number, and nobody has reported meeting that repair. The second subject, on where the path is spelled, is an inventory of crates that goes stale. Its rule fits in one sentence: use `slashed` of `model` where you print. Its rival was only ever weighed by counting sites.

### No check reads history before the branch

The owner asked for this to be recorded (00eafce0 L90):

> I think that the more general decision that a check reads no history beyond the branch deserves its own design head. It shapes further design of our project. Its argument is that reading past history creates an infinetely scaling cost for all future piece of
> work, that we have no way to control. In this case it would be relatively light, but I don't want to invite these kind of ideas into the project. / I think that it would also require excessive design and code work regarding how we handle all unexpected cases that might happen in consumer projects,
> for an overall relatively low value of what the check brings us

and before that (L75): "the text sometimes need to be changed for various reasons without changing meaning (for instance due to new checker constraints), which is fully allowed by the rules."

The current subject attributes to the owner only the last and weakest argument, the low value of one check. It gives the cost as its own remark, and drops "I don't want to invite these kind of ideas". Restore those.

Related and unrecorded there: the owner later doubted the value of judging every commit at all, "especially onto ourselves", and noted "this gate has the defect that it does not show the same behavior once on main than on the brannch" (codex L75076). That is with `issue@knowledge-architect@which-historical-checks-justify-their-cost`.

## 6. Tools that write in a project

### Where it came from

- **Adoption.** On 6 November `init` was found to delete a file of an older installation and list it as "fixed: removed". The owner "held that removing a file the project wrote breaches the goal" (message of a293f36d1, an agent's report of their word).
- **Why it matters.** Asked four days later whether this should be a goal, the owner said (2c15a3f66): "this is probably not worth a goal IMO. This is more of a small, orthogonal design decision, because that happening would arguably be bad ux." That is the only reason they ever gave.
  It is not in the record.
- **It grew.** An agent moved it to the root for every tool, and "small, orthogonal" became a standard by which Git tools were judged. material/version-control/loss-history.md (section 3) tells what followed.

### What the owner said afterwards

| When | Words | Source |
| --- | --- | --- |
| 17 Dec | "whenever our tools can't decide with certainty what to do with stuff on the filesystem that might end up being deleted, asking the main session or using agents to find out and reply can be considered. Theusual principle: mechanical to tools, judgement to agents, irreversible decisions to human owners" | codex L9947 |
| 18 Dec | "I am a bit in favor of considering such worktrees as fully throwable, as soon as they get unlocked. All of the current conservativeness was argued on relatively wrong premises IMO. Which were that these slots can hold valuable content and that deletion is an irreversible action that must go to the owner" | codex L34399 |
| 19 Dec | "Data being lost due to adversarial conditions is sometime ok too. git can delete data or unexpected behavior for a user under adversarial conditions itself, we have no reason to be more conservative when we are the ones driving git." | codex L42361 |
| 23 Dec | "Q1493 yes I think your proposal is a good improvement" | c751a0e2 L6282 |

So the reservation of irreversible decisions to the owner has their word, and `goal@owner-direction-and-authority` has it too. What they reject is treating every deletion as one.

### The claim about pruning

1. 5 December, 5cd482cf L98. The agent proposes `prune --unused-for <days>`, and "Nothing runs automatically. A stale slot costs disk only".
2. The owner, L204: "slot-pruning agreed". Their own first message had asked for "a command/automatic task to prune slots unused for some time" (L13).
3. Same day, 29859ff6d. An agent writes `pool-deletions-are-the-owner-s`: `prune` deletes directories "that can hold a report's only copy", so it "is an action `goal@the-owner-decides` reserves to the owner".
4. 21 December, 704c1a73b. "Only the owner can authorise pruning" enters the root text. The discussion before it (Q1274 to Q1277, codex L92030) does not mention pruning, and proposed to soften the "conservative wording".

It is still in three places: the root subject, `design@worktree-pool@slot-pruning` ("The owner decides when to run it") and contribute.md ("the owner decides when to run it"). The last was written for a better reason, that `prune` clears the scratch of every session.
What can be said truthfully: `prune` affects other sessions' reports, so look and ask first. No report has been lost to it. A trial in a nested repository did delete the outer project's reports, since repaired. The owner has agreed each time an agent asked to delete something old (Q1497, Q1504).

## 7. Resources in use, harnesses and findings

### Handing over a resource

`resource-handoff` and its principle come from Q1275 and Q1276, by splitting an older declaration about permissions. The owner's "agreed on all" came two minutes later. The text cites no incident. There is one, and it is good:

- 16 and 22 November: agents handed back while agents of theirs still ran. In one case "The main session found no result files, took the auditors for stopped, and removed both of their worktrees. Both auditors were in fact still running. One finished by working in the main checkout instead." (1dc48aef L802, an agent's account of two retrospectives).
- The owner did not see harm at first, "No session misbehaved on that afaik" (L805), then: "tbh I still think it is a defect that a subagent can end up reporting with still running dispatched subagents of itself. I would even call that a defect of the harness." (L823)

The worker manager that applied the principle was removed on 23 December. What is left is the pool, where a session must check by itself, and `mutate`. A subject in `worktree-pool` with the incident, and the review method, would reach the people concerned. `issue@worktree-pool@release-could-name-what-still-runs-in-a-slot` holds the open part.

### Harnesses

| Statement in `supported-clients` | Support |
| --- | --- |
| Only the owner starts work on another harness | Strong. "adding one would only happen if I start a session myself asking to add it, in any case. / Reason is that it feels weird to scope to one harness as part of a goal. And I don't want to reformulate the goal each time I expand." (codex L97) |
| Any combination in one project | Strong, same message |
| What support means | Strong, and the text lost it: "support is a methodological floor of what our basic skill suite provides that any supported harness must be able to apply with its own tools, and that harnesses that have specific tools that are usable to improve the efficiency can make use of it when applicable." The other reading "would be absurd" (codex L656) |
| Claude Code and Codex only | "for now claude and codex only are fine" (c751a0e2 L335) |
| We stopped launching workers ourselves | Strong: "the orchestration goal was an excessive commitment compared to the means I have to maintain this project" (c751a0e2 L270) |
| A reviewer starts without the conversation | Strong: "a review from a fork of a conversation is mostly useless. This is very important to me. For investigations, less important." (same) |
| We cannot control a sandbox | Strong (Q1463, c751a0e2 L645) |
| "Keep the ordinary interactive client", because of UI, sign-in and remote access | Partial. The owner proposed the opposite on 16 December, a harness of our own on top of Pi (codex L2605). They withdrew it because "I still plan to use claude models through my personnal subscription as my main source of agentic work" (L2679), and would miss remote control. The text should say that this was considered, and why not |

One cost is missing: "our claude transcript extractor has been quite the burden, as anthropic adds new kinds of metadata to it close to weekly, often more" (codex L2605). It is what supporting a harness costs each month.

Linux only for the workflow itself: "we never claimed to be able to support "development under the workflow" anywhere outside of linux. The multi platform CI is more about building, passing the tests, and gates being functional." (codex L38938)

### Findings about the workflow

- **Stay here, never on GitHub.** The approved table of 2 October says "In this repository both go to its own register". The reason, a second place for what is open, is an agent's and still sensible. The owner's machine-wide instructions go further: reports from their other projects are
  handled locally too, "no need to propose sending upstream reports to a github issue". The subject is one sentence of guidance for this repository and would do in the guide.
- **Reports kept frozen.** Owner's: "I think the better handling might be to store them frozen when received, then handle a bit more freely, over time." with the reason "made reports excessively numerous and led to expensive audits to handle them, with again a rigid shape that could not adapt to volume and scope" (codex L43922).
  The subject has the method and lacks the reason. docs/retrospective-reports/ holds only its README today.

## 8. The consequential arguments in the current subjects

I read them last. "Batch" means that the owner approved several proposals at once without a word on this one.

### project-scope-and-adoption.md

| Subject or declaration | Support |
| --- | --- |
| `development-scope`: Rust, gaps allowed, no hypothetical veto, copied methods unsupported, tools apart | Accurate. All of it traces to codex L27730, L27742 and L105492. Missing: the reasons for the three tools, and that the owner builds this for their own projects |
| `assumption@git-development` | True. Presents Git as a need alone. The owner's reason (section 2) is missing. "If we take on a project without Git" could say that a contribution would be welcome |
| `assumption@linear-development-history` | Same. Also missing: it may become a manifest option |
| `assumption@routine-agent-access` | Strong: codex L562 point 2 |
| `assumption@main-session-coordination` | Strong: codex L32618. "In the owner's experience" is right |
| `shared-product-scope` | Accurate. Lacks the owner's motive, one place for instructions and tools, and the "applicable to" test of codex L81653 |
| `principle@start-from-adopter-needs` | Strong |
| `principle@lifetime-cost-of-work` | Partial, wording by batch (Q1257). The owner on cost: "This is about the work that every session will need to repeat at the start" (codex L62755), and on 24 December that a main session investigating by itself "actually costs more than dispatch because it floods the context of main session" (c751a0e2 L9604). **The opening example, "A single command can launch several paid workers", describes a tool removed on 23 December**, and stresses paid agents just after the owner asked to stress them less |
| `principle@incomplete-verification` | Batch (Q1251 to Q1254). Real defects behind it: a failed Git lookup shown as an empty list (codex L92000) |
| `principle@preserve-opportunities-for-judgement` | Developed with the owner over several exchanges. Not examined further |
| `owner-reservations`, unanswered questions | Agreed (Q1292, codex L92727). The rule itself is the agent's, from a reviewer's finding |
| `ask-by-reliance`, `ask-checked-where-cheaper` | Sound, but they have become so general that the owner's example (`cargo x mutate`) and the ground "everyone would allow escaping the checker" are gone |

### what-the-tools-and-the-workflow-hold-to-together.md

| Subject | Support | Suggestion |
| --- | --- | --- |
| `a-printed-path-is-spelled-where-it-is-printed` | None beyond counting sites | Drop. One sentence beside `slashed` |
| `printed-paths-with-slashes` | Measured | Keep, shorter, with the measurement |
| `ask-read-at-adoption-and-at-its-pin-move` | An agent's ranking, uncited | Drop, or one sentence in `ask-checked-where-cheaper` |
| `no-root-operating-condition` | Owner's choice, unattributed | Merge with the next, and cite session 4428a073 |
| `shipped-tool-operating-condition-is-an-ask` | Owner's reason missing | Same |
| `principle@declared-project-inputs` | Strong origin, not told | Keep, with the extraction |
| `principle@one-computation-per-answer` | A real defect; batch wording | Keep |
| `the-branch-base-is-one-project-key`, `the-base-key-names-a-whole-revision` | Strong | Merge |
| `no-history-beyond-the-branch` | Owner asked for it | Keep, restore their argument |
| `an-operation-in-git-s-terms-is-the-library-s` | An agent's, partly backed | Move to `git` |
| `a-tool-s-writes-lose-nothing-the-project-wrote`, `principle@protect-project-work` | Problem real, pruning claim unsupported | Rewrite from Q1493. Say "bad ux" and the `init` case |
| `resource-handoff`, `principle@managed-resource-lifetime` | Batch; a real incident exists | Move to the pool with the incident. A principle only if a second use is found |

## 9. Root issues

I read all 31. "Raised by" is what the commit or a transcript shows. "Agent" means that I found no owner remark.

| Issue | Raised by | Does it still hold? | Suggestion |
| --- | --- | --- | --- |
| `a-cargo-run-rebuilds-or-replaces-a-binary-by-the-system` | Agent, 25 Nov | Read in Cargo's source, never seen. The setting is still in .cargo/config.toml. Development outside Linux is not supported | Close, keep the Cargo fact in grounding |
| `a-directory-a-test-holds-may-stay-on-windows` | Agent | Unverified. One listing in CI would settle it | Move to `testing` |
| `a-minor-change-under-zero-x-may-take-the-patch-number` | **Owner** asked for the discussion | Yes | Keep. Remind the owner before 0.13 |
| `a-test-left-out-on-a-system-is-held-by-review-alone` | Agent, one instance | Weak. One test in a month | Close or move to `testing` |
| `a-typed-command-prints-and-exits-rather-than-returning-data` | **Owner**: "refactoring commands so theh return data should be recorded in issues" (known from the split plan, D5, which quotes it) | Yes. Today 48 printing lines in `query`, 15 `transcript`, 5 pool, 35 `history`, 10 creation | Keep, shorten, refresh the counts, move to `cli` |
| `a-typed-command-trusts-its-caller-to-have-configured-the-manifest` | Adversarial reviewer | The precondition is still only documented (check's commands/mod.rs, query's lib.rs). No caller is known to have met it | Merge into the one above |
| `component-heads-may-argue-a-criterion-by-a-second-reason-to-change` | Agent | The criteria are retired. The owner's view on second reasons is in material/root/crates-history.md | Close when components.md is rewritten |
| `distribution-without-rust-extensions` | **Owner** (codex L43741, L43792) | Yes | Keep |
| `four-leads-for-new-decisions-from-the-principle-judges` | Agent | Leads 1 and 2 are answered in Methodology. Lead 3 is in `one-program-for-the-tools`. Lead 4 is now `principle@git-is-reached-through-the-shared-library` | Close |
| `heads-stand-on-heads-they-do-not-cite` | Agent | Of the eight pairs of roots.md, five name a subject stage 1 removed. The two in `model` and `check` are now declared. One is left, `design@git@per-user-ignore-file-pinned` on `design@model@git-supplies-the-walk` | Decide that pair, then close |
| `migration-cost-at-stability` | **Owner** reserved it: "Reserve this decision until the project approaches stability." (codex L51239) | Yes | Keep |
| `no-command-finds-a-recorded-mutation-whose-code-left-the-source` | Agent, one instance | The practice is retired. record-migration already says to drop such recipes when met | Close |
| `no-command-renames-or-moves-an-entry-or-a-component` | Agents, about ten instances here and in another project | Yes, and this migration adds to it: a script redirected 27 files and six citations no longer fitted | Move to `query` or `knowledge`, cut the list to three instances |
| `no-release-procedure-is-shipped-to-a-consuming-project` | **Owner** (00eafce0 L75): "I expect to also start publishing the generic parts of our release procedure to go with that, but later." | Yes | Keep, take the release half of the branch issue |
| `nothing-compares-the-pins-of-the-checker-and-its-two-libraries` | Agent | Yes in theory. Nobody met a drift | Keep, a third of the length |
| `retired-crates-remain-on-crates-io` | Agent, today | Answered by Q1508: "We can't remove it in any case. We should keep the knowledge it existed and was ours though." | Close once the design says it. The owner's script would still publish them again |
| `sharing-tentative-observations` | **Owner**'s experience with automatic memory | Yes, no trigger yet. The Journal is gone, so roots.md's "Move to Journal" no longer works | Move to Methodology or `knowledge` |
| `the-documents-do-not-render-as-a-site` | **Owner**, and they changed the aim (codex L27239): a read-only explorer, also for user documentation | Yes. The title is still a site | Keep, retitle from their words, drop the changelog section, move to `knowledge` |
| `the-exit-code-after-a-partial-write-has-its-home-in-one-component` | Agent | Half gone: `history` no longer cites the subject. The rule is used by `check` and stated again in creation | Settle in the `cli` part, then close |
| `the-head-on-a-refused-argument-combination-names-no-nearest-rival` | Agent | A gap in an argument, not in the product. An example of the old rules | Close. Say in the design that nobody compared the two |
| `the-platforms-run-starts-only-once-the-review-is-done` | **Owner** changed the order twice by hand (4c2ca87f L3338, L4329) | The remedy the owner used is now the advice | Close, after moving its two cases into `design@knowledge-architect@ci-trigger-shape`, which already gives the advice and cites the issue for them |
| `the-skill-bundling-passes-are-tied-to-this-project-s-skills` | **Owner** planned it, then: "I no longer believe this is very useful" (codex L27742) | No | Close with that quotation |
| `the-target-ask-has-its-home-in-one-of-the-three-components-that-rely-on-it` | Agent | Yes | Settle now: one sentence beside `ask-by-reliance` |
| `the-target-project-and-its-asks-are-stated-to-no-adopter` | Agent | No. The conditions are no longer a list and six READMEs point to the scope subject. `init --vcs none` still creates a project the workflow does not serve | Close. Keep the last point in `cli`, where creation is described |
| `the-tools-facade-head-names-neither-gates-nor-mutate` | Agent | Yes. Neither crate has the lint, and `gates` has `pub mod process` | Fix with the packaging part, a few lines, then close |
| `the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes` | Agent, from an owner remark that it slowed merges | Weaker, since merges no longer wait for it | Move to `testing`, keep the figures |
| `the-workflow-has-no-skill-for-branch-work-or-releasing` | Agent, from the owner's message of 1 November | The branch half is in contribute.md. The release half is another issue | Merge both halves away |
| `this-repository-s-own-tools-are-not-checked-for-a-generic-part` | Agent, from a goal of the owner's | The skills it lists are gone. What remains is `cargo x` | Close after one look at `xtask` in its part |
| `when-should-a-refactor-share-one-branch` | Owner approved the experiment | The current plan is a third instance | Move to Methodology with its evidence |
| `which-historical-checks-justify-their-cost` | **Owner** (codex L4207, L75076) | Yes | Keep, move to `check`, quote them |
| `which-relations-should-guide-knowledge-selection` | Agent, on a subject the owner discussed | Partly answered in `design@knowledge` | Move to `knowledge`, shorten |

Wanted, and I found no issue for it: linear history as an option in the manifest (codex L75729).

## 10. What nobody weighed

- Who may run `prune`, and whether an old scratch directory is worth keeping at all.
- Whether an ask ever lapses, and what the present setup does about it.
- Forks in the base key: reasoned, never met.
- Whether Git-level operations or some other line should divide the library from the tools.
- Building every path with `/` instead of spelling it at the end, except by counting sites.
- Whether resource handling needs a principle now that the pool is the only tool that lends something.

## 11. What was learned about outside systems

| Fact | How it was observed | Where it belongs |
| --- | --- | --- |
| On Windows, `git update-index --index-info` refuses a path with `\` | Read in Git's source on 25 November 2026, not run | `version-control` grounding. A search for `index-info` in its docs finds nothing |
| Windows refuses to replace a running program, so a tool that rebuilds itself in the same profile fails: "failed to remove file … xtask.exe", "Access is denied. (os error 5)" | A probe on GitHub's runner, 25 November | Beside the alias in .cargo/config.toml it is already explained |
| Of 118 Windows failures, 60 were printed separators, 12 `core.autocrlf` | Same probe | `platforms-served` or testing |
| A remote-tracking ref resolves from every worktree of a clone, since it lies in the common directory | Run from a feature worktree on 14 December | Already in the base subject |
| Claude Code: an agent started in the background outlives the one that started it, and its report goes to the main session | Reported by two retrospectives of November (2.1.x), not measured | `harnesses`, if absent |

Apart from the first row, I did not check whether a grounding register already holds these.

## 12. What I examined, and gaps

- All owner lines of 119 sessions in every project, exported in full and searched by keyword. I read about a third of the long Codex session's owner lines whole. A remark in other words may be missing.
- Git history of the relevant documents from August, and the messages of the commits named. The two goal reviews in the passages that mention scope.
- Retrospectives by a search for asks and adoption, which found nothing that changes this report. The old review reports in .git/klarch/scratch were not searched.
- The owner's words of 6 November on `init` exist only as an agent's paraphrase.
- For the issues, I checked files and names. I ran no experiment, and tried nothing on Windows or macOS.
- Another agent looks at today's behaviour of these tools. I did not.

## 13. Questions only the owner can answer

1. **May an agent run `worktree prune` once it has looked at what goes, or do you want to be asked?** I would let it remove free slots, and ask before removing scratch directories of other sessions. The answer changes the root, the pool and contribute.md.
2. **Is linear history still something we require, or an option a project can turn off?** You raised the option on 21 December. I would keep it as the default, say why it is there, and open an issue for the option.
3. **Version numbers under 0.x: should a minor change take the patch number, as the Cargo book allows?** You asked for this discussion in November. It matters before 0.13 only if you want to change it. I would keep the present rule for this release.
