**Generated — do not edit.** `cargo klarch generate`

## Next release

### Migration

#### knowledge-architect-gates

- minor: the gate `commits` of `rust_project` passes the base that you give to `rust_project` as `--base` too. So it refuses the hash of a commit of the branch also if knowledge-architect.toml declares no base. Name such a commit by its subject. If you compare the arguments of
  that gate in a test, add `--base` and the base after the range.
  In CI, check out the head of a pull request and not the merge that GitHub prepares by default, since the message of that merge names your commit by its hash. The workflow that `klarch init` writes does so.

#### knowledge-architect

- major: `commits` always refuses the hash of a commit of the branch itself, in a message or in a document of the newest commit, if the manifest declares `base` under `[project]`. Delete the lines `[commits]` and `refuse-branch-shas` from
  knowledge-architect.toml, whatever value they give. `check` reports them, and the table has no other key. If the manifest has no `base` under `[project]`, add one, such as `base = "origin/main"`, or `commits` cannot check this any more. No setting replaces them, since a rebase gives every commit of a branch a new hash. Name such a commit by its subject. A `git revert`
  of a commit of the branch writes its hash into the message, so take that line out. If a project declares no base, or the clone does not have it or is too shallow, `commits` goes on, and says what it did not check and what to do. The last line of a pass names it too.
  It used to exit with 2 where the option was on and the clone did not have the base. It still does for a base given with `--base`. In an extension, remove calls of `Manifest::refuses_branch_shas`, which is gone.
- minor: the last line of a passing `check` or `commits` goes on after `PASSED: no findings` and says what was judged, such as "in the structure of the project and its record". If a script of yours compares the whole line, use the exit code or the beginning of the line.
- patch: the finding on a citation that names nothing starts with the case of a renamed or removed entry, and presents the citation as a place to read again. It used to offer first to define the entry, which brings an old name back. If a test of yours compares the text, change it.

#### knowledge-architect-methodology

- patch: parts of methods/record.md have moved. If your own files or additions link to one of the old headings, change the link. `check` does not notice.
  - "What depends on the passage you are editing?" is "Who draws a conclusion from what changes?" in methods/investigate.md.
  - "What changed when you made the discovery?" is "Is the record wrong, or the software?" there.
  - "What should survive a replacement?" is in methods/design.md.
  - "Change or retire an existing account" is gone. What it asked of the text stands under "When you change an explanation that exists".
- patch: the roles of the reviewers and of the investigator have new headings. If your own files or additions link to one of the old ones, change the link. `check` does not notice. If you have an addition to a role, say in it whether it holds a check to make each time, an idea or a requirement, since a check gets a line in the report.

### New features

#### knowledge-architect

- minor: `commits` reports a message that names a commit which was amended or rebased away, as long as your clone still has it. Name by its subject the commit that replaced it. It is a help and no guarantee, since other clones never had that commit.
- minor: `klarch history split-by-path --group 'records=*.md'` splits each commit of the branch that changes Markdown and something else into two. A group can be any path pattern of Git, and
  there can be several. The files at the end stay the same, and uncommitted work can stay where it is.
- minor: `klarch history prune-dead-paths` removes from every commit the files that the branch added and deleted again, such as a large file committed by mistake. It keeps working documents, archived discussions, issues and the past of a
  file that was moved, and its plan gives the size of each file. The new manifest key `[history] keep` names patterns of paths that it should keep too. Both commands also run without a manifest, and refuse a branch that contains a merge.
- patch: the plan of `klarch history squash-scattered` names each file that no commit would hold afterwards, such as a retired plan whose commits are folded together. The files at HEAD never showed that.

### Workflow

#### knowledge-architect-methodology

- minor: in a design discussion your yes no longer ends a question. Agents give each idea of yours a number, search the record and your earlier words for what speaks against a choice, and say in a line why it stands and what would reopen it, before they start the work that you released. They ask for your objections and not for your agreement. It is meant to stop ideas from slipping through untested, and answers can take longer. Whether it helps is not measured.
- minor: a discussion with several lasting subjects has a few named threads, which hold the numbered questions. You see where each one is when it changes or when you come back. Before the close, the agent tries once to defeat the result as a whole. You still close the discussion.
- minor: where two ways would both do, agents record just that, and no more that you picked one. A choice of yours against their advice, or between ways that differ, still holds until something new speaks against it, and how you weigh one cost against another is recorded as an argument. An entry that protects a pick of yours between equal ways needs no change until someone works on it.
- minor: if you leave a whole design to an agent, it tells you once what that costs and explains the result, even if you may not read it.
- minor: agents choose an identifier that tells what its entry teaches, and rename one that would mislead, however many citations change. A rough idea of the subject and its answer is enough, as long as it does not mislead. For a goal they ask the owner first. Up to now they were told to keep it where they could. Expect renames in your record when entries change. The reviewer of the project record reads each title and identifier by itself.
- minor: the form of an issue has a page of its own, references/knowledge/issues.md, which agents read before they open one.
- patch: where a step goes worse without a reference, the methods, references and roles now tell the reader to read it, and when, since agents pass over "see". Author asks the same of your additions. A link that only cites a page stays as it is.
- patch: about thirty small safeguards of 0.12 that were lost in 0.13 are back, most of them as a few words. The ones you may notice:
  - Agents state a number only as surely as they know it, and do not make much of one that was slightly off. They say what they searched for when they found none.
  - Before a merge, they give you the reason for each entry that was removed, and name rules that went from inside an entry.
  - A vague answer of yours leaves a question open. In a discussion, they tell you what an open issue says against the idea.
  - A yes to their recommendation is no longer recorded as your choice. Both the reviewer of the project record and that of the exchange check what is attributed to you.
  - An author sees each new test fail once. The correctness reviewer asks why a removed check or test existed.
  - The reviewer of the project record compares the work with the warnings in your designs, and reads the issues that the work deleted. That of the exchange looks for what became weaker than you agreed.
  - Nothing in an issue settles a question, what you once said there included.
  - A plan names the step or the issue that holds each thing it puts off.
  - An agent that finds a fault in klarch or the handbook tells you, so that you can report it to us. It shows you the text before it asks to send anything.
  - A plan that is reviewed goes to the reader of the project record, who also looks for designs that the plan does not mention and checks what it says about the code. The reader for fitness comes as well if the plan changes what users can do.
- patch: Review and Contribute ask agents to name a commit of the branch by its subject in a plan, a handoff or a message, and no more by its hash, which `commits` refuses.
- patch: Review names a repair that adds or changes what the code does among those that deserve another reader. The choice stays with the agent.
- patch: whoever takes up a plan, or brings in other people's commits while working on it, also looks for designs and issues on the subject that were added or changed.
- patch: an agent that searches the history for the origin of a line first fetches the full history in a shallow clone, where Git names a wrong commit without an error. A session report that tells how the harness behaved names the harness and its version. Setup says to put a departure from our advice close to where a reader acts on it.
- patch: AGENTS.md says what `check` is for and that it never verifies what a text means, and asks agents to claim no more of a tool's result than what the tool judged.
- patch: Record says not to clear a finding by putting the citation of an existing entry into plain words, and the reviewer of the project record looks for passages that rely on an entry without citing it.
- patch: about twenty orders in AGENTS.md and the methods now say in a sentence what the step is worth, such as the reviews, the check of a premise before you agree with an idea and the restoring of the methods after a compaction. These steps cost much or question something that the agent is sure of, and owners see agents skip a step when they see only its cost. Whether they now skip it less is not measured.
- patch: Author says when an order needs its reason in the text, what such a reason says and what to try first. The assignment of an investigator names its report file.
- patch: agents learn of a command that splits commits holding both code and records, so they can give a branch its final shape even if both were committed together.
- minor: every reviewer has a role in three levels. It starts with what binds each of them, then names a few likely mistakes to check each time, and then gives ideas on where to look for what nobody could name beforehand. The report holds one line for each check, so you can see what was looked at. The general reviewer borrows the checks of the roles that it stands in for.
- minor: agents no longer pass on their own questions to a reviewer, or say where to look, since they are likely to be wrong where they do not think to ask. The reader chooses up to three questions of its own and follows them to the root. We observe whether reviews lose depth this way, and would like to hear of it.
- patch: Author and the handbook page say how to write a role for a reviewer of your own.
- patch: sixteen reasons in the methods and references no longer tell a story from our own projects. Most now say in general terms why the step matters.
- patch: a new reference, references/knowledge/principles.md, says how to write a principle or an operating assumption. Every session reads them, so they are written like instructions, and the events and quotations behind them stand under another heading of the same design subject. You may want to look through docs/principles.md with it.
- patch: references/foundations.md is now about goals alone, and the foundations reviewer is sent for these. The reviewer of the project record judges principles and assumptions.
- patch: references/assessment/knowledge.md says how to find out why someone missed what the project knew, before you write it down a second time.

## 0.16.0

### Migration

#### knowledge-architect

- major: a `post-checkout` hook that runs a `klarch worktree` command now blocks `take` and `feature`. The hook would wait for the command that started it, and neither would end. If you have such a hook, remove that call.

#### knowledge-architect-methodology

- patch: an imperative in your own instructions now counts as a plain instruction, which an agent may depart from where it is wrong for the case, though one in doubt keeps to a rule of the project or asks. Before, any requirement of the project was said to bind. If one of yours has to bind, say that it is mandatory or that only the owner can allow an exception. If one was only a suggestion, word it as such.
- patch: the method Design is now two, methods/design.md and methods/discuss.md. If your own files or personal instructions name design.md for discussions with you, add discuss.md. An addition of yours to `design` that is about the discussion belongs to `discuss` now. Design has room for about 10,000 bytes again before Codex would cut it.
- patch: start a new session after you upgrade. A session that already ran can go on giving its reviewers the old text of their roles. From this version on a role holds a fingerprint of its text, so that the agent looks for it in its checkout and follows the text there if it has changed.
- patch: headings in five methods are gone. If your own files link to one, change the link. `check` does not notice.
  - methods/design.md: "Whose choice is it?" and "What if new evidence undermines an agreement?" are in methods/discuss.md under the same headings, and "Read the answer, then follow where it leads" is there as "Follow where it leads".
    For "Talk it through with the owner", "Show the owner enough to judge" and "Ask questions that let the owner think" see "Hold a round" there, for "What would help the owner judge the design?" also "Move on to the code", for "What does the owner's answer settle?" "Read the owner's answer", and for "When can the discussion end?", "Keep the exchange" and "Choose how to carry the design into the work" "Close the discussion".
    For "Argue the proposals together" see "Find and test the proposals" in methods/design.md, and for "Design behaviour and implementation together" see "Start with the behaviour" and "Then design the code". "What can a discussion uncover?" has no successor. The title is now "Design".
  - methods/assessment.md: for "Choose a question you can learn from" see "Settle the direction with the owner", and for "When would working notes help?" see "Keep working notes".
  - methods/author.md: for "Did you mean an order, a choice or an offer?" see "Which authority does the instruction need?".
  - methods/investigate.md: for "Try reading the record as if the change had shipped" see "Read each entry as if the change had shipped".
  - methods/record.md: for "Save the discussion while you have it" see "Archive the discussions behind this branch" in methods/contribute.md.

### New features

#### knowledge-architect

- patch: `klarch worktree` commands on the same clone wait for one another. When several ran at once, one could fail with an error of Git such as
  "failed to read '.git/worktrees/3/locked'". A command that waits for more than two seconds says so.
- patch: the README that `init` writes for xtask says what the last line of the gates' report means and where the full output of each gate is. For an existing project, copy the passage from
  [the template](https://github.com/teoboutin/knowledge-architect/blob/main/crates/cli/src/create/scaffold/xtask-readme.md) into your xtask/README.md.

### Workflow

#### knowledge-architect-methodology

- patch: design discussions with you have a visible form. The agent opens one when a choice is consequential or you bring an idea whose solution is open. It says what it found and what a solution has to achieve, and takes a few subjects in each message, with question numbers that do not start again. A proposal that matters comes with its reasons, its cost, the strongest other way, what was tried against your idea,
  the goals and designs that shaped it and the designs it would change. While a discussion is open, the agent does not implement what it is about, also when you are away, and a consequential choice that it meets while working alone waits for you too. You close it, and choose then whether a plan comes first. A plan you choose is reviewed before anyone carries it out. Before, that was the agent's choice.
- patch: once the behaviour is settled, a discussion goes on to how the code is built, with a map of the parts, types and signatures. You can leave that part, or a whole design, to the agent, also by a standing instruction in your project. A fresh agent then challenges a choice that would be costly to undo.
- patch: before a merge, agents tell you which entries of the project record are new, gone or now say something else. The commit message holds the same, with the choices that mattered and the alternative that lost.
- patch: before a merge, agents archive the design discussions that led to the branch, each from the first proposal it took up to its close, in two commits at the end of that branch. They open no branch for it, and archive no conversation outside a discussion and none that a single message settled. Before, they were to save the useful exchanges of a substantial discussion.
- patch: AGENTS.md tells agents which authority an instruction has. An essential responsibility binds, and if one is impossible, excessively hard or harmful to the work, the agent tells you and you decide. A plain instruction is followed unless it is wrong for the case. Guidance offers ideas to choose from. Before, agents were told that whatever is not required is guidance.
  Author says how to choose the level. Reviewers judge the result, and do not report by itself that a plain instruction was skipped.
- patch: AGENTS.md asks agents to check the premise of an idea that would change the answer most, and to say what came out, before they agree with it or build on it, and to look for a better way. A small trial did not show that this works better than the text before.
- patch: some steps that the methods and references only suggested are now asked for, because nobody would notice that one was skipped. Agents read an entry on the area as if the change had shipped before they set it aside, look for what would prove an answer wrong before a choice rests on it, search the record before they treat a problem as new, and compare the conditions of an earlier investigation with theirs.
  Where a consequential choice depends on nobody else using something, and no check reaches every place that could hold a user, someone independent looks for users once, which costs one more agent. For a small change a reviewer can do it. Agents ask you about a lost reason that could change a decision. In the other direction, Design and a few references no longer order what was only meant as a suggestion.
- patch: agents read what a failed check printed before they run it again, and save it if they do not know the cause. If the check then passes, they still find out why it failed, or put the output in an issue. They go on with the work if the failure clearly has nothing to do with it. Contribute names what decides whether a repair or a rebase is read again, and says what the last line of the gates' report means and where the full output of each gate is. It leaves out this last part where you replaced the integration procedure.
- patch: when you ask broadly what could be better, agents look around briefly, show you up to three questions worth pursuing, and start once you have agreed on a direction. They keep working notes from the start. When they see a sign that it is time to stop, they tell you what is left, and
  you decide, unless you left that to them. Before you leave them to work alone, they settle with you what they may decide. They also look for another way to serve a purpose where nothing is wrong, look for a common cause of findings that look alike before they repair any, and list the cases before they say that something holds for all or none.
- patch: whoever launches a reviewer names its report file in the assignment, since agents otherwise often left it out, and takes the line numbers of a session only from `klarch transcript`. Under remote control Claude Code keeps a second copy with other numbers.

## 0.15.0

### Migration

#### knowledge-architect

- major: for an extension, TOML and YAML files moved from `Inputs::outside` to `Model::documents`. If yours looks through
  `outside` for something that nothing else checks, it no longer sees these files, and passes. Search the `text` of those documents too. `Trouble` has the new variants
  `TomlString` and `YamlSyntax`, so add an arm for each where you match on it. The comments in the `knowledge-architect.toml` of a mock project are read now.
- major: `commits` judges the files of the newest commit alone, and still the message of every commit. A message may also cite what the newest commit of the range holds.
  So a branch can bring its code first and the design later, and an upgrade of the checker need not come first on a branch. Nothing reports a broken citation in the middle of a branch that the end repairs. A file of
  one machine, such as .knowledge-architect/local.md, is still reported in any commit. If you want the files of each commit judged, run your check on each with `git rebase -x`, such as `git rebase -x 'cargo klarch check' <base>`, which stops at the first that fails and leaves the rebase under way. It also fails on commits from before an upgrade. A range that ends at several commits is refused, as `main...HEAD` with three dots
  once main has moved. Use two dots. `[commits] refuse-branch-shas` and its base are read
  from the newest manifest. In an extension, let `prepare` or `check_message` refuse a file that a message check needs and cannot read. For an earlier commit nothing calls `check`.
- minor: `check` reads the comments of TOML and YAML files and judges them as it judges those of Rust files. For example, a comment in
  a `Cargo.toml` or a CI workflow that cites an entry which is gone is now a finding, and so is a path in backticks without its anchor. Repair the comment, or
  name the file under `[walk]`. Strings are not checked, except by `refuse-branch-shas`, which reads the whole file. A YAML file that could hold a comment and does not parse or has more than 32,767 lines, a TOML string that never closes and
  a file of either kind that is not UTF-8 stop the run, so a YAML template may need a `[walk]` row.
  `show` lists the citations in their strings after the other references, under a heading that now reads `In places that no check reads:`.
- major: `klarch show` refuses the path of an existing file or directory if `check` refuses it as a citation, and exits 1 with the form to use. Examples are a file named through a component further up than the closest one,
  a directory without its slash, docs/goals.md and the README.md of a working document. It used to print the file, or that it is outside the walk, and could say that nothing refers to it although something did.
  If a script asks for such paths, use the form that the answer gives. The finding of `check` gives it too.
- minor: `check` accepts one citation for the directory of a component or a location that lies inside another component, through the closest one above it. It used to accept every one above. The finding gives the citation to write.

#### knowledge-architect-methodology

- major: the page references/setup.md is now the method methods/setup.md and the references setup/tools.md and setup/harnesses.md. If an addition of yours has the target
  `references/setup`, `generate` refuses it. Choose one of `methods/setup`, `references/setup/tools` and `references/setup/harnesses`. Change links to the old page too. `generate` or `check` reports them, but not a page that your text names without a link. `generate` can name a line of AGENTS.md for a link that is in your sources, and stops at the first one, so search .knowledge-architect/handbook-src/ for `references/setup`.
  Once `generate` has written the new edition, read methods/setup.md before you finish this upgrade. It asks to compare your own instructions with what changed in ours, which the edition you upgrade from does not mention.
- patch: the lists of methods and references in AGENTS.md give each file by its path below a directory named once above the list, and no longer as a link. A script that reads the links finds them in .knowledge-architect/handbook/README.md.
- patch: headings of seven methods are gone. If your own files link to one of them, change the link. `check` does not notice.
  - methods/author.md: for "Which methods contribute to the same choice?", "What depends on the answer?" and "Where does the reader’s question change?" see "How will this method work alongside others?" there and "Write a method that works with others" in references/handbook.md.
  - methods/design.md: for "Which methods belong alongside design?" see "Which other methods join in?", for "Premortem · How could a sound implementation disappoint?" see references/premortem.md, for "Keep the discussion coherent"
    see "Talk it through with the owner", "What does the owner's answer settle?" and "Is the solution still right?", and for "What did the owner understand?" see "Keep the exchange" and, on the reader who compares the discussion with the result, methods/review.md.
  - methods/implement.md: for "What can a test establish?" see "What can a test show of unfinished code?".
  - methods/investigate.md: for "Which ideas transfer?" and "When replacing an existing system" see references/outside-sources.md.
  - methods/plan.md: for "What has to happen first?" and "Where would it help to divide the work?" see "What comes first, and where should the work divide?".
  - methods/record.md: for "What will another contributor need?" see "What deserves a place in the record?", for "Choose a home for the knowledge" see "Where does it belong?", for "Connect and maintain the account" see "Connect the account with citations"
    and "Change or retire an existing account", for "Would readers use this knowledge as a collection of its own?" see references/handbook.md, for "Where will a later reader find it?" see references/knowledge/recovery.md, and for "An opportunity to do something new" see "A first design subject" in references/knowledge/design-examples.md.
  - methods/review.md: for "Choose useful perspectives" see "Who should answer them?" and "Where should a reader dig?", for "What deserves a closer look?" see "Where should a reader dig?" and "Has the work been examined enough?", for "What should happen after the findings?" see "Repair what you accept",
    for "What would resolve the remaining uncertainty?" see "Judge findings", "Repair what you accept" and "Has the work been examined enough?", and for "What if the role cannot be launched, or is out of date?" and "What if an agent stops without a report?" see references/setup/harnesses.md.

### New features

#### knowledge-architect-gates

- minor: what a failed gate printed stays in target/gates/failed/ after the next run, for the last five failures of each gate, and the report names the file. A run
  removes the logs of the one before, so running the gates again after a surprising failure used to delete its only trace.

#### knowledge-architect

- patch: every command that reads the project does so on up to eight threads. In our repository, `check` takes 0.18 s in place of 0.46 s, `list` 0.10 s in place of 0.38 s, and
  `commits` over 20 commits 3.6 s in place of 9.7 s, on a machine with 32 threads.
- minor: `klarch show --references-only` prints where an entry or a file is and what cites it, without the text. Several references can be given, such as the files of a change.
- patch: `klarch show` of a design subject also lists what cites the principles and assumptions that the subject defines. It used to leave them out without saying so.
- minor: `klarch search` finds what a project says about a subject. Give it ten to twenty words, with synonyms, and it ranks the entries of the record,
  then the comments, tests and other documents, with the sentence that fits best. `klarch search --phrase` finds every place that has a sentence, also where a line breaks or a mark stands
  between two words. If your instructions explain how to search the record or keep a script for it, these may replace that.
- minor: `klarch search --change` lists what the changes of a branch may make false elsewhere: the sentences that cite what you edited, link to a section you edited or name a heading you removed, the entries cited beside it, and what
  only shares its words. The option is experimental. We are still finding out whether it helps, so a later release can change or remove it, and the methods do not mention it.
- patch: `klarch worktree prune` and `klarch worktree release` go on after something they cannot remove, and print both what they did and what failed.
  They used to stop there and print only the error, so you could not see which slots were already gone. The exit code is then 1, where it was 2. A `release` that failed for every lease still gives 2, and one that found no lease to end still gives 1.
- patch: when `klarch worktree take` fails or skips a slot and cannot end a lease it made, it names the slot and the `release` that ends the lease.
  The error of a failed take used to claim, without checking, that the leases were removed.

#### knowledge-architect-methodology

- minor: the part of Contribute on the shape of a branch can be replaced, with `branch-shape` under `[replace]`.

### Workflow

#### knowledge-architect-methodology

- patch: Agents write records and comments that explain why the project is as it is now, and tell what they changed in the commit message. The Record method has a new section on it. The reviewer of
  the project record reads the result before the diff, to find sentences that only someone who knew the earlier version understands. When your own records already hold such accounts, agents
  repair an entry as they change its explanation, and do not go through the rest. We do not know yet how well this works in daily use.
- patch: Every agent reads docs/assumptions.md in full before it concludes anything from what it observes, and docs/principles.md before it takes a decision. A new section of AGENTS.md asks for it. Before, only Investigate did, and only for project decisions. In a project with many principles each agent uses more tokens at the start.
- patch: The methods say plainly which steps are an order and which are the agent's choice, since agents tend to skip what is worded as advice. Record, Design, Review and Investigate begin with a short list of responsibilities that links to how to fulfil them, and treat each subject in one place. Some examples and tables are gone or shorter.
- patch: AGENTS.md tells agents that a reference which a method says to read before a step is part of the method for that step. The other links stay offers. Agents had seldom opened the references that a method only offered. If you wrote references of your own, give them an occasion that not all work has.
- patch: when a project adopts the workflow, agents give most of their time with you to its goals and to what only you can tell, and do the installation mostly by themselves. At adoption and at each upgrade, they compare the project's own instructions with our methods. They bring you what contradicts, and what may
  cause trouble that nobody has traced to an instruction. The method for setup also lists what `generate` does not do at an upgrade, such as finding retired commands in your own instructions. Agents do that, and leave your personal instructions to you.
- patch: When a fact behind a choice of yours turns out to be false, agents tell you even if the choice still holds. If the choice has to be reopened with you, the work that depends on it waits for your answer. When you leave an
  important question unanswered on a choice within their discretion, they ask once more, go on with their proposal meanwhile and say so in their report.
  They hold the merge until you answer if merging would reach users at once or be costly to undo.
- patch: If you name a directory for session reports, in the project introduction or in your
  personal instructions, agents leave a short report there after a substantial piece of work and tell you in a few lines what it says. You can browse them and notice trends. Nobody owes a report an answer. The retrospective page is rewritten around this, and also says how to ask a collection of reports a question.
- patch: after the last review, agents gather the commits that hold only records into one, with their final text, and keep focused commits for the code.
  So you meet fewer texts that a review corrected. Agents skip it where it takes much effort. If you prefer another shape, replace this part of Contribute.
- patch: agents search the project with `klarch search`, giving it synonyms, and check with `--phrase` that a corrected sentence is gone.
- patch: In the record, agents still keep what you mention in passing when it can help with a later question. They do not turn it into a general rule, and leave out
  what teaches nothing. They also keep what you refused, prohibited or allowed. Before they add to a file, they compare the addition with its title and opening, and start a new area if it does not belong there. The Implementation method asks the same for code. In a project that has entries already, they open two before they write their first of a kind.
- patch: The Record and Design methods fit in one read of Codex, which leaves out the middle of a page longer than about 40,000 bytes. Both are close to that, so an addition of yours of about 500 bytes to methods/record.md or 800 to methods/design.md makes Codex agents miss a part, unless they read the page in pieces.
- patch: After an edit, agents read the page or entry again and look for recorded statuses that a new result ends. The reviewer of the record reads the sentences that cite what changed, asks whether citations and declared reliance are missing, and
  looks for open issues that the work made false or settled, or whose awaited event has come. The general reviewer looks for such issues too, also in a change to code alone, if no reviewer of the record was sent.
- patch: The last reviewer, who compares the exchange with the result, also checks that every point of the earlier reports got an answer, and looks at consequential findings and repairs. Declining a point with a reason is an answer. When agents send a reviewer, they say where a mistake would cost most,
  without saying what they suspect there. At a handover they say what was examined, at which revision and where the reports are.
- patch: Before you leave agents to work alone, they take one real case through the plan, settle each policy that the work depends on and check whether they are allowed to integrate or publish. Whoever takes over a plan checks that you have seen its important commitments,
  and brings you those you have not seen, unless an agent could decide them alone. If a plan relies on a list of everything that uses what changes, and nothing would show a missed one, someone independent challenges the list.
- patch: The review of a plan is the agent's choice also when another agent carries the plan out on the same branch. Before, a plan for someone who had not seen the discussion called for a cold reader. A plan that is merged on its own still needs its review.
- patch: The Implementation method says how to go back after a trial without losing other edits, and what to look at before a Git command that discards. If edits are lost all the same, agents look for them in the transcript of the session before they write them again. They save the output of a failure
  before they try again. Before they repair code, they read what else a repair could change.
- patch: where main is local and also published, agents look for commits of others whose push failed before they push.
- patch: When agents write instructions, the Author method has them ask whether an agent would think of something, and not only whether it knows it, and look for a case where an order would be wrong. Before an example goes, they find what still relies on it.
- patch: The new page references/gather-by-subject.md says how to put a page of instructions in order when one subject stands in several places. You can ask for it for the methods, references and roles of your project.
  When an agent adds much to a page or changes much of what it says, the Author method asks it to look for the signs and to tell you if it sees them.
- patch: The page on what agents tend to do has new habits, such as making much of an unimportant detail, settling alone what was yours to decide, telling the change in place of the reason, not raising an idea that nothing suggests, and adding to the file at hand what barely belongs there.

## 0.14.0

### Migration

#### knowledge-architect

- major: `check`, `commits` and `klarch show` no longer read the instructions that 0.12 installed for Claude. In
  a project without the handbook, a citation of a skill, an agent, the primer or a section of the root CLAUDE.md
  used to resolve against them. It is now reported, as it already was in a project with the handbook, and `check` judges
  what is still under .claude/ like any other document. Adopt the handbook first and delete the old files, as the notes of 0.13.0 say.
  `check` no longer asks whether .gitignore covers CLAUDE.local.md. For an extension, `Model::installed`, `Model::set_installed`,
  `Manifest::owned`, `Manifest::installed_suite` and `Manifest::serves_claude` are gone. Remove the calls. The Markdown files still under .claude/ are
  now in `Model::documents` like any other. `Manifest::harnesses` still lists the harnesses.
- major: `klarch issues` is gone. `klarch list issue` replaces it and prints other rows, which begin with the citation. Replace it in your
  instructions and scripts.
  - `klarch issues <component>` is `klarch list issue --in <component>`. `--kind` and `--group` stay.
  - `klarch issues <words>` is `klarch list issue <words>`. The words can now stand anywhere in the title or the identifier, in any order.
    Quote them to search for one phrase.
  - A component that does not exist gives exit 2. It used to be taken for a word to search for.
- major: `klarch anchors` is gone. `klarch list` without a register replaces it. It prints one line for each component and
  location with the number of entries in each register, and says once where components keep them. `klarch list issue --in <component>` begins
  with the exact path, and `klarch list work` gives the working documents. Replace it in your instructions and scripts.
  A script that relied on the word `missing` and exit 1 has to run `check` instead.
- major: `klarch show` and `partition` refuse with exit 2 while the first three phases of `check` find
  something anywhere in the project, as `id` already did. So does the new `klarch list`. Examples are a file that cannot be read, an entry without an
  identifier or two with the same one, a tracked file deleted without staging it, a symlink or another repository that
  is not ignored, and a manifest table that belongs to an extension the binary lacks. Most lookups used to answer, and a list of
  references could lack the file that nobody had read. The refusal gives the first finding with its repair, and `check`
  gives all of them. A script that read a damaged register has to run `check` instead.
- patch: `klarch show` puts the citation of the subject, issue or other entry in front of each reference it lists,
  so you can see which explanations cite an entry before opening a file. Several places in one entry share a line, as
  `design@parser@empty-field  docs/design/input.md:12, :30`. A script that takes the path from the start of a line, or
  expects one place on each, has to change.
- patch: `klarch show` of a register gives a path only where the file changes, and then the line alone, as `:42`.
  The outlines of our own design registers became 43% shorter. With `--tag`, each subject gives its path and the headings
  under it only their line. A script that reads a path on every line has to remember the last one.
- major: `history move-commits` refuses in its plan when the new base changes a file on your disk marked
  `assume-unchanged` or `skip-worktree`, and names it. If you had edited the file, the plan said that `--apply` would
  succeed, and `--apply` then stopped after it had moved the branch. A marked file that you did not edit is refused
  too, although git would usually have updated it. Clear the mark first.
- major: `check` refuses a row of `[changelog.category-components]` that names no component, such as `Workflow = []`.
  It used to report each entry of that category instead, since no changelog could hold one. Name a component, or remove the
  row to admit the category in every changelog.
- minor: `check` and `commits` report a citation whose kind is misspelt, such as `desing@parser@empty-field`,
  if an anchor of the project and an entry's id or an area's path follow it. It used to pass, and `klarch show` left it out of the
  list of uses. A citation of a register that you removed from the manifest is reported too. Write one of the kinds
  that the finding lists.
- minor: `check` finds links as CommonMark defines them, so it now reads a link whose text or target goes on to the
  next line, the page behind a badge such as `[![build](badge.svg)](ci.md)`, and a target that holds `<`. Expect new findings
  if one of these leads to a missing file, or is a relative link in a document that may hold none. A backslash
  before a parenthesis is no longer taken for part of the file name. Brackets that a renderer shows as text, such as
  `[t](a(b)` or a definition written directly below a line of text, are no longer reported. Of two definitions with the same label, only
  the first is read. For an extension, `Observation::Link` holds the target without backslash escapes and HTML entities.
- minor: `check` and `commits` find a citation or path broken across two lines as CommonMark pairs the backticks. One that
  stands after a run of backticks that nothing closes is now reported, where it used to pass. Write it on one line. One broken inside
  a `~~~` fence, an indented code block, a block of HTML such as `<details>` or the metadata of a file is no longer reported.
- minor: `check` and `commits` read a `*` after `//` in a Rust file as a list item, as they do a `-`. A citation without
  backticks in one item of such a list, or in one string literal, is now reported even if the next one cites an issue. Put it
  in backticks. The plain name of an entry that an odd backtick in the literal before it hid is reported too.
- minor: `check` reports a `register.toml` beside the README.md of docs/design/, docs/grounding/ or a
  custom subject register, as it did beside the goals. Nothing reads the file there, so delete it.
- minor: where Git is configured to ignore letter case, as is usual on macOS and
  Windows, `check` and `commits` accept a citation of an ignored path only in the letter case
  of the ignore rule, as they did on Linux. With a rule `build/`, a citation of the
  untracked `Build/out.txt` passed there and is now reported. Write it as the rule does. A tracked file that a rule
  covers only in another case is no longer reported.
- patch: on Linux and macOS, `init` and `setup` of 0.13.0 created AGENTS.md, .gitignore,
  the handbook, its sources and our agent definitions with mode 0600, so only their owner could read them. New
  files now follow the umask. If other accounts read a checkout where 0.13.0 created these files, run
  `chmod a+r` on them there. Git does not record the difference, so a clone is not affected.

#### knowledge-architect-methodology

- patch: three headings of the handbook page methods/review.md are gone. For "When could an independent reading change
  the work?" see "When should you ask?", for "How could you divide the questions?" see "Choose useful perspectives", and for "Has the work received enough
  scrutiny?" see "What deserves a closer look?". Most headings in the shared part of AGENTS.md
  changed too. If your own files link to one of these headings, change the link. `check` does not notice.
- patch: a design may no longer rest on the owner's agreement alone. Designs written under 0.13.0 may still do so, and `check`
  does not notice. Ask an agent to look through them once.

### New features

#### knowledge-architect-mutate

- minor: the line of a verdict ends with the names of up to three other files that Git tracks and whose content
  changed during the run, and the number of the rest, such as a `Cargo.lock` that the build rewrote after a mutation of `Cargo.toml`. They are
  not put back.
- minor: `mutate run --replace` takes `--line`, the line on which the text starts, for a text
  that occurs more than once. The refusal of such a text, which already printed the lines, now names the option.
- patch: `mutate run` recognises `cargo test` behind `timeout --signal KILL 60` or `env -u NAME`, as it did behind
  `timeout 60`. If the command then runs no test, for example because its name is misspelt, there is no verdict. Before, it said SURVIVED.

#### knowledge-architect

- patch: `show`, `list`, `id` and `partition` warn on stderr while citations in the record name
  nothing, for example after a rename. Such a place is missing from a list of references, which looked complete. The
  warning counts them and names the first three. The answer and the exit code stay the same.
- patch: the plan of `history reword` counts the lines removed and added below the first line of a
  message, and says when the number of blank lines at its end changes. Before, a body could lose a paragraph
  without a sign of it.
- minor: `history reword <commit>… --replace <old> <new>` changes a text in the messages of
  the commits you name, and refuses unless each contains it exactly once. `--filter <command>` passes each message
  through a command instead. Before, every new message had to come from a file.
- patch: if `generate` or `check --fix` cannot write a generated file, for example because the disk is
  full, the old file stays whole. Before, docs/principles.md, docs/assumptions.md, an assembled changelog or an
  output of an extension could be left empty or cut short, and the next run could then refuse to replace it.
- patch: `transcript` counts the results that Codex shortened in the header of
  `list`, `search` and `show`, as it did for Claude Code. In `show --json`, each has a `cut` object
  with `original_tokens`.
- patch: `transcript show` and `transcript search` print `owner (accepted suggestion)` for a message that the
  harness proposed and the owner sent, and `owner (replaced by L618)` for one that the owner edited afterwards. Look for these before
  you quote a decision. `--role owner` still finds both, and `--json` has the note as `owner_note`.
- patch: `transcript show` puts `> ` before a line inside a message that looks like the heading of an entry, and
  counts these lines at the end. When an agent quoted an earlier output, the lines after it could be taken for the owner's words.
- minor: `transcript` runs without a knowledge-architect.toml. In a Git repository it reads the sessions of the
  repository and its worktrees, and outside Git those of the current directory and below. `list` and `search` then
  begin with a line that names the directory. Before, it stopped with "no knowledge-architect.toml at or above". In a repository
  inside a project, such as a trial, it now reads the sessions of that repository, where it refused. A project with a manifest and no Git
  repository works too.
- patch: `transcript` reads an agent that Claude Code stored in two files as one agent. `transcript show` and
  `transcript search --session` refused its short name, or read only one of the files under its whole identifier.
  `transcript search --subagents` printed its lines twice, and `transcript list` counted it twice.
- patch: `transcript list --json` and `transcript search --json` give the number of cut
  texts in one `cuts` object. They printed one object for each, before the first row.
- patch: `transcript` finds a session of Claude Code whose directory was removed, such as an old worktree,
  also where the recorded path goes through a symbolic link. On Windows it missed every session of a removed directory.
- patch: `transcript` prints a command that Claude Code refused, such as `/exit` under remote control, and with
  `--tools` the files that Codex changed. The header only asked you to report these lines.
- patch: in a project whose `[agents] harness` lists `codex`, `check` and `generate` say when AGENTS.md
  exceeds 30,000 bytes. Codex reads 32,768 by default and drops the rest. The command still succeeds.
- patch: the finding on an entry's id alone in backticks, and the one on a citation of an entry that does
  not exist, also say what to do if the text is about an entry that was removed.
- patch: if the changelog checks cannot use a component's Cargo.toml, `check` no longer judges the
  assembled changelog, the version numbers and the opening of each changelog without that crate. It could ask you to
  delete the assembled changelog, to regenerate it when `generate` refused, or to correct a version number that was
  right. These findings, and the one on a missing changelog, now wait until the Cargo.toml is repaired.
- patch: the plans of `history reword` and `history squash-scattered` name each message of the
  branch and each file at HEAD that still quotes a subject they replace. Before, you had to search for them.
  A subject of one or two words is not looked for, so search for those yourself.
- minor: `klarch list design exit code` finds the design subjects with these words in their title, their identifier or a heading
  inside them. `klarch list` searches grounding and the subject registers your project declares in the same way. For goals, working
  documents and other registers it looks at the title and the identifier only.
- minor: `klarch show` takes several references and answers them in order, for example
  `klarch show goal@fast-imports design@parser@empty-field`. It reads the project once, where a loop over single
  lookups reads it each time.
- minor: when `klarch show` finds nothing under a citation, it names the entries that have the same identifier
  elsewhere, as after a component was renamed, and says if the component itself is unknown. The exit is still 1.
- minor: `klarch show path@elsewhere@<path>` lists the passages that cite a file outside the project. It used to
  say that no anchor is named `elsewhere`.
- minor: `klarch show` also lists the places that cite the entry in files `check` does not read, such as a CI
  workflow, a `Cargo.toml` or a script. They come last, under `In files whose citations no check resolves:`. Look at them
  when you change or rename the entry, since no finding will. Files that a `[walk]` row leaves out and the material of working
  documents are not listed.
- patch: `check`, `generate` and the lookups read a file in conflict once. During a merge or a rebase it
  was read two or three times until you staged it. A file you had already repaired was then reported as defining its
  entries several times, and `generate` refused to run.
- patch: with `refuse-branch-shas`, `commits` no longer refuses the SHA of a commit that the base
  already has. It could do so after the base and the branch had each merged the other.
- patch: the plan of `history squash-scattered` names each author who drops out when commits of several
  people become one. Before, the name disappeared from the branch without a word.
- patch: `generate --staged` refuses an assembled changelog, a collection of principles or assumptions
  or an extension's file that Git ignores, as it did a page of the handbook. Before, it staged the file and the next `check --staged` stopped.
- patch: if the staged manifest and the one on disk give an extension different settings, `check --fix`
  and `generate --staged` judge the working tree by the settings on disk. Before, they could call a current file of the
  extension out of date.
- patch: if a citation in a message does not resolve and `commits` could not read the commit's first
  parent, for example because its manifest is older than the checker, the line of the commit names the parent and the
  reason. The citation may be right, since it may name something that the commit removed. If Git cannot list the tree
  of that parent, the run now stops with Git's reason and exit 2.
- patch: `history move-commits` refuses when the new base has a file where you have a directory of ignored
  files. Git would delete the directory, and the command did so without a word. A new file beside your ignored files is
  no longer refused, and a refusal over a single file names that file instead of the whole directory.
- patch: `check` and `commits` no longer report the name of a scoped package such as `@types/node`, or an
  import line such as `@docs/a.md`, as a citation with an empty kind. They still report one whose kind was forgotten,
  such as `@parser@src/input.rs`.
- patch: `check` and `commits` no longer report a slug in the form of a definition, `##<slug>`, in a quotation,
  between double quotation marks or in a blockquote. The finding asked to move or delete it, which would have changed someone else's words.
- patch: one citation of a path that leads through a symbolic link or into a submodule, or begins like
  `:!`, no longer stops `check` and `generate` with exit 2 and Git's own error. It is judged like any other, and the finding
  names its file and line. If the link is ignored, such as a `target` kept on another disk, a citation below it passes.
  `commits` no longer fails a message that was right in its commit because a directory became a link later.
- patch: under an ignore rule such as `build/`, a citation of that directory without its slash passes
  before the directory exists too. It was reported in a fresh clone and passed after a build.
- patch: a relative link in a README.md or an index.md may climb to any file or directory of the project,
  so the README.md of a component can lead to that of the project. `check` refused it and asked for a citation, which a
  visitor on GitHub cannot click. It still refuses a link that climbs above the project's root, or out of a working document
  or the goals.
- patch: if a file of a working document cites another file of it by its path from the project's root, the finding
  gives the relative link to write. Before, it gave the link only for a path that began at the document's own name.
- minor: `check`, `generate` and the lookups report a symlink that replaced a tracked file as soon as it is
  there. Before you staged it, they read the text behind it as if it were the project's, even from outside the project.
- patch: `check` and `commits` read each string literal of a Rust file on its own. Before, an odd backtick in
  a message made an entry's name in the message on the next line look as if it lacked its backticks.
- patch: for an extension, the scope of a Rust item now includes the doc comment above an attribute of several
  lines. Of two items that open on one line, `scope_at` gives the inner one.
- patch: for a path to a working document that is a single file, such as docs/work/new-parser.md, the citation that the
  finding asks for no longer ends in `.md`, which was refused in turn. If docs/work/README.md cites a heading of a working
  document, the finding no longer says that the citation stands outside docs/work/.
- patch: in a project without the handbook, `check` names `setup --handbook` first, even if the old layout of the
  record stops it early. Before, it listed only repairs of the layout.
- patch: `klarch new-component` accepts an absolute path that leads to the project through a symbolic
  link, such as one below /tmp on macOS. It said that the directory was outside the project.
- patch: when a `klarch worktree take` was interrupted and left a slot without the mark of the pool, the
  message about that slot now names this cause and the command that removes it. `worktree list` says `lease unknown`
  if a lease cannot be read, with `null` as the `holder` in `--json`. It printed the error as the holder.

### Workflow

#### knowledge-architect-methodology

- patch: When agents notice a task that your contributors or your users would repeat by hand, they ask whether it is worth a tool, and
  propose one if rebuilding it takes effort or can go wrong without a sign.
- patch: A design rests on facts and arguments, and never on your agreement. Agents no longer have to tell which of your
  words are a ruling. If you pick between ways that would all do, the pick holds until something new separates them.
  Then agents ask you before a change that users would notice or that is costly to undo. They make any other change themselves and report it. They propose
  a lasting requirement as a goal if it concerns the whole project, and otherwise record it as yours. Your instructions and reserved choices are followed as before. The reviewers of the record and of the exchange look for designs that only say you agreed.
- patch: Reviewers look for seven defects that agents easily miss in their own work. 0.13.0 asked about some of them only in passing. They
  are a contradiction with a recorded design, a case that an argument does not cover, a false statement, a condition lost in a rewrite, a doubt of yours that
  became a certainty, a goal read in only one way, and a fact about your users that nobody told them. Each reviewer also names a question that matters and lies outside its assignment.
- patch: Before agents keep an old function, name or format beside the new one, they name who still needs it or which promise covers it.
  Reviewers report one that has neither.
- patch: A new handbook page, `references/habits.md`, lists what agents tend to do and what helps. Use it when you write instructions for them.
- patch: The shared part of AGENTS.md is almost a third shorter and says each thing once. It lists the essential responsibilities in nine lines, with a
  section on each, and explains the methods beside their list.
- patch: For a large branch, agents tell you which few places
  deserve your attention first, and why.
- patch: Before you settle a choice, agents tell you if their proposal contradicts a recorded design, and which reading of a goal
  they took if another would change the choice. They ask you what your users do and expect, or say that they guess. For a wide change they may send several
  readers of the record.

## 0.13.0

### Migration

#### knowledge-architect-gates

- major: the option `--ci`, the field `ci` of `GatesArgs` and the constant `CI_VAR` are removed. Remove `--ci`
  from a CI workflow that passes it, as the one in our setup example did, or the run exits 2. If a test of yours reads
  `KNOWLEDGE_ARCHITECT_CI`, set that variable in the workflow. A later version is meant to offer an option for
  what only CI needs again, in a more useful form.
- patch: the lines of the report changed. A gate's line also gives its duration and, for a failed
  command, how it ended. The report ends with a new line that starts with `gates ok` or `gates FAILED`. A script that
  compares whole lines has to follow. One that reads the exit code does not.
- major: the gates remove `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`,
  `GIT_ALTERNATE_OBJECT_DIRECTORIES` and `GIT_INDEX_FILE` from the environment of what they run, and so does `run_captured`.
  Git sets some of them for a hook and below `git rebase -x`. In a linked worktree, a test of yours that creates a repository
  then wrote into the index and the configuration of your own. If a command needs one of them, set it in its `envs`. A
  gate that runs `check --staged` in a pre-commit hook needs `GIT_INDEX_FILE`, and the README shows such a gate.

#### knowledge-architect-mutate

- major: the line of a verdict goes on with its evidence, as in
  `src/view.rs: caught, 1 of 14 tests failed: view::tests::loses_visibility`. A script that compared the
  whole line, or its end, now looks for `: caught, `, `: SURVIVED, ` or `: unmutatable here, `. There is a
  fourth form, `: no verdict, `, with exit code 1. The command under test writes to a pipe and no longer to the
  terminal, so Cargo shows no progress bar, and a command that wants a terminal fails.
- major: the command under test no longer receives `GIT_DIR`, `GIT_INDEX_FILE` and the other
  variables by which Git names a repository, as with the gates. If it needs one, set it within the command.

#### knowledge-architect

- major: this version changes how the record is written, where
  agents find their instructions and where worktrees live. Upgrade in this
  order. The entries below follow it and name their step.
  1. Read why old records and tests may be invented.
  2. While 0.12 still runs, clear the worktree pool, list what you will have
     to read again and save your edits of files we installed.
  3. Start a branch for the whole migration and merge it once, at the end. Move
     the pin there and repair the manifest.
  4. Adopt the new handbook with `setup`. It teaches the formats that the next steps
     need. `check` goes on to report only the old layout.
  5. Convert the layout, that is working documents, design, goals,
     principles, assumptions and grounding. Until then `check` stops early and
     shows only part of the work, and `generate` refuses. The step is done when
     `generate` works. In a trial scripts did nearly all of it, for a record with
     424 design subjects.
  6. Judge what the record says. This is the long part. `check` now lists
     the old files, the citations into them and the subjects without
     an internal heading in one run. Expect a long list. That trial left 1,900
     findings, and nearly all needed someone to read a text. For each, ask what a
     reader will learn from it, as the entry on records and tests below explains.
  7. Run `generate` and `check`. Squash the branch into one commit, then run
     `commits`. It checks the whole tree of each commit, so a commit for each
     part you converted would fail.
  8. Repair scripts and habits.

  `check` cannot pass before step 6 is complete, and `commits` fails on the
  branch until the squash. Ignore both there. Main stays on 0.12 meanwhile, so
  agree with whoever else works on the project what may still change on it.

  The mock projects your tests keep are records too. Bring each through the
  same steps, or its tests fail. Their text is the input of a test, so do not remove
  a sentence there because it teaches nothing. If an extension of yours reads files that the walk
  leaves out, give the new places of old material to its exclusions.
- major: (step 1) do not take records and tests written up to
  0.12 at face value. Our rules could produce arguments
  and tests that answer no real need. For a decision with no argument, rival
  or cost behind it, "such as a default approved in a batch", the recording
  skill said to "search for the arguments for and against it, its costs
  and its rivals, and record what the search finds".
  The development skill defined work as claims, "each with the test
  that could refute it". A record can then give a reason nobody had, and
  a test can guard a claim nobody relies on. Converting the format
  keeps both and makes them look current.
  Look for the owner's own words, incidents, measurements and defects
  that were repaired. Read them before the old record. The same argument in a
  record, a plan and a commit message may be one agent repeating itself.
  Drop an argument nobody can support instead of rewording it, and say
  so where a choice that matters was never weighed.
  For a test, ask which realistic mistake it would expose and who
  would notice. Find out why it was added before removing it, since an odd
  test can guard an old defect. A weak argument does not make the
  decision wrong.
  For any statement you convert, and any comment you meet in the code on the way, ask what a reader
  will learn from it before you bring its facts up to date. After step 4 the Record method has examples.
  0.12 also told agents to leave out what a developer could tell by reading the
  files. That was a mistake, since another reader may conclude something else or never think to look. It also
  left out the reasons of a choice nobody seemed likely to reverse. Useful reasons may be missing
  for that cause. Look at what was deleted from the record and from comments since your project moved to
  0.12, above all in the audits its notes asked for. A reason the files did not show may be in the message of the commit
  that made the choice.
  Records from before 0.12 have mostly the same flaws, probably with less accumulated. Versions 0.8 to 0.11 already asked to
  search for the missing arguments of a decision, and to leave out a rejected design when "any competent reader" could work out again why it lost.
  Judge them the same way, and look for lost reasons in the whole history of the record. Do not run the audits that the notes of 0.12.0 ask for, since they judge
  every design, rejected design and instruction by the criterion above.
  We believe the main cause was how rigid and procedural our instructions
  were. In our experience agents then apply the form of a rule where it was
  never meant to go, such as asking for a mutation of a configuration file. So look
  at your working practices and at the instructions you wrote yourself under
  those versions. Find out what each one protects. Change or remove one that
  protects nothing you still need.
  After step 4 the handbook page references/knowledge/recovery.md shows how
  to judge an argument and what to write in its place.
- major: (step 2) Git 2.43 or newer is needed on every machine, CI
  included. Ubuntu 24.04 has it. Debian 12 does not.
- major: (step 2) clear the worktree pool with 0.12 before you upgrade.
  You may have moved the pin to print these notes. Put the old pin back for step 2, or build 0.12
  elsewhere.
  The new version keeps its pool elsewhere and does not see the old one,
  which can take many gigabytes. Do this once for each clone, when no
  session is using it.
  1. Run `klarch worktree list` with the old version. It shows the slots,
     who holds them and the scratch directories.
  2. Copy the reports you want to keep out of the scratch directories.
     Move commits, edits and ignored files you want out of the slots.
     Item 4 below deletes the rest for good, so the owner confirms what to keep.
  3. Release the takes that are finished with `worktree release <take id>`.
  4. Run `worktree prune --unused-for 0`. It deletes the free slots and all
     scratch directories whose take has ended. It skips a slot that holds an edit, a file Git does
     not ignore or a commit of its own, and says why. Remove that one with `git worktree remove --force <path>` once
     you have looked at it.
  5. A feature worktree under .git/klarch/features/ stays usable, and you can finish its branch there. After the upgrade
     `transcript list --branch` finds the sessions of the new location only. To
     move one, create .knowledge-architect/worktrees/features/ and run
     `git worktree move` to a directory there named after the branch, with `+` for each `/`.

  If you have already upgraded, do the rest by hand, since the new `prune` leaves old files in
  place even where it prints `removed take`.
  1. Copy what you want to keep from .git/klarch/scratch/ and the slots
     that `git worktree list` shows under .git/klarch/worktrees/.
  2. Once nothing works in a slot, remove it with
     `git worktree remove --force --force <path>`. The second
     `--force` is for a slot that was never released.
  3. Delete .git/klarch/scratch/. Leave the other directories beside it, which the
     new version uses.
- major: (step 2) list what the new version will no longer
  read. `klarch tripwires` prints each tripwire with what it guards, and
  `klarch show rejected@<component>@<id>` prints a rejected design with every
  place that cites it. Keep the output for step 6. Also run `klarch check`. It
  reports the files of ours that you edited and files you added among them. Save
  those elsewhere. It cannot see files that Git ignores, so look for them with
  `git status --ignored .claude`.
- major: (step 3) give each component and location a one-line purpose. In
  `[project] components` replace each path string with an inline table
  such as `{ path = "io", description = "Read and write measurements" }`.
  Add a description to each location too. Keep register attachment lists
  unchanged, except that `rejected` and `tripwire` have to leave them.
- major: (step 3) the base of the history commands moves from `[history] base` to
  `[project] base`, and `check` reports a `base` in `[history]`, which has no effect any more: move the key to
  `[project]`, keeping its value. `[history]` holds no key. The library reads it as
  `Manifest::base` in place of `Manifest::history_base`. If you had none, declare the branch
  your work merges into, such as `main`, or the `origin/main` that the gates of 0.12
  compared with. The Contribute method then explains how to integrate with either. The handbook prints its commands with it.
- minor: (step 3) under `[commits] refuse-branch-shas = true`, `commits` refuses a citation by
  SHA of any commit of the branch of the newest commit it judges, `merge-base(<base>, <tip>)..<tip>`,
  whatever range it judges, where it refused only the commits of that range, and the option with
  no `[project] base` is a finding of the manifest: a project with the option on declares
  `base = "origin/main"` in `[project]`, the remote-tracking ref of the branch it merges into,
  named alike in every clone. A base that is empty, opens with `-` or holds whitespace is a
  finding of the manifest too.
- minor: (step 3) rename a component, a location or a register of yours that is called
  `design-area` or `design-group`. Both words are reserved now. The same holds for
  `grounding`, `work`, `principle` and `assumption`, as described below.
- major: (step 3) the command `worklist` is gone, with the record search it served. Remove it from skills, scripts and
  Rust code, and `search-whole-for` from register declarations. The Investigate method says how to search. If a register has
  to be read whole in some case, say so in your project's investigation method.
- minor: (step 3) give `knowledge-architect`, `knowledge-architect-gates` and
  `knowledge-architect-mutate` the version of `checker-version`. `check` now reads them in
  Cargo.lock, with `knowledge-architect-testing`, and reports one that differs. An older
  gates library can lack a gate, and the run still passed. `check` tells you only
  once steps 5 and 6 are done, so change all of them with the pin. If you need
  another version on purpose, list Cargo.lock under `skip-files` in `[walk]`.
  Extensions then do not receive that file.
- major: (step 3) `cli::locate_typed`, `cli::history` and
  `cli::history_without_manifest` are gone. `cli::Embedding::dispatch` does what a binary
  used them for, and a later command that needs no project will ask for no change in your
  code. A binary written after the example of 0.12 changes in three steps.
  1. Before the `match` on the parsed command, build
     `let checker = [own];` and `let embedding = cli::Embedding::new(&libraries, &packages, &checker);`
     from the values the binary already has.
  2. Replace the arm of `cli::Command::Init`, the arm of `cli::Command::History` and the call of
     `cli::run` by one arm,
     `Commands::Check(command) => embedding.dispatch(command, &mut extensions),`.
  3. If the binary has commands of its own that read the project, call `cli::locate`,
     `cli::refuse_a_foreign_build` and `cli::refuse_another_version` for those alone.
  In the xtask that `init --rust` wrote with 0.12, build the `embedding` in the arm `Command::Klarch`. Then replace the whole
  `match command` there, so that the line reads `let outcome = embedding.dispatch(command, &mut []);`.
  The crate documentation shows the whole program. A binary that calls `cli::init`,
  `cli::locate` and `cli::run` itself still compiles.
  Dispatch also gives it `mutate` and `history` in repositories without a manifest.
  Until this is done your binary does not compile and cannot print these notes. Each of our packages holds its own as CHANGELOG.md, which you can read
  where `cargo fetch` put it, under `registry/src` in Cargo's home directory. Start with the one of `knowledge-architect`.
- major: (step 3) from the moment the pin moves, releasing a slot gives up everything in it except
  `target/`, without a warning. The next take or `prune` deletes it. In 0.12 both skipped a slot with an edit or
  a commit of its own, and a take left ignored files in place. Put work that
  has to last on a branch and findings in the scratch directory. If your agents
  relied on an ignored file in the slot, such as `.env`, have them create it after each take.
- major: (step 3) `cli::Command` has the new commands `generate`, `migration`, `mutate`, `partition` and `setup`. If your binary
  flattens it, as in our example, and has a command of the same name, rename or remove yours. It still compiles, but a debug build stops with
  "command name `...` is duplicated". Your own `mutate` can go, since `klarch mutate` does the same.
- major: (step 3) a few more changes meet an extension in the library. `extension::Inputs` no longer has `installed` and
  `shipped`, and `Manifest::required_documents`, `Model::frozen` and `Model::set_frozen` are gone, since we install no files under
  .claude/ and no plan has frozen parts any more. Remove what used them. `Finding` has the new variant `Versions`, for which a `match`
  that lists every variant needs an arm.
- major: (step 4) preview `setup --handbook` in place of
  `install-agent-skills`. Review the ownership transfer, then add `--apply`.
  AGENTS.md says that the titles of the goals are missing until you have converted
  them in step 5 and run `generate`.
  Commit AGENTS.md, .knowledge-architect/handbook-src/ and the generated
  .knowledge-architect/handbook/ directory. Later you edit the sources and run
  `generate`, which works again at the end of step 5. The generator retires unlisted
  handbook files. The text of an earlier AGENTS.md is now in
  handbook-src/introduction.md. Move what workers also need to handbook-src/project.md.
  Keep local
  information ignored, with the lines /.knowledge-architect/local.md
  and /.knowledge-architect/worktrees/ in .gitignore. After step 5, check in each harness that
  a new session receives AGENTS.md.
- major: (step 4) if your work reaches the main branch through pull requests or another host, replace the integration procedure
  before an agent follows it. With `base = "origin/main"` the Contribute method pushes straight to that branch. Write your procedure in
  .knowledge-architect/handbook-src/integration.md and add `integration = "integration.md"` under `[replace]` in methodology.toml
  beside it. The handbook page references/handbook.md says what it has to cover.
- major: (step 4) add /.knowledge-architect/worktrees/ to the root `.gitignore` of
  every project, including test fixtures and projects with no agent harness. Keep the
  directory ignored after all rules apply. For a nested project add the line at the
  repository root too. New slots, scratch directories and feature worktrees live under
  that directory in the principal checkout. Use the paths printed by `klarch worktree`
  in scripts that assumed a path under Git's common directory. Each scratch directory is an
  empty Git repository, so that Git run there does not reach your checkout.
- major: (step 4) remove what an earlier version installed under
  .claude/. `setup` leaves it in place. Stage the deletions here and in the
  following steps, since `check` reads Git's list of files.
  1. Delete the entries starting with `knowledge-architect-`
     directly in .claude/agents/, .claude/skills/ and .claude/workflows/, and
     the directory .claude/knowledge-architect/. Keep the new directory
     .claude/agents/knowledge-architect/. Two of the old agents, the
     spec-first and the transcript reviewers, share a name with a new one.
     Claude Code would load either without saying which.
  2. Remove the first line of CLAUDE.md, which imports PRIMER.md. Copy what
     else it says to .knowledge-architect/handbook-src/. Delete the file at the end
     of step 5, once `generate` has put your text into AGENTS.md. Until then it is what
     gives your instructions to a new session.
     Claude Code reads no AGENTS.md beside a CLAUDE.md, unless that file
     imports it with a line `@AGENTS.md`.
  3. Move each machine's CLAUDE.local.md to .knowledge-architect/local.md.
     It hides AGENTS.md too. Check that Git ignores the new path first.
  4. In your own skills, agents and CLAUDE.md files, remove the `##<slug>` at the end of
     headings. `check` would report each as a slug that defines nothing.
  5. Components no longer have a CLAUDE.md of ours. Move what such a file says to the
     component's README.md or to its design, then delete it.
  6. Remove the globs of these files from `[walk.citation-free] entries`, or `check` stops at them.
- major: (step 4) `generate` publishes an agent for each worker role
  in .claude/agents/knowledge-architect/ and, if `[agents] harness` lists
  `codex`, in .codex/agents/knowledge-architect/. Commit these files and
  keep Git from ignoring them. Git cannot look inside an ignored directory.
  If you ignore .claude/ as a whole, ignore its contents instead and add
  an exception for its agents directory. A role of your own gets an
  agent under its id. Set `agent` beside the id if that name is taken. Move anything of your own out of these two
  directories first, since generation deletes files it did not produce.
- major: (step 5) move your specs and milestones to docs/work/.
  A directory there is a working document. It accompanies
  one undertaking and can hold a survey, an assessment, a plan or all three.
  Nothing asks you to say which, and you organise it as you like.
  `check` reports docs/plans/ and the old citations until they are gone.
  1. Inventory the specs and milestones that continue and what cites them,
     including the inputs of your extensions.
  2. Create docs/work/<id>/ for each. The identifier has at least two
     lowercase words joined by hyphens. Move the old directory intact into
     material/previous/ there, where nothing checks its old citations.
     Do not rename specs/ or milestones/ itself, which would make one
     document of all it holds.
  3. Give each working document a README.md with a level-one title, purpose,
     progress, remaining work and links to the old evidence. Keep current
     instructions in authored Markdown outside material/. End a heading that
     another working document needs to cite with two hash signs and a slug in
     backticks. The sections and kinds of threads that 0.12 required are gone.
  4. Remove docs/plans/ with the specs and milestones that are finished.
     Git keeps them.
  5. Update the citations.

     | 0.12 | Now |
     | --- | --- |
     | `spec@plans@<id>`, `milestone@plans@<id>` | `work@<id>` |
     | `spec@<milestone>@<slice>`, `thread@<plan>@<slug>`, `argument@<plan>@<slug>` and the other parts of a plan | `work@<id>@<slug>` from docs/work/, `work@<id>` elsewhere |
     | `klarch show register@plans@spec`, `klarch show register@plans@milestone` | `klarch show register@work` |
     | `path@plans@<path>` | `work@<id>`, or a relative link between the files of one working document |

  If docs/plans/ holds something else in your project, declare a location
  there or list it in `[walk] skip-dirs`. If a component or a register of
  yours is called `work`, rename it. A register cannot keep its entries in the
  root's docs/work/ either. The words `plans`, `spec`, `milestone`, `thread`
  and the like are free for your own registers and components.
- major: (step 5) move design to docs/design/ in each component, with
  a README.md map at every level. Give subjects level-two headings ending in
  `subject:<id>` and at least one internal heading each. The checker README
  shows an example, and so does the recording method in the new handbook. One area for a
  component is enough at first. A subject without an internal heading is a finding of
  `check` and hides no other, so you can add these as you read each subject.
- major: (step 5) move each goal heading from level two to level three
  in every project, including test fixtures. Keep the slug. Move any
  headings within each goal one level deeper. Level two is available for
  optional groups. Check the complete set of goals after migration.
- major: (step 5) Grounding is now built in. Rename conflicting custom
  registers or citation kinds (`grounding` and `grounding-area`). For
  existing docs/grounding/ directories, add a README.md with a title
  and a bullet naming each immediate area in reading order. Give area
  files level-two subjects with trailing identifiers such as
  `subject:missing-samples` and an internal heading each. Move raw
  material under material/. See the recording method for an example.
  A component without the directory has no grounding yet, which is fine.
  Reserve bullets starting with `relies-on` for declared premises.
  Use them in subjects of design, of grounding or of a register you declare
  with `shape = "subject"`, and outside maps and area introductions.
- major: (step 5) Replace custom `shape = "directory"` declarations
  and their `carries` lists by hand. For a collection of explanations,
  declare one `shape = "subject"` register and turn the entry directories
  into areas. List children in each README.md and give each level-two
  subject a unique identifier and an internal heading. Update citations
  to use the collection's anchor. Where names need separate namespaces,
  declare locations and attach the relevant opt-in register to each.
  Check references after moving the files and review their meaning.
  In the message of the final commit, describe retired entries in prose and
  cite the new entries. The checker cannot resolve citations against
  a parent tree that uses the retired shape.
- major: (step 5) retire generated register indexes with
  `klarch migration registers --apply` before you edit the entries. Replace links
  to those listings by the command that lists the register now, `klarch show register@<component>@<register>`. File and work registers need no introduction or
  placeholder directory while empty.
- minor: (step 5) Move heading definitions out of raw HTML and metadata
  blocks. Review affected records for missing entries and references
  that now resolve differently. A line must open a Markdown section
  to define a heading entry. At the start of a file, paired dash or
  plus delimiters can open metadata. Within the body, a dash underline
  can now expose an unsupported heading. Insert a blank line before a
  thematic break or use a hash-prefixed heading.
- major: (step 5) Move principles and shared assumptions into the design
  subjects that explain them. Use level-three headings ending in
  `principle:<id>` or `assumption:<id>`. Reserve both kind names.
  Describe applicability in prose. If no subject explains one, make a subject for it.
  Leave a reliance list at the end for step 6. Inspect both single files and
  any docs/principles/ or docs/assumptions/ directories, including their
  introductions. Move originals aside before generating docs/principles.md
  and docs/assumptions.md. Check both readings and incoming citations.
- major: (step 6) rejected designs and tripwires have no register of
  their own any more, and `klarch tripwires` is gone. Read each entry before
  you delete it, with the list from step 2 beside you. Where somebody could propose the
  design again, explain in the design subject it competed with why it was
  set aside. Where what a tripwire watches for could still happen, say in
  the subject it guards what would show it. The handbook page
  references/knowledge/recovery.md helps to judge an argument, and what to write
  if you find no reason. Then delete the file.
- major: (step 6) declare what a subject relies on with a bullet at the
  point of use, such as ``- `relies-on` `design@<component>@<id>` ``. Both parts
  stand in backticks. A line such as `- relies-on: ...` declares nothing and `check`
  accepts it as prose. Replace each old reliance list that way, and only after reading it. Declare a
  reliance only where a change to one text would make you reconsider the other.
- major: (step 6) introduce each issue in prose immediately after its title.
  Move the old Summary text there and keep useful further sections. Keep
  any Supplement last.
  The defaults are `defect`, `observation`, `question`, `opportunity` and `task`.
  Reconsider old `todo`, `deferred` and `design` entries individually. Reserve
  `task` for intended work and retain timing constraints in prose. Explicit
  kind lists continue to replace the defaults.
- minor: (step 6) an issue entry whose level-two `## Supplement` is followed by a heading of
  level two or one is a finding of `check`. Rename any unrelated heading of that name
  written before this version, such as to `## Supplement notes`, so the entry reads as it did.
- major: (step 6) replace pointers to our former skills, agents and
  workflows, which `check` reports, with the handbook's methods or with words.
  The citation kinds for skills, agents and instructions are gone for your own files too. Cite such a
  file by its path, for example `path@<location>@skills/<name>/SKILL.md` from a location that holds it. A
  skill of yours that extended one of ours may serve better as an addition to a handbook method. See
  references/handbook.md.
- major: (step 6) there are no skills to call by name any more. Ask for the work in words, and the agent opens the method that
  AGENTS.md lists. `check` cannot see your personal instructions, such as ~/.claude/CLAUDE.md. If they name our skills, replace the names there.
  - design and bounded-work are now the Design method, decision-recording and issue-tracking are Record, development is Implement,
    planning and plan-execution are Plan, project-audit is Assessment and agent-configuration is Author.
  - goal-setting is the reference on foundations and component-creation the one on architecture. Setup and retrospective are references too.
  - The retrospective intake has no successor.
- major: (step 7) describe in words what the migration retired, in
  the message of the final commit. A citation in backticks of an old entry
  resolves neither in the new tree nor in the old one.
- major: (step 8) replace `klarch index` with `klarch generate`, including
  for `--staged`, in scripts and in Rust code that names `Command::Index`.
- major: (step 8) Remove `--rust` from `klarch init` commands. Rust is
  now the default. Add `--docs-only` to keep creating just the handbook
  and records, including inside existing Cargo projects. New repositories
  start on `main` without a commit. Existing maintenance crates stay unchanged.
- major: (step 8) `klarch init` no longer takes `--command`. If a script
  passes it, drop the option. After `init`, set `command = "<your command>"`
  under `[project]` in knowledge-architect.toml and run `generate`, which
  puts it in the handbook. Without that line the command is `klarch`. The
  Rust files that `init` writes set it to `cargo klarch`. Existing projects
  keep their line.
- minor: (step 8) `init` writes /target to .gitignore in every project,
  since `klarch worktree` refuses a project without it. In an existing
  project without Rust, add the line yourself before you use that command.
  A component at or under target/ is refused with `--docs-only` too.
- major: (step 8) `init` and `new-component` refuse a file or a component
  that Git ignores, before they write anything. Until now `init` could
  report success for a manifest that no clone would contain. For a trial in
  an ignored directory, pass `--vcs git`. A trial with Rust needs a place outside every Cargo project.
- major: (step 8) `new-component` needs `--description "<purpose>"`, and `init --component` takes
  the purpose after the directory. The path of the project then has to be given too, such as `.`. Change a script or a skill that calls either.
- major: (step 8) `worktree take` no longer accepts a kind of slot. Write
  `--agent <name>` where a script wrote `--agent <name>=<kind>`. It no longer
  prints a number of build jobs either, and `--json` has neither `kind` nor
  `jobs`. If building several slots at once exhausts the memory, build them one after
  the other before you start the agents, with the command the agents will run.
- major: (step 8) `transcript show --redact` refuses a `redact.toml` with a key
  it does not know. It used to print a warning and then the text, with the
  term you meant to hide still in it. The keys are `terms` and
  `paths-outside-project`, outside any table. Correct a file that is refused.
- major: (step 8) `history reword` refuses, exit 1, a new message that is not valid UTF-8, which
  it wrote as given: a script that hands it message files in another encoding converts them to
  UTF-8 first.
- major: (step 8) `history squash-scattered` refuses, exit 1, a message its commit's `encoding`
  header would misread, which it wrote as given: a `--message-file` that is not valid UTF-8 or
  that goes to an anchor of another encoding, and text that is not plain ASCII taken from a commit that
  declares another encoding than the target. A script converts its message files to UTF-8, and
  gathers commits of two encodings at an `--anchor` that declares UTF-8, with a `--message-file`.
- minor: (step 8) under `[commits] refuse-branch-shas = true`, a base that names no commit, or
  that shares no history with the tip, refuses the run, exit 2, where it judged a shortened range
  and could pass: a CI job that runs `commits` with the option on fetches the whole history of the
  base and the branch, as `fetch-depth: 0` of `actions/checkout` does.
- minor: (step 8) `transcript list` prints the 20 sessions active most
  recently, newest first, and says how many there are. It leaves out those
  without a message from the owner. Add `--limit all --agent-runs` where a
  script or procedure needs every one. `--before <date>` reaches
  older sessions.
- major: (step 8) the Rust types that hold a command's arguments, such as
  `cli::CheckArgs`, are no longer part of the promised interface. They can
  change in any release without an entry here. A binary that parses
  `cli::Command` and hands it on whole needs no change. Code
  that builds such a value can parse a command line instead. `cli::run` no
  longer looks for contradicting options, which only a parse refuses.
- major: (step 8) three commands change their exit code when they find nothing or have nothing to do.
  Look for scripts that read it. The rule is that a search exits 1 when it finds nothing, that an empty list or
  nothing to do gives 0.
  - `klarch issues`, alone or with one anchor, exits 0 instead of 1 when there is no issue. With a text or `--kind` it is a
    search and still exits 1. It exits 2 for a kind that does not exist, for a group that no issue is in, for an anchor alone that never holds issues, and when no issue can be
    listed because of an unusable file name.
  - `klarch history squash-scattered --fixups` exits 0 instead of 1 with nothing to fold.
  - `klarch history move-commits` exits 0 instead of 1 when the commits are already in place, whatever the state of the working tree. It still refuses when HEAD is on no branch, as during a rebase.
  The README has the code of each command under "Exit codes".
- minor: (step 8) `commits` refuses a range that a shallow clone cuts short, and one without a
  start, such as `..HEAD` from an empty variable. Both passed without judging every commit. If your CI
  runs into it, fetch the whole history, as with `fetch-depth: 0`.
- minor: (step 8) `issues` no longer prints the date of the last change, and says how many rows there are. It no longer pads
  the id and the title.
- patch: (step 8) `history reword COMMIT --message-for OTHER FILE` is refused.
  Before, it reworded only the second commit and said nothing of the first.
- major: (step 8) in a Git repository inside a project, every command that needs a
  project refuses with exit 2 if that repository has no manifest. Before, it read or changed the
  project around it. `commits` could say `PASSED` about a commit of the outer project. This includes a submodule. Run
  the command in the project itself, or give the inner repository a manifest with
  `klarch init`. `history` and `mutate` still run there. `cli::locate` refuses in the
  same way.
- minor: (step 8) `klarch history backups` drops a backup by age or by name
  even when nothing else holds its commits. It used to refuse. Before
  you run `--older-than <n>d --apply`, read the list for a branch you may still
  want. A rewrite that succeeds now prints the command that drops its own backup. Run it once you
  have checked the result.

### New features

#### knowledge-architect-gates

- minor: the last line of the report names the gates that failed and those that did not run. A report without
  it comes from a run that was stopped.
- minor: a run accepts a pipe as its output. It used to exit 2 there, which also refused every
  run started by Codex. A shell without `pipefail` reports the exit code of the last program of a pipeline, so read the
  last line of the report or run the gates alone before a push.
- minor: before a merge, the gate `clean` names the ignored files in the places where Cargo looks for
  sources and tests. It still passes. The commit lacks such a file, and a build elsewhere fails if it needs it.
- patch: the report of failed tests no longer names the wrong test binary, and it shows causes
  it used to drop, such as a stack overflow, or any failure under `CARGO_TERM_COLOR=always`.
- patch: the logs of an earlier run are removed at the start, so a gate that did not run has no log.

#### knowledge-architect-mutate

- minor: a run no longer calls a mutation caught or surviving where it cannot
  know. It gives no verdict if a signal ended the command, or if the file did not hold the mutant any more when the command
  ended. `cargo test` or nextest that selects no test is refused before the mutation is applied.
  Look at the evidence beside each verdict. It names the failed tests, or shows the first error and the
  last line of the output, as with a full disk. It also says if the output was cut short because
  nobody read it, since a failed test may then be missing.
- minor: Ctrl-C and SIGTERM put the file back. Before, the mutation stayed in it without
  a word. This also works while a pager or another reader of the output has stalled. `mutate restore`
  is still needed after SIGKILL or a closed terminal. It now also repairs a file that a full disk cut
  short while it was being restored.
- minor: in a project below the top of its repository, the printed `git apply -R` takes out a mutation made with
  `--patch`. It could do nothing and succeed, so that the next printed step dropped the only copy of the original.
  It leaves the line endings of the file alone on Windows too.
  The command also works for `pkg/pkg/m.py` in a project `pkg`, where Git looked for another file.
  `--file ./src/view.rs` and a file with a space in its name now work with a patch.
- minor: a refused `--replace` prints the lines on which the text occurs, and `--replace` and `--with`
  take a value that begins with a dash. Where another file of the same relative path could be meant, the run says which one it takes.

#### knowledge-architect

- minor: `init` ends with what to do next. It also says when a
  CLAUDE.md in the project or above it keeps Claude Code from reading
  AGENTS.md. A run that breaks off leaves nothing that passes for a
  project, and says how to go on without losing a file of yours.
- minor: `init` writes `base` under `[project]`. It takes the default branch
  of `origin` if the clone knows it, and otherwise `main` or the branch it finds. The
  gates it sets up compare with that key. Those of 0.12 compared with
  `origin/main` whatever the manifest said. To let an existing project follow
  the key, first set `base` to the branch your gates compare with today, such as
  `origin/main`. Without that step they would silently compare with your local
  `main`. Then replace the second argument of `rust_project` in
  xtask/src/main.rs. With `let manifest = cli::locate().ok();` it is
  `manifest.as_ref().and_then(|m| m.base()).unwrap_or("main")`.
  A manifest that cannot be read gives `main`, so the gates still run
  and `check` reports it.
- minor: a `klarch` built from another checkout of the same
  repository is refused only by commands that judge the project or write into
  it, such as `check`, `commits`, `generate` and a move of commits.
  `show`, `issues`, `transcript`, `worktree` and the others that read now run. A program
  with commands of its own can leave out `cli::refuse_a_foreign_build` where a
  command only reads.
- minor: use `klarch mutate run` and `klarch mutate restore`
  without a documentation manifest. Paths and commands start at the root of the project, as with
  `cargo x mutate`, and at the top of the Git worktree where there is no project.
- minor: `transcript show --redact` catches more, above all with
  `--tools`. It now replaces a path after a line break in a tool call, Windows paths
  in one, several addresses with no space between them, a term that contains a
  home path or an address, another user's home with nothing behind it, and a path
  that ends a sentence. With `paths-outside-project` it also finds `PATH=/opt/acme`.
  The last line says what was not looked for.
- minor: `worktree prune --slots-only --unused-for <days>` removes
  old free slots and leaves every scratch directory, so an agent can recover
  disk space without risk to a report. `--dry-run` shows what a prune would remove,
  with sizes. On Linux a prune leaves a slot where one of your programs still works, and names it.
- minor: on Linux `worktree release` warns on standard error about your programs that still work in a
  slot, with their number and command. It releases the slot all the same and exits 0. It
  says so where it cannot see every program, as in a sandbox or on another system.
- minor: use Codex beside or in place of Claude Code. List it in `[agents] harness`. AGENTS.md and the agent for each
  role then reach both, and `transcript` reads the sessions of both.
- minor: `klarch show register@<component>@<register>` lists the entries of a register with their titles, which index.md used to
  do. `klarch show 'register@*@<register>'` counts them in each component. `klarch show principles` and `klarch show assumptions` print those of
  the whole project.
- minor: `klarch partition <register>` divides the entries of a register into as many balanced portions as `--partitions` says,
  such as one for each agent that reads. `--anchor` and `--heading` narrow it, and `--bodies` adds the text.
- minor: `commits` with no range judges HEAD alone, the commit just made, and
  `commits --base <rev>` overrides `[project] base` for the branch whose SHAs it refuses.
- minor: `show --without-supplement <ref>` prints an issue entry up to its
  `## Supplement`, then one line giving the words it omits, every reference they hold and the
  command that prints the entry whole.
- minor: AGENTS.md lists the titles of the goals with their
  citations, so that agents can notice a goal they had no reason to look
  for. Run `generate` after adding, renaming, moving or removing a goal.
  `check` reports an AGENTS.md whose list is out of date. The list adds
  100 to 130 bytes per goal in our projects to a file that Codex reads up to 32 KiB
  by default.
- minor: `show goal@<id>` starts with the opening of the goals
  and the introduction of the group around the goal. A condition stated there
  governs the goal too. `show register@goal` shows the same introductions
  between the titles. Both also apply to heading registers a project declares,
  and `partition` gives each portion the introductions of its entries.
  Entries of a register split into several files follow the order in which its
  README.md links them.
- patch: `show` on a file finds the citations written for every
  component, as `path@*@<path>`. Before, it could answer that nothing
  referred to the file. Showing such a citation lists the components
  that have the file.
- minor: `show` with `--tag warning` or `--tag implementation-gap` lists the marked
  headings of a design register, of every component's with `*`, or of a design area. Add
  `--bodies` to read each matching subject whole. `--tag warning` also works on a register
  you declare with `shape = "subject"`.
- minor: keep your project's own explanations, such as how you
  read a specification, in a register with `shape = "subject"`. A design can declare
  that it relies on one, and `show` lists those designs when you are about to change it.
  An explanation can carry `tag:warning`. The inventory of such a register and of grounding
  shows internal headings. The handbook page references/handbook.md
  helps you choose a shape and explains how to show a status such as `ambiguous`,
  which a file register keeps in its metadata. With a `discovery` table the register gets a row of its own in AGENTS.md. Entries that keep the register name and their
  identifiers keep their citations.
  A register with `shape = "heading"` works as before. We intend to retire that shape for
  explanations in a later release, so avoid it for a new collection. File registers
  stay for independent documents such as issues.
- minor: `transcript show --conversation` prints the exchange
  between owner and agent, without the reports, notifications and
  summaries inserted around it. It ends with a count of what it left out.
- patch: `init` and `new-component` finish their work when nobody reads their
  output. Before, `new-component ... | true` left AGENTS.md out of date.
- patch: if a manifest pins another version and cannot be read, the message names the two
  versions first. Before, an older program only reported an unknown field.
- patch: help fits the width of the terminal, and the list of commands shows one
  sentence for each. The page of `show` explains what REF can be. In a binary of your own
  the option pages wrap too. Set `max_term_width` on it if you want a limit.
- minor: `klarch history move-commits` no longer stops when a
  renamed file or a change that is partly upstream alters the patch of a commit.
  `git rebase` accepted these. The result is still compared with the files at HEAD
  after reordering or folding.
- minor: `klarch history squash-scattered --fixups` can fold a
  fixup that repairs what kept the generated files from being written, such as
  a malformed changelog line.
- patch: `worktree list` names the directory that holds the slots.
- patch: `transcript` reads one history file at a time. Listing
  a project with 4 GB of transcripts took 12.9 GB of memory and now takes 1.1.
- patch: the finding on a generated file of an extension gives the `generate` command before the extension's own
  text. If your extension's `action` names that command, take it out. A link into another working document is told to become `work@<id>`.
- patch: `check` accepts a patch release that skips a patch number. A release without an entry has no section, and the
  next one was reported as wrong.
- patch: `check --staged` works in a hook below `git --literal-pathspecs`.
- minor: `transcript show <session>/<agent>` prints one agent,
  by the name `transcript search --subagents` gives it.
- minor: `transcript search <regex> --session <session>` searches one
  session, or one agent as `<session>/<agent>`, by any name that `transcript show`
  takes. An empty answer says that the others were not searched.
- patch: `transcript show` no longer parses every session to open
  one, except for a name it cannot settle that way. A Codex session
  still takes all files of Codex.
- patch: An empty answer of `transcript` says what was not
  searched and which option adds it. An empty result does not
  show that nobody said something. After `search --role owner` it names the
  other labels that the owner's words can carry.
- patch: A transcript that cannot be read no longer hides all
  others. The header names each file that failed, with the reason.
- patch: `transcript` asks to report a new kind of line only
  where it could hide a message or its author. It counts the others in one line.
  A session that is still running asks for no report either.
- patch: `transcript show` marks a text that the harness cut where it
  is printed, and counts the others in one line. The header of a short range used to name every cut
  of the session. `transcript list` counts the files of agents without reading them,
  so it takes a fraction of the time.
- minor: Errors that Claude Code writes in the agent's place, such as
  a usage limit, have the label `injected api-error` and are no longer the
  agent's words. The owner's messages copied to an agent have the label
  `injected copied-message`. A prompt from a program, such as `claude -p`, is `unattributed` and no longer `unlabelled`.
- minor: an extension reads the harnesses a project lists with
  `Manifest::harnesses`.

#### knowledge-architect-testing

- patch: the crate documentation says which four files a mock project needs, and its example
  compares the findings of your extension alone. The earlier example expected a report with no finding, so
  a release that changed a handbook page could fail your test with nothing wrong in your extension.

### Workflow

#### knowledge-architect-methodology

- major: Complete refactor of the documentation structure,
  instruction delivery and development methodology. Agents choose more themselves and no longer follow the fixed
  forms of 0.12, such as the sections "Decided" and "Met outside the task", the offer of a retrospective in every session, the
  review of every plan or a mutation for every claim. If you want to keep one, ask for it in your project's introduction.
- patch: Someone independent answers each question the work raises, once, before
  integration. Each question gets a reviewer of its own, except in a very small
  change. An ordinary fix takes about four agents, and the session tells you when it sends fewer. Reviewing a plan
  or a repair is left to judgement.
- patch: A session launches agents of its own harness without asking. It asks before launching more than
  about ten at once, and for workers with a separate bill. If your project's
  instructions discourage launching agents because of their cost, look at them again. Agents
  may otherwise do a review or an investigation themselves.
- patch: Agents record a design once it is agreed, even before it is built, and mark what the software does
  not do yet with `tag:implementation-gap`. In 0.12 it stayed in the plan. Do not read a design as proof that the
  software does it.
- patch: The design method explains why "nobody uses it" is an argument for
  removing a feature and not enough to conclude. During your migration, ask what a feature
  was for and whether anyone was told about it before you drop it.
- patch: Agents ask what a reader will learn from a statement when they write it and again when
  they find it out of date, in the record, the methods and comments in the code. They used to correct the
  facts of sentences that taught nothing. The Record method has examples, and warns against dropping
  something because a reader could work it out from the code, as 0.12 asked.
- patch: The methods explain how agents become more autonomous in a
  project. Answers of the owner that are recorded need not be asked for
  again. If you know facts about your users
  that only live in conversations, a migration is a good moment to record them.
- patch: AGENTS.md says what to do when following a rule makes the work
  worse. Quality comes first, and only the owner can set an essential responsibility aside.
  The Author method explains when a firm rule helps and how agents overextend one. Look at the
  rules your project wrote for itself with both in mind.
- patch: The setup reference lists in one table what a project has to
  arrange. Go through it when you upgrade.

## 0.12.0

### Migration

#### knowledge-architect-gates

- major: the flag `--require-rebased` of `GatesArgs` is removed; `--merge-ready` takes
  its place, the run before a merge, and the field `GatesArgs::require_rebased` is renamed
  `merge_ready`: a value built with its fields named renames it. A command that passed
  `--require-rebased`, such as a CI workflow's, passes `--merge-ready` instead, and is run as
  `cargo --locked x gates --merge-ready`. Under it the run passes `--locked` to every gate that
  resolves dependencies, and the recommended list `rust_project` also requires a clean tree, so a
  CI step that writes a file no ignore rule covers into the checkout before the gates fails the gate
  `clean`; a project whose ignore files, and the clone's `.git/info/exclude`, do not cover `target/`
  adds the rule `/target/`, since the run writes its logs there before `clean` reads the tree.
- patch: the example of a maintenance binary in the crate documentation writes its
  message with `writeln!` on `std::io::stderr()`, its error ignored, where `eprintln!` panicked
  with exit 101 on a stderr whose reader has closed: a binary whose main copied the example's
  `eprintln!` changes that line likewise, with `use std::io::Write as _;`.
- major: a `Gate`'s command moves into its new field `check`: a value built with its
  fields named wraps `program`, `args`, `envs` and `resolves` in `Check::Command { .. }`, and renames
  `rebased_only` to `merge_ready_only`.

#### knowledge-architect

- major: a finding is an enum, `knowledge_architect::Finding`, whose variant `Custom`
  is the one an extension builds, and phases 1 to 3 return a `ModelFinding`, its variant `Custom`
  likewise. An extension builds a finding as `Custom::at(CHECK, NAME, file, line, what, action)`,
  `Custom::in_file(CHECK, NAME, file, what, action)` or `Custom::new(CHECK, NAME, source, what,
  action)`, then `.into()`, `CHECK` its check's name and `NAME` its kind of finding, in place of
  `Finding::at`, `Finding::in_file` or a struct literal, which are gone. It reads a finding through
  `path()`, `line()`, `fix()`, `custom()` and `texts(&Default::default())` in place of the fields
  `file`, `line`, `what` and `action`, which are gone. `Manifest::complaints`,
  `Manifest::pin_complaint`, `Resolution.complaints`, `normalise_list` and `normalise_one` hold or
  take `ModelFinding` in place of `Finding`; `ExtensionReport.findings` and the return of
  `Prepared::check_message` keep the name `Finding` and hold the enum.
- major: `document::Trouble` is an enum of the causes a document cannot be parsed, with
  `texts()` in place of the fields `what` and `action`, and no `new` and no `Default`.
  `Model::push_unreadable` takes a `Trouble`, and `Model::push_not_utf8` is gone: call
  `push_unreadable(rel, Trouble::NotUtf8)`. The reason of `CargoTrouble::Unreadable` and the row of
  `CargoTrouble::KeptOut`, reached through `Model::changelog_crates`, are typed values: call
  `to_string()` where a `String` was read.
- major: the text of a finding, what `texts` returns and what the binary prints of it,
  is internal: it changes in any release with no entry. An extension's tests compare findings by
  their variant, their source and, for an extension's own, the `check` and `name` of its `Custom`,
  never by their text. Of what `klarch` prints, the exit codes and the last line of `check` and of
  `commits`, `PASSED: …` or `FAILED: …`, are the interface; every other printed form is internal. A
  script that reads one of them reads it at its own risk, or calls the library.
- major: `check --fix` writes only after a full check, from the fixes its findings
  carry. Over a tree whose phases 1 to 3 find anything it writes nothing, the installed files
  included, and exits 1: run `install-agent-skills` to repair the installed set there. A refusal of
  `--fix`, an extension whose preparation fails among them, exits 2 having written nothing.
- major: `index` and `check --fix` refuse, exit 2 and writing nothing, a generated file
  one of whose directories is a symbolic link, where `index` wrote through it: replace the link by
  the directory.
- patch: a command that could not run exits 2 where its stderr is a pipe whose reader
  has closed, where it panicked with exit 101, and no message of a command to stderr panics there.
  The example of a binary that registers an extension, in the crate documentation, writes its
  message with `writeln!` on `std::io::stderr()`, its error ignored: a binary whose main copied the
  example's `eprintln!` changes that line likewise, with `use std::io::Write as _;`.
- major: `init` without `--rust` refuses, exit 2 and writing nothing, a `.gitignore` at
  PATH that is a symbolic link, a directory or text that is not UTF-8, as `--rust` already did:
  make it a regular file of UTF-8 text before running `init`.
- major: `worklist --out` reads the selection of the record its seeds give, not the
  whole record: the seeds, every entry that cites a seed and every entry a seed cites but a goal
  or a principle, the `rejected` entries their heads cite and the issues and tripwires citing those heads, each
  `--pull-in` alone, every entry of a declared register whose `search-whole-for` names a Component
  the work touches, every goal, and every principle whose `**Constrains:**` list names `*` or a
  Component the work touches, or that is a seed or a pull-in. A run with no seed and no pull-in
  grades the goals, those principles and the entries of the registers a `search-whole-for` rule
  selects alone; a run that needs every entry graded gives each as a `--pull-in`. `--verify` and
  `--left-out` refuse a work list whose
  snapshot opens with no account of the search, one an earlier version wrote: run `--out` again.
- major: `WorklistArgs` gains the fields `titles`, `left_out`, `pull_ins`, `planned` and
  `components`, and `Command::Worklist` holds it boxed, `Command::Worklist(Box<WorklistArgs>)`; a
  program that builds the value names the fields and boxes it.
- major: `[history]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that registers a top-level table `history`
  no longer receives it: every run reports "[history] is missing, and an extension this binary
  registers reads it", and a `[history]` holding a key other than `base` fails the parse of the
  manifest. Rename the extension's table.
- major: `check` reports a `[changelog] assembled` path and a `[changelog]
  assembled-url` holding a line break, findings of the manifest in its first phase that stop the
  run: write the value on one line, in the project and in every project the consumer's tests build.
- minor: under the `claude` harness, `check` reports, in its last phase and on the path
  `CLAUDE.local.md`, a project whose `.gitignore` files do not cover `CLAUDE.local.md` at its root,
  the machine-local instruction file the harness loads: add the line `CLAUDE.local.md` to
  `.gitignore`, in the project and in every project serving `claude` that the consumer's tests
  build. A line of the clone's `.git/info/exclude` or of the per-user excludes file covers
  nothing, nor a line in another case than the name's, whatever case folding the clone declares.
  `commits` reports it on each commit it judges while the working tree's `.gitignore` files do not
  cover the file, and reports each judged commit whose tree holds the file.
- major: every project carries the home of the built-in register `principle` at its
  root, docs/principles.md or a docs/principles/ directory behind a `README.md` that links
  every subdocument, a heading register whose entries are level-three headings; a project creates
  it, with a title and no entry, and so does every project the consumer's tests build, mock projects
  included. An existing docs/principles.md or docs/principles/ at the root becomes that home and is
  judged as one: each level-three heading in it is a principle and owes its slug and a
  `**Constrains:**` list. The same file or directory in another Component is refused, a finding of
  phase 2 that stops the run. A location that names `principle` in its `registers` is refused, and
  so is a register the manifest declares under the name `principle` with a storage of its own.
- patch: a `rejected` entry cited by a principle is no longer reported as cited by no
  design entry, and the finding on one cited by neither reads "is cited by no design entry and no
  principle". A consumer whose tests pin that finding's text changes them.
- patch: the check of relative markdown links reads a bare link target with balanced
  parentheses, three levels deep, the least CommonMark asks of a reader, so `[a](a(b).rs)` links to
  `a(b).rs` and no longer gives a finding that `a(b` does not exist; a bare target nested deeper,
  or with an unbalanced `(`, is still read up to its first `)`. A test that pins such a finding of
  that check changes it.
- patch: `install-agent-skills` exits 1, not 2, when a write or a removal fails after
  another one was made, and lists what it wrote and removed before the failure; it exits 2 only
  when it wrote and removed nothing. A script that handles exit 2 of it by repairing the path its
  error names and running it again does the same on exit 1.

#### knowledge-architect-testing

- major: `Report.findings` holds `knowledge_architect::Finding`, an enum, and
  `Stop.findings` holds `ModelFinding`; neither has the fields `file`, `line`, `what` and `action`.
  A test compares the set of findings, an extension's own read by `custom()` and told apart by its
  `check`, its `name` and its source, as the crate documentation says, and pins no finding's text,
  which is internal.
- major: `CHECKS`, re-exported from the module `run` of `knowledge-architect-check`,
  gains `lists`, its type `[&str; 6]`. A program that names its type changes it.

#### knowledge-architect-methodology

- patch: the primer's new section "What is written in the project's files" holds the
  record gate: a statement is written in a project's files for its developers, a design head, a
  `rejected` entry, a comment, a `CLAUDE.md` or other agent-facing text, only where a developer will
  need it in later work and, without it, could not tell it by reading the files that work loads or
  requires, or by one command over them; the reason of a choice only where, besides, a developer is
  likely to reverse that choice, on purpose or without knowing it, and, without the reason, could
  not tell from those files why a rival it is likely to be reversed to loses; a design not kept
  only where a developer is likely to bring it back and could not tell from those files why it
  lost. The commit message carries a reason the project's files cannot tell, and a reason that
  fails the gate is written there alone. What a developer could not tell includes a reading of an
  external specification, a tool's behaviour documented or measured, evidence that cost work to
  obtain, a fact the owner reported, and an argument whose premises the files do not hold together;
  a count or a search over the present tree is told by one command. A statement that
  no longer matches the project is gated again before it is updated, and deleted where it fails.
  The entry tests of a design head now only place a decision whose reason passes the gate: test 1,
  a reversal that would not keep a Component's function or the contract, and test 2, one reason at
  several sites or at none, which counts another design head or principle as a site only where its
  argument stands on the decision, as its `**Relies on:**` list marks, and an instruction that
  forbids an act as a site like any other; a decision that passes the gate and neither test is a
  comment at its code, or beside the one instruction that states it. A `rejected` entry passes the
  gate by one of its recording tests, the doubt test among them; one no head cites any longer is deleted, its reason no longer moved beside
  an instruction. The session removes an entry that carries only the owner's report of a failure
  seen in real use; the owner still rules the removal of one that carries a ranking attributed to
  the owner, or a report of the owner other than a failure seen in real use, and of a `rejected`
  entry where the only question is whether its doubt still holds. The primer's
  restatement rule binds only texts written for the project's developers, and only the information
  they state: a piece of information is not restated in a text that reaches a session in the same
  work as its home, and the primer reaches every session; an instruction, with its reason and the
  definitions of the terms it uses, may be delivered in each text loaded at the act it governs,
  whole only as the workflow's build copies it and by hand in one sentence with its pointer at most; a
  rule applied at one activity's moment has its home in that activity's skill. A text of the
  project's own, its root `CLAUDE.md`, a scoped `CLAUDE.md`, or a skill, an agent or a saved
  workflow of its own, restates no installed instruction, not even in one sentence with its
  pointer, and a scoped `CLAUDE.md` restates no information. The need test of agent-facing text
  counts a skill of the project and the installed skill it adds to as one text, as it counts the
  primer and the root `CLAUDE.md`. The rule on a text's size cost counts every statement a session
  loads, and is in the primer alone.
  The reviewers of agent-facing text, of routing, of decision records and of code shape, and the
  design-record auditor, apply the gate to the statements of their axis. The checker's finding on a
  `rejected` entry no head cites names its deletion as the third repair. Every recorded head, every
  `rejected` entry and every statement of agent-facing text must pass the gate: a project judges
  them in a pass of the project-audit skill's section "The design-record axis" and one of its
  section "The agentic-workflow axis", each run after the pin move as the setup skill's section
  "Moving the pin" says.
- patch: the primer's section "Design heads" is replaced by its section "Reading a
  design head", which holds what a head is, the backstop's first sentence, the weak form and what a
  head's ground means to a later session. The other rules on heads are in the skills and the agents
  whose acts apply them: what earns a head, the backstop and the routing of a new member in the
  section "What earns a head" of the decision-recording skill, and also in the development and
  planning skills; the standing argument, the table of what the owner brings, the weak form and the
  attribution rules in the decision-recording skill's section "What a head holds and how it is
  shaped", the attribution rules also in the issue-tracking, planning, plan-execution and
  goal-setting skills. A project whose own text cites the primer's section "Design heads", which
  the checker then reports as a reference that resolves to nothing, re-points each citation by what
  it cites: what a head is, the weak form or what a ground means, to the primer's section "Reading a
  design head"; an entry test, the backstop or the routing of a new member, to the
  decision-recording skill's section "What earns a head"; the standing argument, the table of what
  the owner brings or an attribution rule, to its section "What a head holds and how it is shaped";
  the rules on heads as a whole, to both of those sections of the decision-recording skill.
- patch: knowledge-architect asks every target project that its machines run git 2.40
  or newer, as the setup skill's section "What knowledge-architect asks of a project" lists, since
  the primer folds a repair into an earlier commit by `history squash-scattered --fixups`, and the
  design skill moves a work's branch onto the main branch by `history move-commits --onto`, whose
  merge replay refuses an older git. A machine with an older git upgrades it. A project whose root
  `CLAUDE.md` folds a repair or rebases a branch by `git rebase` replaces that procedure with the
  two commands, keeping a hand rebase only for a conflict outside the generated files.
- patch: the shape of a change in the agent-configuration skill's section "What enters
  agent-facing text, and how a change to it is shaped" binds every change to agent-facing text, not
  only a repair, and gains three kinds of cause: a statement there only because another statement
  needs it, which falls with that statement; an instruction delivered in a text, a section or the
  skill of an activity whose act does not apply it; and instructions applied together but stated
  apart, or in another order than they are applied. Run the agentic-workflow axis of the audit, the
  project-audit skill's section "The agentic-workflow axis", whose two new lenses read a project's
  text for them.
- patch: the design-conformance reviewer reads the outcome of each verdict of a
  discussion's record search in the plan document's `deliberation.md`. In each plan document still
  live, move each row of the table of outcomes in "What is already decided" into `deliberation.md`,
  as an argument item that names the row's entry and states its outcome, unless an argument of that
  file already states it, then delete the table; and move each ruled default, with its label and
  its ruling, from "Defaults awaiting the owner" into the item of the thread it bears on.
- patch: knowledge-architect asks every target project that its main checkout, the
  first worktree `git worktree list` prints, hold the main branch with no uncommitted change and
  move by fast-forward alone, as the setup skill's section "What knowledge-architect asks of a
  project" lists. A project whose main checkout holds another branch, or uncommitted work, moves
  that work to a branch of its own and checks out the main branch there. A project whose root
  `CLAUDE.md` says where its sessions work, such as on a branch checked out in the main checkout,
  removes that instruction, or brings it into line with the primer's section "Where a session
  works".
- patch: the maintenance crate's main that the setup skill shows and `init --rust` writes
  writes its messages to stderr with `writeln!` on `std::io::stderr()`, its error ignored, so
  `cargo x gates`, `cargo x klarch` and `cargo x mutate` exit 2, not 101, where they cannot run
  and stderr is a pipe whose reader has closed: a project changes each `eprintln!` of its
  maintenance crate's main to `let _ = writeln!(std::io::stderr(), ...)`, with
  `use std::io::Write as _;`.
- patch: knowledge-architect asks every target project for a head in its root's design
  home stating its consumer interface, what its goals name an intended consumer for, as the
  decision-recording skill's section "Where the consumer interface is recorded" says: the root head
  lists the Components, and in a Rust project the crates, in the consumer interface, each argued
  from the goals, and a Component only part of which is in it holds a head saying which part. A
  project writes that head, or those heads, from its goals, and marks its internal crates and
  modules by scope, one status line per crate citing the head, as the development skill's section
  "Internal code: its status line, and no shim" says. Where its goals name no intended consumer,
  that work goes to goal-setting, whose first step now asks whom the project serves.
- patch: entry test 1 of a design head admits a decision whose reversal would not keep
  a Component's function or would not keep the contract: a statement of a purpose head turns false
  or a new one is needed, or another Component or an intended consumer adapts, losing something it
  could do or having to decide something, or gains a new kind of thing to rely on. A mechanical migration, such as a rename, and a change of surface, which keeps
  every capability, earn no head by it. The words are one text, which the design skill's test of
  bounded work, the decision-recording, planning and development skills, the decision-record
  reviewer and the design-record auditor all include, and which also defines an intended consumer
  and the consumer interface. The recording tests of a `rejected` entry lose their test on an
  interface: a design refuted by an argument whose premises the project's files hold takes no
  entry, whatever it would change. Every recorded head and
  every `rejected` entry must meet the new tests: a project judges them in a pass of the
  design-record axis, the project-audit skill's section "The design-record axis", run after the pin
  move as the setup skill's section "Moving the pin" says.
- patch: knowledge-architect asks every target project that its ignore files, or the
  clone's `.git/info/exclude`, ignore the target directory, `target/`: the review skill and the audit
  workflows take each agent's worktree as a slot of the pool of `worktree take`, which deletes a
  slot's untracked files that no such rule covers, a rule of the per-user ignore file not counting,
  and refuses to run, naming the rule to add, where none ignores `target/`. A project with no such
  rule adds `/target/` to its `.gitignore`, or to `.git/info/exclude` in each clone, as the setup
  skill's section "What knowledge-architect asks of a project" lists.
- patch: the rules on a project's design record gain the principle standard of the
  decision-recording skill's section "A principle, and the standard it meets": a decision whose
  argument states why every future design decision on its subject must follow it is a principle, in
  the root's principles home, and binds as a presumption above a head and below a goal, a head that
  conflicts with a principle without arguing the departure being presumed the defect. A project
  judges its heads by the standard in a pass of the design-record axis, the project-audit skill's
  section "The design-record axis", run after the pin move as the setup skill's section "Moving
  the pin" says.
- patch: the saved workflow `knowledge-architect-record-search` takes the `args`
  `search`, `agents` and `findings`, and returns `search`, `reports` and `silent`. A project whose
  own text runs it with the `args` it took before, `scratch`, `work`, `subjects`, `seeds`, `since`,
  `seedsFrom`, `bound` or `maxRounds`, follows in its place the steps of the record search that the
  design, plan-execution and retrospective-intake skills state.
- patch: the test of one decision per head changes. Each choice of a decision, a
  sentence that states what is built or excluded, is given its nearest rival; a rule's exception,
  parameter and delivery belong to its head, and any other choice belongs to it when the argument
  that defeats its rival uses only premises the head's argument states. The test is stricter in one
  case: two choices that share a nearest rival, where one needs a premise of its own, are now two
  decisions. A project brings its recorded heads to the new test in a pass of the design-record
  axis, the project-audit skill's section "The design-record axis", run after the pin move as the
  setup skill's section "Moving the pin" says.
- patch: the planning skill's sections "Working a slice" and "When a plan document
  leaves", and the part of its section "Acceptance criteria" on a criterion at its work's landing,
  move to the new plan-execution skill, under the same slugs, and the design skill's section "What
  earns a head" leaves it for the decision-recording skill's section of the same slug. A project
  whose own files cite either of the two planning sections that moved cites the plan-execution
  skill's section of the same slug in its place; one that cites the planning skill's section
  "Acceptance criteria" cites, beside it, the plan-execution skill's section of the same slug; and
  one that cites the design skill's section "What earns a
  head" cites the decision-recording skill's.

### New features

#### knowledge-architect-gates

- minor: the gate `clean` of the recommended list `rust_project`, behind
  `--merge-ready`, which fails on any path `git status` lists and on any index entry marked
  assume-unchanged or skip-worktree, over the whole worktree the project lies in, and while
  `GIT_INDEX_FILE` is set; its output names the rule to add for the run's own logs, and the commands
  that clear a mark. Its check, `Check::CleanTree`, a project can also give a gate of its own list.

#### knowledge-architect

- minor: the types of a finding's parts are at `knowledge_architect::`: `Custom`,
  `ModelFinding`, `Source`, `Region`, `Position`, `CommitId` and `Fix`, with `Finding::source`,
  `Finding::check`, `Finding::fix` and `Finding::rendered`. A `Custom` given a `Fix::Write` of a
  file the extension lists as generated, by `Custom::with_fix`, is written by `check --fix` where
  its text is the one the extension's generator computed; a fix of any other file, or of other
  bytes, makes `--fix` refuse, exit 2, writing nothing.
- minor: `CargoTrouble::repair` in `knowledge-architect-model`, reached through
  `Model::changelog_crates`: the repair of a changelog crate's `Cargo.toml` that the changelog
  checks cannot use, by its kind, which the `changelog` check's finding and the writers' refusal
  both state.
- minor: `CargoTrouble::file`, the `Cargo.toml` a trouble reached through
  `Model::changelog_crates` is about; and `Hash` on `document::SlugSite`, on `CargoTrouble`, on the
  `ChangelogTable` that `Manifest::changelog` returns and on the citation-free `Level` that
  `Manifest::citation_free` gives, so each can be collected in a set.
- minor: `transcript list --branch` and `transcript search --branch` also keep a
  session one of whose lines has its directory in the branch's feature worktree, so a session that
  moved there with `cd`, whose lines can name another branch or `HEAD`, is found.
- minor: `worklist --out` takes `--pull-in <ref>`, an entry selected alone,
  `--planned <path>`, a file the work will change or create, which touches its Component and every
  Component enclosing it, the project's root given as `.`, and `--component <name>`, a Component the
  work touches at an intake; a seed and a pull-in are read with the backticks and the whitespace
  around them dropped; the principles in scope are graded by principle agents, and an entry cited
  outside the selection is given by its title line; it prints the selection's size against the
  whole record's, and its snapshot
  lists the planned files, the Components named, the seeds, the pull-ins and the selection.
  `worklist --titles <dir>` writes the title listing a seed review reads, in one file whatever its
  size, with the entries `--out` would select from the same options, and `worklist --left-out <dir>` prints the entries a
  search's selection did not hold. `worklist --verify` marks the line of a seed `(seed)` and that of
  a pull-in `(pull-in)` in `generated-lines.md` and `fit-lines.md`.
- minor: `init` writes the principles home of the root, docs/principles.md, with a
  title and no entry.
- minor: `worktree feature <branch> [--at <commit>]` makes a feature worktree, where
  a session carries its branch: a linked worktree at `<common>/klarch/features/<name>`, each `/` of
  the branch written `+`, on a new branch at `--at` or HEAD. It prints the worktree's absolute path
  alone on its first line, then `branch <branch> at commit <sha>`; no other verb of `worktree` lists,
  prunes or leases it. It refuses, exit 2 and writing nothing, where no ignore rule covers the
  project's `target/`, since `git worktree remove` then refuses the worktree. The library gains
  `WorktreeVerb::Feature` and its arguments, `WorktreeFeatureArgs`, in `cli`.
- minor: the workspace's Cargo.toml that `init --rust` writes builds the dependencies
  at opt-level 1 in the dev profile, `opt-level = 1` under `[profile.dev.package."*"]`, the
  workspace's own crates staying at 0, as the setup skill's section "In a Rust project" says.
- minor: under the `claude` harness, which the manifest it writes declares, `init`
  makes `.gitignore` ignore `CLAUDE.local.md`, appending the line under `# Added by klarch` to an
  existing file, after `/target` under `--rust`, so the project it creates passes the check. Inside
  a repository, whether a rule, this one or `/target`, is already there is asked of the
  repository's `.gitignore` files alone, as the check asks it, whether or not a `.gitignore` stands
  at PATH: a rule they cover is not written, and a line of the clone's `.git/info/exclude` covers
  nothing. Outside one, a line spelling the rule in the existing file covers it.
- minor: the command `worktree` keeps a pool of permanent detached worktrees per
  clone, under git's common directory: `worktree take --agent <name>[=<kind>]… [--at <commit>]
  [--json]` leases one slot per agent at one commit and prints the take id, then each agent's slot,
  its path, its target directory, its scratch directory and its build job count, or one JSON
  object; `worktree release <take id> [<slot>…]` ends that take's leases; `worktree list [--json]`
  shows the slots and the take directories; `release --force <slot>…` and
  `prune --unused-for <days>` are the owner's. The library gains `Command::Worktree` and the types
  of its arguments, `WorktreeArgs`, `WorktreeVerb`, `WorktreeTakeArgs`, `WorktreeReleaseArgs`,
  `WorktreeListArgs` and `WorktreePruneArgs`, in `cli`.
- minor: the command `history list-large-paths [--min-bytes <size>] [--base <rev>]`,
  the blobs the branch adds at or above a size, 512 KiB by default, each with its paths, the commits
  that add it and whether HEAD holds a file at each path, the base `--base` or else the manifest's
  `[history] base`; the command `history reword --message-for <commit> <file>...` or
  `history reword <commit> --message-file <file>`, each with `[--base <rev>] [--apply]`, the
  messages of commits of the branch replaced, every tree kept, uncommitted changes admitted, the plan
  alone without `--apply`, and with it the old head kept in a backup ref under
  `refs/klarch-history/` and the branch moved by compare-and-swap; the command
  `history backups [--older-than <n>d] [--drop <ref>...] [--apply]`, the backup refs listed and
  dropped only where another ref holds their commits; the command
  `history move-commits <commit>... --after <rev>` or `history move-commits --onto <rev>`, named
  commits moved right after a destination, or every commit of the branch moved onto a new base;
  the command `history squash-scattered <commit>... [--anchor oldest|newest|<commit>]
  [--message-file <file> | --keep-anchor-message]` or `history squash-scattered --fixups`, named
  commits gathered into one, or each `fixup!`, `amend!` and `squash!` commit folded into its
  target; both with `[--base <rev>] [--apply]`, merging each commit onto its new parent with
  `git merge-tree`, which needs git 2.40 or newer, refusing a dirty tree, writing again the
  generated files of each new commit where a manifest of the repository is found, so a conflict
  confined to the files that commit's regeneration writes is resolved, and with `--apply` bringing the index and the working tree to the
  new tip; `history` also runs in a git repository
  where no manifest of the repository is found, none at or above the working directory or one above
  the top level of its work tree, where it refuses a binary built from another checkout and meets no
  version refusal. A binary hands it to `cli::history` where `cli::history_without_manifest` answers
  `true` for what `cli::locate_typed` found, as the setup skill's snippet shows; `Command::History`,
  `HistoryArgs`, `HistoryVerb`, `HistoryListLargePathsArgs`, `HistoryRewordArgs`,
  `HistoryBackupsArgs`, `HistoryMoveCommitsArgs`, `HistorySquashScatteredArgs`, `cli::history`,
  `cli::history_without_manifest`, `cli::locate_typed`, and `FindError` re-exported at the crate's
  root. `Manifest::find`, re-exported at the crate's root, now stops at a directory's
  entry for the manifest that cannot be read for a reason other than its absence, such as a
  directory that cannot be searched, where it walked past it, and walks up from the absolute form
  of a relative start, where it stopped at the start's first component.
- minor: a principle is cited `principle@<id>`, and the principles home by a
  `register` reference that names the register `principle` and no anchor; either reference written
  with an anchor is malformed.
  The check `lists` reports a principle whose body carries no `**Constrains:**` list or two, a
  list with no item, and an item that is not one Component's name or `*`, in backticks. A design
  head or a principle may end with a `**Relies on:**` bullet list naming the design heads and
  principles it stands on, and `lists` reports an item that is not one reference to a design head
  or a principle, an item the entry's body above the label does not cite, an item naming the entry
  itself or named a second time, a list with no item, a list that is not the entry's last block,
  and a list on an entry of any other register; and a `**Constrains:**` list on an entry of any
  register but `principle`. For both labels, `lists` reports a list outside
  every entry of every register, and a line a reader takes for the label that the parse reads as
  none, such as `**Relies on**:`, a label in a block quote, or a label with text after it on its
  line.
- minor: a declared register takes the manifest key `search-whole-for`, a list of
  Component names: the record search selects every entry of
  the register where the work touches a Component it names. An empty list, a name that is no
  Component, and the key on a built-in register are each a finding on the manifest.
- minor: on types re-exported by this crate, `Manifest::find_typed`, the walk up to
  the nearest manifest with its error typed as `FindError`, `FindError::NotFound` where no
  directory at or above the start holds one and `FindError::Unreadable` where one found cannot be
  loaded or a directory's entry for it cannot be read for a reason other than its absence, its text
  the text `Manifest::find` gives; `Manifest::history_base`, the revision
  `[history] base` names; and `Manifest::components`, every Component, the root first, each with its
  name and its path, whose `owning` gives the deepest Component holding a project-relative path,
  whether or not the tree holds it.
- minor: where the goals home is a directory, `worklist --out` gives the agent that
  grades goals the home's `README.md` once, under its first goals file's heading, so the definitions
  the goals share reach the goal agents, and counts it in that agent's load.

#### knowledge-architect-testing

- minor: `Report` implements `Debug`, so a test can print a run's report, or call
  `unwrap_err` on a result that holds one.

#### knowledge-architect-methodology

- patch: the workspace's Cargo.toml that the setup skill shows and `init --rust`
  writes builds the dependencies at opt-level 1 in the dev profile, `opt-level = 1` under
  `[profile.dev.package."*"]`, the workspace's own crates staying at 0 and debug assertions on: an
  edit rebuilds no dependency, so the build after an edit stays as fast, and the cost is a longer
  clean build. A project may add the table to its root Cargo.toml. The setup skill's section "In a
  Rust project" adds a step for a project whose test suite spends its time in its own Rust code:
  `opt-level = 1` under `[profile.dev]` as well, kept where one development iteration, an edit
  inside a function body, the build of the tests and one run of the suite, is shorter with it.
- patch: the CI workflow the setup skill shows runs on every push to an open pull
  request, a draft included, with no condition on the draft flag, and passes `--ci` to the gates,
  so a test that needs a tool fails where the tool is missing rather than skips; the command needs
  the gates library at 0.12.0 or later. A project may bring its own workflow to it.

### Workflow

#### knowledge-architect-methodology

- patch: a Component may state its operating conditions, the situations its code is
  designed for, in one head of its design home; a failure that only a situation outside them
  produces is no defect, and no repair is made for it. The design skill opens a thread on a work's
  operating conditions where its code reads or writes state another actor can change, such as
  files, git refs or processes; the development skill names a Component's operating conditions
  heads in each adversarial reviewer's brief and sorts each failure the reviewer reports by a
  table: excluded, added to the operating conditions, repaired, or an issue of kind `design` where
  the repair needs more than one site; the adversarial reviewer still attacks everywhere and lists
  the failures an operating conditions head excludes under a heading of its own. Stating operating
  conditions stays optional: with none stated, every situation is in scope, as before.
- patch: the setup skill's continuous integration runs the gates with `--merge-ready` in
  place of `--require-rebased`, and its account of the recommended gates names the gate `clean`
  beside `rebased`, both behind that flag, with what `clean` requires of a project; its list of the
  asks names `clean` among the tools that rely on an ignored `target/`.
- patch: the development skill says a project's own improvement of a shipped tool stays
  until the project moves its pin to a version that ships the improvement.
- patch: bounded work is carried from a new installed skill of its own, which the
  design skill's bounded path loads at convergence. Before the first edit, the session writes a task
  list in its scratch space, the work's tasks grouped by activity, loads each activity's skill when
  its group starts, and before the review checks every act the work owes against the tree and the
  branch's commits: the record in the commit message, each premortem cause with its outcome, and
  the claims of each commit message. The new skill, not the design skill, admits the
  bounded path's acceptance criteria, and the decision-recording skill's section on a premortem's
  tripwires judges its causes. The decision-recording skill is loaded before a write into a design
  home, the principles home or a rejected home, and no longer when a decision is made.
- patch: the session that merges a pin move whose Migration entries name an audit, an
  axis of the project audit or the review of the whole goal set asks the owner whether to run each
  owed audit next, naming the issue the setup skill opens for it, and offers no default to run it:
  the audit runs when the owner schedules it.
- patch: the agent-facing-text reviewer reads whole each text a change touches, as a
  session loads it, judges each added or moved statement for its place there, and searches for the
  statements that rely on each one the change removes or moves. The agentic-workflow axis of the
  audit gains two lenses: L10, which follows each subject through every text, and L11, which reads
  each text whole in order. A move of text inside one text that changes no instruction, where no
  design decision places the text, is applied by the audit; a move between texts, or a new skill,
  goes to the owner.
- patch: every plan document, a spec or a milestone document, is merged on a branch of
  its own before any of its work begins, and its review is the review before that merge, with no
  second review; a spec no longer lands with its work. On such a branch, for a plan document assembled
  from a transcript, the transcript reviewer runs twice, alone before the other axes and alone and
  last. Once merged, a plan document changes on
  its work's branch only by the design audit's answers, a change to the slices and the owner's
  ruling on a choice between shapes among them, the harvest and its leaving; a revision a
  converged design session writes, and a spec split into a milestone, go on a branch of their own.
- patch: the agentic-workflow audit's saved workflow stops with an error before any step
  where `from` is set to a value other than `verify`, `cluster` and `repairs`, rather than running
  its cluster step over the confirmed findings an earlier run left in the scratch directory, as
  this run's.
- patch: the agentic-workflow audit's preflight counts a listing of issues or tripwires
  that lists no row, which prints `(no entry)` and exits 1, as a command that succeeded, so a pass
  in a project with no issue or no tripwire goes on to its auditors rather than stopping with
  "preflight failed".
- patch: a repair folded into an earlier commit is committed with
  `git commit --fixup=<commit>` and folded by `history squash-scattered --fixups`, its plan run then
  `--apply`, in the primer and in the project audit's application; a work's branch whose plan
  document merged on a branch of its own is moved onto the main branch by
  `history move-commits --onto`.
- patch: a plan document's "Status and audience" cites the plan-execution skill's section
  "When a plan document leaves" for when it leaves, rather than restating the rule.
- patch: a harvest judges each item of its row against when a decision is recorded, as
  well as the entry tests, and the decision-record reviewer reports a missing harvest row only where
  its work landed, so a row written ahead of its work is not recorded as built intent.
- patch: a load-bearing gap found at a slice's design audit stops only the part of the
  slice that rests on what the gap defeats; the rest of the slice is built.
- patch: a pin move whose Migration entries name an audit axis whose corpus is empty in
  the project, such as the tripwire axis with no tripwire, neither runs that axis nor opens an
  issue for it; the pin move's commit message names the axis with the empty listing.
- patch: a premortem cause whose firing a script could compute, and whose check the work
  cannot write within its scope, is opened as a `todo` issue that names the check; the tripwire
  axis's outcome "converted" follows the same rule.
- patch: every brief that asks a dispatched agent for a report file, not only a
  reviewer's, asks for it written with a shell redirect.
- patch: the record of a review round may go in a repair commit of that round or in a
  later commit of the branch that names the round, so no record needs a history edit to be placed.
- patch: the mapping of a thread to the entries it gave names each entry by its reference,
  or by its bare slug while the tree does not hold the entry yet.
- patch: a plan document states an interface its work decides, such as a command line, its
  flags or an output format, as text in the decided design; only a snippet of code is labelled as an
  illustration of a shape.
- patch: the code-split scout weighs the project's Rust code alone, each Rust source file,
  module and crate the planned work writes into, a crate being the package one `Cargo.toml`
  declares: it reports no signal over a document, a design home, a changelog, a skill or another
  file the work writes into, and reports a Component's split as its crate's.
- patch: the planning skill writes no history into a plan document, no account of its
  review rounds, audits or reviews and no copy of an issue it closes, and no table of the rounds: an
  item cites a message of the owner by the committed transcript and the line number
  `klarch transcript show` prints for it, as "transcript 1, L7".
- patch: the outcome of each verdict of a design discussion's record search is an argument
  in the plan document's `deliberation.md`, no longer a table in its "What is already decided"; the
  design-conformance reviewer reads it there. A ruled default leaves "Defaults awaiting the owner"
  for the item of its thread, with its label.
- patch: a milestone's slice spec holds the rows of "What is already decided", the
  defaults and what exists today that concern that slice alone, and the commit that moves a slice's
  spec under `harvested/` deletes from the milestone document what the slice built, rewriting none
  of it.
- patch: every session that changes the project carries its branch in a feature worktree:
  before its first edit, in the main checkout, it runs `git pull --ff-only` where the project has a
  remote, then `worktree feature <branch>`, and moves into the printed path with `cd`, sending no
  other command in the message that holds the `cd`. Once the branch is ready to land, it returns to
  the main checkout with `cd`, brings
  the main branch to the branch's commits by fast-forward in the main checkout, and removes the
  worktree and the branch with `git worktree remove` and `git branch -D`, as the primer's section
  "Where a session works" says. The setup skill asks that the clone's `.git` lie inside its main checkout and that
  sessions start at the main checkout's root, since the harness keeps a `cd` only inside the
  directory a session started in.
- patch: the setup skill asks the documentation lints, `missing_docs`,
  `clippy::missing_errors_doc` and `clippy::missing_panics_doc`, turned into failures by the clippy
  gate, only of a crate in the project's consumer interface, or partly in it, as its heads record
  it, and of the crate that defines an item a crate of it re-exports, and recommends them on every
  other published crate: a project may drop the three lints from a published crate the ask does not
  cover, or keep them as the recommendation.
- patch: a head or a `rejected` entry that fails its tests is removed by any session that
  judges it, and listed in its "Decided" section, or in an audit's report by the test it fails,
  rather than going to the owner; the removals that stay the owner's are those the entry on the
  record gate names. The bounded path's premortem runs for a reversal that a
  contract would make a dependent adapt to, no longer for any interface other code or people
  consume.
- patch: the code-claims reviewer asks whether the documentation of each public item states
  what a caller must respect only for the items of the project's consumer interface that the diff
  adds or changes, as its heads record it, no longer for every item of a changed public interface;
  the review skill sends the axis at the review before a merge where the diff changes the consumer
  interface.
- patch: the development skill has each crate state its status in one line citing the
  consumer interface head, and has a change to an internal item update every caller in the same
  change, keeping no compatibility shim, deprecated alias or near-duplicate function; a re-export a
  split keeps is no shim.
- patch: goal-setting's first step asks whom the project serves, what service it provides
  them, under which conditions it is expected to keep that promise and what it is explicitly not
  for, and which comes first where two of these compete, and explains that the answers to the first
  three are what the consumer interface is argued from.
- patch: a thread's slug and an entry's slug are unrelated. An entry that records a
  decision of a design discussion takes its slug as every new entry does, and the thread's slug is
  no input to it; the mapping from a thread to its entries' slugs stays in the harvest row or the
  bounded path's commit message. Every new entry's slug, not only one from a thread, is checked
  with `id` before it is used, and a design or a `rejected` entry of its Component refuses it. The
  design skill no longer asks that a thread be named by what it would decide, nor that a thread's
  slug be checked for a collision when the thread is named.
- patch: in goal-setting, a goal's wording answers a case the goal reaches by its layer
  alone, required, admitted or ruled out, in the goal's outcome words, and never states how the
  project handles the case: what the owner says of that handling goes as leads to the issue entry
  or the plan document of the work that will design it. Two
  purposes compete under a condition, and need a ranking, only where no state of the project meets
  both under it, so the goal reviewer asks no ranking for a condition under which some state meets
  both. The reviewer reports a draft that drops or relaxes the words of a default the owner
  approved as a question for the owner, no longer as a blocking contradiction.
- patch: a split keeps each item's reach, the code that can name it, and the path of each
  item named outside the module. The development skill and the code-shape reviewer carry the rule
  after the module guidelines: parts made child modules of the module keep every reach, while
  parts made its sibling modules widen each item restricted to the module that they share; a move
  changes a visibility marker to keep an item's reach, and keeps a path by a re-export from the
  parent; a marker widened instead, such as a `pub(crate)` added so that the move builds, carries a
  comment at the item stating why the wider reach is safe, which the code-shape reviewer reads as
  an argued departure.
- patch: every agent that works in a worktree works in a slot of the pool of
  `worktree`, in place of a worktree the dispatcher adds with `git worktree add` and removes with
  `git worktree remove`: the dispatcher of a review, of a development checkpoint's adversarial
  reviewers and of the design-record auditor of a plan document runs one
  `worktree take --at <commit>` per batch, copies each agent's slot, target directory, scratch directory and build job
  count into its brief, with the instruction to run every cargo command of the project in its
  slot, since the scratch directory a take makes holds a workspace of its own, where such a command
  refuses, and runs `worktree release <take id>` once every finding has its outcome;
  each agent exports `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS` as its brief names them; the
  dispatcher never enters a slot, by `cd` or by an edit; and `worktree prune` and
  `worktree release --force` are the owner's, never run on an instruction of the installed text. A
  test whose result depends on the Cargo configuration, such as a mutation of a configuration file,
  runs in no slot but in a worktree the dispatcher adds outside the main checkout, since Cargo merges
  the configuration of every parent directory and a slot lies inside the main checkout; an
  adversarial reviewer reports such a mutation as not run. The saved
  workflows of the design-record, tripwire and agentic-workflow axes of a project audit take their
  slots themselves, their preflight, setup or check-step agent running one `worktree take`, drop the
  argument `worktrees`, and name each take id in their report and their result, which the session
  releases once the pass's findings have their outcomes.
- patch: a second reason to change is no longer a ground for a Component. The
  component-creation skill's section "What a Component is by default" replaces its second criterion
  with three grounds for cutting code out of the Component that would hold it, each for code that
  takes decisions of its own: those decisions are about a domain the holder's purpose does not
  cover; a Component other than the holder uses the code and needs nothing else of the holder,
  counting the users the goals predict and, in a project that publishes, the outside consumers its
  record names, while code one Component alone uses argues no Component by reuse; or the code must
  not depend on something the holder depends on, which only a crate boundary enforces. A second
  reason to change alone, as a new dependency, a new function or a call to an outside interface
  brings, is weighed by the module guidelines. The occasion stated by the design and development
  skills and the code-split scout, and the trigger of the component-creation skill, change with
  it. A project's heads that argue its Components' existence need no change: a session that weighs
  a split or a merge of a Component applies the criteria as they stand.
- patch: when a thread of a design discussion closes `approved` or `argued`, the session
  gives each statement of its shape its nearest rival; the thread stays one thread, and the
  partition step groups its statements into decisions before the first head of them is written. Each decision is recorded in one line, its statements, its nearest rival and the fact
  that defeated it: in the thread's subsection of a plan document's decided design, in the commit
  message on the bounded path, and, for a decision with no head, in the message of the commit that
  implements it; a commit that writes a head records no line for its decision. The bounded path's one message to the owner names the nearest rival of each decision the
  proposal carries. The harvest row or the bounded path's commit message states the mapping from
  the thread to the slug of each entry it gave, `#<thread> → <slug-1>, <slug-2>`. A split of a
  head gives every statement of every head it leaves its nearest rival; the decision-record reviewer
  and the design-record auditor report every statement of a head that holds more than one decision
  with its nearest rival and its group, and the reviewer judges a commit line only for a decision
  with no head.
- patch: a retrospective reports no finding in the project's file on an item that an
  issue entry of the project already records, or whose fix the session already made, as the
  retrospective skill's section "What it examines" says; a new occurrence of a recorded defect is
  still a finding, the answers to its standing questions are unchanged, and the workflow's file is
  unchanged.
- patch: a design discussion's grounding, a reading of the design before a change and
  the record check of an edit to agent-facing text read the root's principles home whole; the
  decision-record review and the design-record audit judge each principle as a head and against
  the principle standard, and each head against it; a decision the standard admits goes to the
  principles home, with its `**Constrains:**` list, rather than to a Component's design home; a
  `rejected` entry a principle cites goes to the root's `rejected` home, unless a head of a
  Component cites it as its own rival too, which keeps it in that Component's home; and the
  design-conformance reviewer reads the principles home and reports a contradiction of a principle
  the document does not argue.
- patch: a design head or a principle may end with a `**Relies on:**` list of the design
  heads and principles it stands on, each also cited in its body, as the decision-recording skill's
  section "What a head holds and how it is shaped" says; adding such a list of references the body
  already cites does not touch the head, and a reversal argues again each head and principle whose
  list names the reversed decision.
- patch: at every pin move of a Rust project, the session re-takes that development
  iteration with the workspace's own crates at opt-level 0 and at 1, and keeps under
  `[profile.dev]` the level whose iteration is shorter, as the setup skill's section "Moving the
  pin" says.
- patch: the record search, at a design grounding, a design audit and a retrospective
  intake, reads a selection of the record rather than the whole of it, by steps the design,
  plan-execution and retrospective-intake skills state alike: the session writes the title listing
  with `worklist --titles` and dispatches one new agent, the seed reviewer, which reads the title of
  every entry but a goal and, of each entry the search does not read, an issue's trigger and the
  re-entry point it states under a `### Re-entry` or `### Re-entry point` subsection or in a
  paragraph that names it, and a tripwire's firing clause, against the work, opening no entry, and returns the seeds it doubts and the entries the search misses; the
  session makes each such entry a pull-in, read alone, or a seed where the work changes it, writes
  the work list with `worklist --out`, runs the saved workflow `knowledge-architect-record-search`,
  whose one step dispatches the searchers, its `args` being `search`, the directory `--out` wrote,
  `agents`, the agent directories to dispatch, and `findings`, the check's lines for each agent sent
  back, writes each report the searchers return, and runs `worklist --verify` itself, sending a
  failing report back at most twice. The session edits nothing in the tree from the title listing
  until that check passes, and keeps the directories it wrote until the review before the merge. A
  thread opened after the search gets a search whose whole selection is graded against the thread.
- patch: the design-conformance reviewer runs `worklist --left-out` on the search's
  directory its brief names, reads the entries the search left out, and labels a finding on one of
  them "left out by the search"; at the review before a merge, its axis is owed whenever the commit
  message carries the generated lines of a grounding's record search, whatever their verdicts.
- patch: the heads a plan document lists as touched, which the design-record auditor
  judges before the work, are those its steps or its harvest change without reversing their
  decision, not those of its harvest alone; a head a step writes into is brought to the rules
  before that step's commit, by a conforming step or in the step itself.
- patch: the design skill's two short courses, bounded work and the in-change path, are
  one bounded path, chosen after the grounding and its record search by a test on the scope of the
  change rather than by the number of decisions or by when the work began: every statement of the
  purpose head of each Component the work writes into stays true, no other Component or consumer
  must adapt or gains a new kind of thing to rely on, a mechanical migration keeping the work
  bounded, and the work fits one branch. Each observable change is admitted by a quoted sentence of
  the purpose head, the README or the design home, and each break is stated as a migration
  instruction, in the message that states the class and in the commit message, which the
  design-conformance reviewer contests. The bounded path builds a requested change with no plan
  document, writes and reverses heads at its landing, and records its deliberation in the commit
  message, with no committed transcript; work found unbounded mid-way moves to the full path with a
  record search and a plan document of its own. "In-change path" leaves every installed text. In a
  change no plan document plans, a touched head owes only what the change writes, moves or makes
  false, and each older defect of it is opened as a `deferred` issue whose trigger is the next pass
  of the design-record axis. A Migration entry that names an audit, an axis of the project audit or
  the review of the whole goal set keeps a pin move on the bounded path: the pin move answers it by
  the issue the setup skill opens, unless a gate fails or an installed instruction cannot be
  followed on the existing record until the audit runs.
- patch: a project audit acts on a finding an issue entry records, and its repair closes
  the issue, unless the entry holds a reason to wait: the owner's deferral, a trigger or a re-entry
  point naming another occasion not yet occurred, or an issue a pass of the audit opened for a
  finding it did not repair. The verifier marks known only such a draft, and the workflow auditor's
  drafter records the issue in a field `recorded-by`.
- patch: the expectations the installed workflow is designed under ship as one shared
  text, hosted by the retrospective and intake skills, the agent-configuration skill and the
  agent-text reviewer, and gain one for every installed text: the owner does not end a session in
  the middle of its work, and recovers a session that ended anyway. The agent-configuration skill
  is loaded when a design discussion decides what an agent-facing text will instruct.
- patch: the machine-local instruction file, `CLAUDE.local.md` at the project's root, is
  agent-facing text with a place: the primer's knowledge table routes to it a fact of the machine a
  session runs on that the project's sessions there need and no commit of the project can make
  false, and the agent-configuration skill's section "Where a piece of agent-facing text goes" says
  what enters, when a measurement enters, that the file at the main worktree's root, the first entry
  `git worktree list` prints, is the one read and edited from any worktree, a copy that
  `.worktreeinclude` made being a copy, that a session copies the file into its scratch directory
  before editing it, and that a defect in it is repaired in place, never opened as an issue entry,
  which the turn lists as fixed in the local file. The primer's list of skills and the skill's
  description name the file among what the agent-configuration skill is loaded before editing. The
  agent-facing-text axis of a review judges an edit of it from that copy, and the agentic-workflow
  axis of a project audit reads it, gives a finding on it an outcome of the axis's table, "applied
  in the branch" read as applied in the file and no finding an issue entry, and gives neither the
  committed report nor the pass's commit message more than the count of those repairs.
- patch: the primer's two definitions of the escape say that a path of the project that
  its ignore rules cover takes its anchored form, which resolves whether or not the path exists, a
  directory spelled with its trailing slash, while a file of another project keeps
  `path@elsewhere@<project>/<path>`, and the routing reviewer reads an escape on such a path of the
  project as a span the checks cannot see.
- patch: the review skill has a commit message carrying a mistake repaired by amending
  only while it is the newest commit and the tree holds no uncommitted work, and otherwise by
  `history reword`, which keeps every tree and leaves uncommitted work untouched, in place of a
  history edit of the branch with a clean tree; the record of a review round that leaves no repair
  commit rewords the branch's last commit the same way.
- patch: the default shape of code, which the development skill and the code-shape
  reviewer state, and the shared test Component of the component-creation skill have an integrated
  test drive the crate it tests through its public API as a dependent would, whether that crate is
  in the consumer interface or internal, where it read "as a consumer would", under which an agent
  could owe an internal crate no integrated test, since no consumer uses it.
- patch: the decision-recording skill's new section "How a head is written" holds the
  procedure, in order: the partition step, the slug check, a thread's slugs, the head written to the
  rules, a split's re-run, the scope of a touched head, the record of the decisions and a final
  check that runs every binding rule on each head as committed, then the claim check of the commit
  message. The planning skill runs the same partition step when it assembles a plan document, and the
  decision-recording skill when it writes the record of the bounded path, into the draft of the
  commit message: either way before the first head of the decisions is written.
- patch: a decision-record reviewer's finding, and a design-record auditor's draft, on a
  head that holds more than one decision give each group its entry verdict; a group whose reason
  passes the record gate and no placement test is proposed as a comment at its code, and one whose
  reason fails the gate as a deletion, each applied in the branch, never put to the owner.
- patch: a head that a plan document's list of touched heads missed owes, in the change
  that touches it, only the statements the change writes, moves or makes false, as a head an
  unplanned change touches does; each older defect of it is opened as an older-debt issue.
- patch: before giving an item of a review's report its outcome, the session loads the
  skill that governs it, the decision-recording skill for an item on a design home.
- patch: the primer's section "Dispatching work" has a session carry its own work. It
  dispatches an agent where a step of a skill or an agent fixes a dispatch, such as a review, as
  that text says, and where it needs a piece's result and not the reading behind it, such as a survey or
  an investigation, alone or beside independent pieces of the same kind run in parallel; it no
  longer divides the work between itself and its agents so that its context stays for the design.
  A brief gives the task and names the skills that govern it, and decides no shape those skills
  govern. Every dispatch an installed text fixes at a step stays.
- patch: a retrospective no longer asks its two standing questions on the division of
  work with agents: work the session carried that an agent could have carried, and an agent that
  came back unfinished or with a report the session could not act on.
- patch: a new skill, plan-execution, carries a plan document out: the grounding and the
  design audit of a slice or of a spec, the work's claims and reviews, the report on each acceptance
  criterion, the harvest, the move of a landed slice's spec under `harvested/` and the deletion of
  the document. The planning skill writes and reviews the plan document alone, and the primer's
  list of installed skills loads the new skill when a slice or a spec's work starts or lands.
- patch: the session loads the decision-recording skill before it writes the record of the
  bounded path or any design entry, and before a harvest writes into a design home; that skill's
  section "Three homes" states what the bounded path's commit message holds. The design skill no
  longer proposes to the owner where a decision lands: the decision-recording skill decides it.
- patch: the retrospective intake writes each `Outcome` line of an analysis whole on one
  line, never wrapped, since the search for pending outcomes before the merge reads one line at a
  time.

## 0.11.0

### Migration

#### knowledge-architect-check

- patch: the repair of the finding on an id written as a plain word, where the word is
  meant as an ordinary term, asks for the entry to be renamed so that its slug is not an ordinary
  word whatever its kind, a design entry included, where it asked a design entry's slug to state its
  decision. A consumer whose tests pin that repair text changes them.
- major: every plan document is a directory. A spec `docs/plans/specs/<id>.md`, in a group
  of specs/ or not, moves to `docs/plans/specs/<id>/README.md`, and a slice
  `docs/plans/milestones/<milestone>/<slice>.md` to `docs/plans/milestones/<milestone>/<slice>/README.md`;
  a spec file, or a slice file beside a milestone's `README.md`, is a finding naming the directory. A
  subdirectory of specs/ that holds a `README.md` is a spec, and any other is a group, as before. The
  sections Threads and Arguments of a plan's `README.md`, a milestone's and each slice's included,
  move with their items to a `deliberation.md` beside it, which holds those two sections: a
  `README.md` holding either is a finding. A plan's directory holds nothing else but `search/`,
  with `discussion-<n>.txt` and `design-audit-<n>.txt` alone, and `transcripts/`, with `<n>.txt`
  alone, `<n>` a number from 1 with no leading zero; a milestone's holds besides its `index.md`, its
  slices' directories and `harvested/`. The `.txt` files are never parsed. No citation changes: `spec@plans@<id>`, `spec@<milestone>@<slice>` and every item
  reference resolve as before, and a `path` reference to a plan document's directory or to a file in
  it is refused, its finding naming the plan's reference. A project moves each file with `git mv`,
  moves the two sections by hand, then runs `klarch index`, all in the commit that moves the pin,
  per the primer's section "Every commit of a branch is judged by the checker at its tip". This holds for every project the consumer's tests build, mock
  projects included. `init` writes the homes of specs/ and milestones/ with a text that states the
  new layout.
- patch: the repairs of the finding on a span shaped like a path that names no anchor,
  and of the finding on a `path` reference whose anchor is no anchor of the project, name the form
  of a file of another project, `path@elsewhere@<project>/<path>`, the project's name as its first
  segment. A consumer whose tests pin those repair texts changes them.
- patch: the check named `generated` reports less: a generated file that differs from what
  it would be generated as by its line endings alone is current, as an installed file already was, so
  a clone under `core.autocrlf=true` passes with no declaration of its own. `check --fix` neither
  writes nor refuses over such a file, and `index --staged` does not name its working copy; `index`
  still writes where the bytes differ. A consumer whose tests pin the finding on such a file changes them.
- patch: the finding that a span "is shaped like a path and names no anchor" reports
  less: a spec's or a milestone's directory, and every directory under it, is no place it reads a
  span's first segment from, so a span whose first segment names a file or a directory only there,
  such as a milestone's `index.md`, is no longer reported. A consumer whose tests pin that finding
  on such a span changes them.
- major: `[changelog]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that claimed a top-level table `changelog` no
  longer receives it: the manifest's resolve reads the table, whose
  key `categories` is required, and refuses one that does not deserialise.
- major: `CHECKS` of the module `run` gains `changelog`, its type `[&str; 5]`. A program
  that names its type changes it.

#### knowledge-architect-gates

- minor: the recommended list `rust_project` gains a gate `doc`, after `clippy` and before
  `test`, which runs `cargo doc --workspace --no-deps` with `CARGO_ENCODED_RUSTDOCFLAGS` set to `-D`
  and `warnings` joined by the byte 0x1f, so every rustdoc warning in the documentation it builds fails
  it, a link that names nothing among them: a library's public items, and a binary's private items,
  which cargo documents by default. A project whose documentation gives a rustdoc warning there fails the gate once its pin moves, and fixes the warning or drops the gate from
  its own list. Cargo reads that variable first of its sources of rustdoc flags and, while it is
  set, ignores a `RUSTDOCFLAGS` the caller exported and a `build.rustdocflags` the project
  configured, so neither reaches rustdoc in that gate: a project whose documentation needs a rustdoc
  flag of its own, such as `--cfg docsrs`, adds it to that variable in the doc gate's `envs` in its
  own list, after `warnings`, each argument separated from the next by the byte 0x1f, as
  `"-D\u{1f}warnings\u{1f}--cfg\u{1f}docsrs"`.

#### knowledge-architect-model

- major: `[changelog]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that claimed a top-level table `changelog` no
  longer receives it: the manifest's resolve reads the table, whose
  key `categories` is required, and refuses one that does not deserialise.
- major: `declared::Shape` gains the variant `Plan(PlanKind)`, which the registers `spec`
  and `milestone` now have, where they had `File` and `Directory`; `table::Constructed::Spec` is
  replaced by `Constructed::Plan(PlanKind)`, which a milestone's anchor also is, where it was
  `Constructed::Entry`; `table::Resolution` gains the variant `Harvested { form }`; and
  `resolve::Cause` gains the variant `Harvested`. A program that matches any of the four
  exhaustively adds the new arms, and one that tells a plan register by its shape
  reads `Shape::Plan`.
- major: `declared::Walk` gains a field private to the crate, the table
  `[walk.citation-free]` as written, so a program that builds a `Walk` by a struct literal, or
  destructures one without `..`, no longer compiles: it takes the value `Manifest::walk` returns, or
  matches with `..`.
- major: `generated::generated_paths` takes the tree's changelog crates as its second
  argument, what `Model::changelog_crates` returns, or `changelog::changelog_crates` before a model
  is built from a snapshot. A program that calls it adds the argument.

#### knowledge-architect

- patch: this file holds the entries of the package `knowledge-architect` alone, where
  it held a copy of the changelog of the whole project: each published crate of knowledge-architect
  now ships a changelog of its own, holding the entries its consumers meet, so the Migration entries
  of this release are in the changelogs of several crates. A project moving its pin across this
  version fetches the new version, with `cargo fetch` after editing the pin, then runs `<command> changelog knowledge-architect --from <old pin>`, by the
  project's declared command, and reads what it prints, the entries of every crate it depends on from the checker's repository over the versions
  crossed, in place of this file alone, whatever the installed setup skill it runs says.
- major: every plan document is a directory. A spec `docs/plans/specs/<id>.md`, in a group
  of specs/ or not, moves to `docs/plans/specs/<id>/README.md`, and a slice
  `docs/plans/milestones/<milestone>/<slice>.md` to `docs/plans/milestones/<milestone>/<slice>/README.md`;
  a spec file, or a slice file beside a milestone's `README.md`, is a finding naming the directory. A
  subdirectory of specs/ that holds a `README.md` is a spec, and any other is a group, as before. The
  sections Threads and Arguments of a plan's `README.md`, a milestone's and each slice's included,
  move with their items to a `deliberation.md` beside it, which holds those two sections: a
  `README.md` holding either is a finding. A plan's directory holds nothing else but `search/`,
  with `discussion-<n>.txt` and `design-audit-<n>.txt` alone, and `transcripts/`, with `<n>.txt`
  alone, `<n>` a number from 1 with no leading zero; a milestone's holds besides its `index.md`, its
  slices' directories and `harvested/`. The `.txt` files are never parsed. No citation changes: `spec@plans@<id>`, `spec@<milestone>@<slice>` and every item
  reference resolve as before, and a `path` reference to a plan document's directory or to a file in
  it is refused, its finding naming the plan's reference. A project moves each file with `git mv`,
  moves the two sections by hand, then runs `klarch index`, all in the commit that moves the pin,
  per the primer's section "Every commit of a branch is judged by the checker at its tip". This holds for every project the consumer's tests build, mock
  projects included. `init` writes the homes of specs/ and milestones/ with a text that states the
  new layout.
- patch: `id` refuses an argument holding `@`, a whole reference given for the id, with the
  repair after the grammar:
  ``not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+; give the id alone, the part after the last `@` ``.
  The line of a malformed id without `@`, and the exit code 1, are unchanged. A consumer whose tests pin that line for such an argument
  changes them.
- patch: the refusal of a binary newer than the version the manifest pins names, as the
  move of the pin, the order of the setup skill's pin move: set `[project] checker-version` and
  the maintenance crate's versions of the checker's crates, run `cargo fetch`, then run
  `<command> changelog knowledge-architect --from <pinned>`, by the project's declared command, and
  read what it prints. It said to read the changelog of each version, then set the pin. A consumer
  whose tests pin that text changes them.
- patch: the refusal of `index`, `index --staged` and `check --fix` over a generated file
  whose directory the tree does not hold names, as its repair, giving the file a path in a
  directory the tree holds, by the configuration of the extension that generates it or by
  `[changelog] assembled`, where it named configuring the extension alone; and the refusal of
  `check --fix` whose staged generated files cannot be computed adds the line
  `→ where the working tree already holds the repair: stage it, and run again`. A consumer whose
  tests pin those texts changes them.
- major: `[changelog]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that claimed a top-level table `changelog` no
  longer receives it: the manifest's resolve reads the table, whose
  key `categories` is required, and refuses one that does not deserialise.
- major: `cli::TranscriptShowArgs` gains the public fields `to`, `to_line` and
  `redact`, so a program that builds it by a literal adds them, `None`, `None` and `false` for the
  run it made before.

#### knowledge-architect-transcript

- major: `ShowOptions` gains the public fields `to` and `redact`, so a program that
  builds it by a literal adds them, `to: None` and `redact: false` for the run it made before.

#### knowledge-architect-query

- patch: `id` refuses an argument holding `@`, a whole reference given for the id, with the
  repair after the grammar:
  ``not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+; give the id alone, the part after the last `@` ``.
  The line of a malformed id without `@`, and the exit code 1, are unchanged. A consumer whose tests
  pin that line for such an argument changes them.

#### knowledge-architect-testing

- major: `CHECKS`, re-exported from the module `run` of `knowledge-architect-check`,
  gains `changelog`, its type `[&str; 5]`. A program that names its type changes it.

#### knowledge-architect-methodology

- patch: a plan document under way when the pin moves, whose work is not yet
  harvested, adds to the section "What is already decided" of each live slice's spec, or of the
  spec, the heads its harvest will touch without reversing or rewriting them, each as a reference,
  before its next design audit, which dispatches the design-record auditor over them.
- patch: the design head that argues a Component's existence, in the root's design
  home, reasons over each default criterion of the component-creation skill and over the signals
  against a split, for a criterion followed why it pays, for one departed from the argument or the
  cost accepted, a rule of the decision-recording skill's section "What a head holds and how it is shaped". A project
  brings its existing Component heads to the rule by a pass of the design-record axis,
  the project-audit skill's section "The design-record axis", whose rules hold that section, run
  after the pin move as the setup skill's section "Moving the pin" says.
- patch: a design head, a `rejected` entry and a tripwire name no one as the source
  of an argument or of an approval, and record a fork's choice with whose ranking it was, rules of
  the decision-recording skill's section "What a head holds and how it is shaped". A project converts the older
  attributions of its heads and `rejected` entries by a pass of the design-record axis,
  the project-audit skill's section "The design-record axis", and of its tripwires by a pass of
  the tripwire axis, the project-audit skill's section "The tripwire axis", run after the pin move
  as the setup skill's section "Moving the pin" says; a head a change touches is converted in
  that change.
- patch: a head's title and its slug must not mislead, a rule of
  the decision-recording skill's section "What a head holds and how it is shaped": a title misleads when a session acting
  on it alone would do what the body excludes, adding a member the body does not admit or taking a
  scope its argument does not argue, and a title that leaves something out misleads only where what
  it leaves out narrows what it admits; a slug names the decision and need not carry its
  exceptions, and misleads only where it names the rival, or a decision the head does not take.
  That rule replaces the tests that a title states no more
  than its argument argues and that the slug and the title stay aligned with the full scope of the
  decision, and a title false of the nearest rival it beat is advice that binds no one, no longer a
  finding. A project judges its titles by the rule in a pass of the design-record axis,
  the project-audit skill's section "The design-record axis", run after the pin move as
  the setup skill's section "Moving the pin" says, where a title grown to cover a body may be
  shortened.
- patch: a tripwire's clause on how sessions follow an instruction no longer fires
  on the same slip recurring in separate pieces of work: a slip, a failure the review of the work
  itself or a check run on that work reports, never fires, however often it recurs, and the clause
  fires only on a failure that passed the procedures of its own work and that a later procedure
  reports, such as an audit, the review of a later branch that reads the text without having
  written it, or a retrospective file the intake receives, a rule of
  the decision-recording skill's section "Recording a premortem's tripwires". A project strikes a clause that
  counts recurring slips by a pass of the tripwire axis,
  the project-audit skill's section "The tripwire axis", run after the pin move as
  the setup skill's section "Moving the pin" says.
- patch: the alias `x` that the setup skill shows and `init --rust` writes runs the
  maintenance crate in the release profile, `x = "run -q --release -p xtask --"`, since a gate that
  builds in the dev profile can replace the binary that runs the gates, which Windows refuses. A gate
  that runs the maintenance crate leaves that binary in place where its cargo reads the inputs of the
  cargo that built it; under an exported `RUSTC_BOOTSTRAP`, which no gate's child inherits, it does not. A
  project changes that line of the cargo configuration file it keeps under .cargo; its own commands under the alias then run
  with no debug assertions.
- patch: knowledge-architect asks every target project to run the hand mutation as
  `cargo x mutate`, a command of its maintenance crate: the development skill and the adversarial
  reviewer run each mutation with `cargo x mutate run`. A project whose maintenance crate has no
  `mutate` command adds it, with its dependency on the mutation library pinned at the checker's
  version, as the setup skill's section "In a Rust project" shows, and checks that
  `cargo x mutate --help` runs.
- patch: knowledge-architect asks every target project to have one gates command whose
  exit code says whether every gate the project owes passes, which the development skill runs
  before each commit, and whose gates run clippy with warnings denied, which turns the
  documentation lints of a published crate into failures. A project with no such command adds one,
  in the shape the setup skill's section "The gates" recommends, and a project whose gate list
  dropped `clippy` restores it.

### New features

#### knowledge-architect-check

- minor: a landed slice is harvested by moving its directory under its milestone's
  `harvested/`. A harvested slice's files leave the walk and are parsed for their definitions
  alone, a definition there still counting against a live one of the same id; a harvested slice,
  or an item it defines, is cited from inside its milestone's directory only, and a relative link
  into `harvested/` from outside it is refused.
- minor: where the manifest declares `[changelog]`, the check named `changelog` judges
  each changelog crate's `CHANGELOG.md`: its preamble, which the manifest determines and which a
  finding gives whole; then `## Next release`, required and possibly empty; then one section per
  released version, in descending order, none empty, its heading three numbers with no leading
  zero, a heading of a pre-release or with build metadata being a line of no grammar; each entry
  `- <category>, <class>: <text>`, of a category declared and admitted for its crate, and a class
  among patch, minor and major, or `- <text>` in a version `unclassed` lists; each released version
  following the next lower one by its highest class, as Cargo's semver reads it, over every crate
  together where every one inherits the workspace's version: under `0.y.z` with `y` at 1 or more, a
  minor release bumps `y` and a major one bumps `y` or gives `1.0.0`, and under `0.0.z` every
  release bumps `z`, a major one also admitting `0.1.0` or `1.0.0`; a crate's package holding its
  changelog, as Cargo lists the files it packages, by `include`, or by `exclude` where no `include`
  is set, with the files `readme` and `license-file` name, a pattern Cargo refuses being a finding;
  and a changelog crate with no `CHANGELOG.md`, one whose `CHANGELOG.md` or `Cargo.toml` a `[walk]`
  row keeps out, and one whose `Cargo.toml` cannot be read, is refused by
  `knowledge-architect-cargo-reader`, or, where `components` lists it, is missing or declares no
  package. A line of no grammar is the last phase's finding, so `id` and `worklist` answer over it.
  With two changelog crates or more, the assembled file of the whole project is a generated file,
  written by `index`, `index --staged` and `check --fix`, which write no byte of a crate's
  changelog, and refuse, writing nothing, over a directory at its path, over a file there without
  the generated header or that is not text, while a line would be omitted, a line of a preamble
  that the preamble the manifest determines lacks included, and while a changelog
  crate's `CHANGELOG.md` or `Cargo.toml` above cannot be read; the finding over a file without the
  header names moving it away. An assembled path that is empty or `.`, in the installer's
  namespace, or the path of another generated file, is a complaint of the manifest or a finding of
  phase 2, and one that is a changelog crate's own `CHANGELOG.md` is a finding. With one changelog
  crate, nothing is assembled, and a file at the assembled path that opens with the generated
  header is a finding naming its deletion. A manifest that declares no such table is checked as
  before, and its `checked:` line names no `changelog`.
- minor: `declared::PlanKind`, `declared::DELIBERATION_FILE`,
  `declared::DELIBERATION_SECTIONS`, `listing::frozen_file`, `listing::frozen_at`,
  `listing::frozen_document`, `listing::Frozen`, `Model::frozen`, `Model::set_frozen` and `table::Anchor::is_milestone` in
  `knowledge-architect-model`.
- minor: `slashed` in `knowledge-architect-model`, and in the module `extension` of
  `knowledge-architect-check` and `knowledge-architect`, spells a project-relative path with `/` on
  every system, as the checker spells every such path it prints or writes in a repair; an extension
  that writes one into a finding or a generated file calls it, where `Path::display` would write
  `\` on Windows.
- minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- minor: `Manifest::citation_free`, `declared::CitationFree`, `declared::Glob`,
  `declared::Level` and `table::INSTRUCTIONS_KIND` in `knowledge-architect-model`.
- minor: `Manifest::changelog`, `declared::ChangelogTable`, `Model::changelog_crates`,
  `Model::set_changelog_crates`, `listing::keeping_row`, and the module `changelog` in
  `knowledge-architect-model`: the changelog crates read from Cargo, the parse of a crate's
  changelog, its expected preamble and its read with no manifest, `read_preamble`, the assembled
  file's text, its layout with no header over crates each placed by a table of its own,
  `assembled_body_by_table`, the entries of a section it has no place for, `unplaced`, and the
  refusal its writers share.

#### knowledge-architect-gates

- minor: `cross_clippy` in `knowledge-architect-gates`, a gate a project adds to its list, which
  runs clippy for another target, such as `x86_64-pc-windows-gnu`, with no cross compiler.

#### knowledge-architect-git

- minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

#### knowledge-architect-cargo-reader

- minor: the published crate `knowledge-architect-cargo-reader` reads what the tools of
  knowledge-architect need of Cargo: a `Cargo.toml`'s package name, `version`, `publish`,
  `repository`, `include`, `exclude`, `readme`, `license-file` and `workspace`, with their
  inheritance from `[workspace.package]`, and a `[workspace]` table's `members` and `exclude`; the
  resolved graph that `cargo metadata` reports; and, by `include_matches` and `exclude_matches`,
  whether a package's `include` or `exclude` patterns package a file, as `cargo package` matches
  them, a pattern Cargo refuses being an error. `knowledge-architect` depends on it, so a project that names
  `knowledge-architect` gets it with no change; the summary's checker-source line and the
  `cargo clean` of the foreign-build refusal name the crate.

#### knowledge-architect-model

- minor: `[walk.citation-free]` declares files free of citations, by two lists of
  globs. A file `all` matches holds no reference: every span that parses as one is a finding,
  whether or not it resolves, and every finding in the file names a rewrite in words or a
  placeholder. A file `entries` matches, an installed copy under .claude included, holds no
  reference to the project's own entries or anchors: it may cite a skill, an agent or a section of
  the primer, a `path` or `register` reference under `*`, `plans` or `elsewhere`, and the root's
  goals home, and no finding in it names a repair the level refuses. A placeholder in angle brackets passes at both levels. A glob's `*` matches within one path segment, a segment
  `**` any number of segments, and a trailing `/` every file under a directory; a glob that matches
  no file, a glob of `entries` that matches only installed files other than markdown, which no
  level reads, and a file both levels match, are findings. A manifest that declares no such table is
  checked as before.
- minor: `[changelog]` declares the changelog crates, by `components` or, where it
  lists none, every Component whose `Cargo.toml` Cargo would publish; `categories`, in their order;
  `[changelog.category-components]`, the Components a category is restricted to; `unclassed`, the
  versions whose entries carry no category and no class; and `assembled` and `assembled-url`, the
  path of the assembled file, `CHANGELOG.md` by default, and the link each preamble gives for it.
- minor: `declared::PlanKind`, `declared::DELIBERATION_FILE`,
  `declared::DELIBERATION_SECTIONS`, `listing::frozen_file`, `listing::frozen_at`,
  `listing::frozen_document`, `listing::Frozen`, `Model::frozen`, `Model::set_frozen` and `table::Anchor::is_milestone` in
  `knowledge-architect-model`.
- minor: `slashed` in `knowledge-architect-model`, and in the module `extension` of
  `knowledge-architect-check` and `knowledge-architect`, spells a project-relative path with `/` on
  every system, as the checker spells every such path it prints or writes in a repair; an extension
  that writes one into a finding or a generated file calls it, where `Path::display` would write
  `\` on Windows.
- minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- minor: `Manifest::citation_free`, `declared::CitationFree`, `declared::Glob`,
  `declared::Level` and `table::INSTRUCTIONS_KIND` in `knowledge-architect-model`.
- minor: `Manifest::changelog`, `declared::ChangelogTable`, `Model::changelog_crates`,
  `Model::set_changelog_crates`, `listing::keeping_row`, and the module `changelog` in
  `knowledge-architect-model`: the changelog crates read from Cargo, the parse of a crate's
  changelog, its expected preamble and its read with no manifest, `read_preamble`, the assembled
  file's text, its layout with no header over crates each placed by a table of its own,
  `assembled_body_by_table`, the entries of a section it has no place for, `unplaced`, and the
  refusal its writers share.

#### knowledge-architect

- minor: `worklist --seeds-from` takes a plan document's directory or its `README.md`, and
  seeds from that `README.md`'s section "What is already decided"; it refuses a harvested slice.
- minor: `changelog <package> --from <version> [--to <version>] [--package <name>]…` prints
  the changelogs of the packages a Cargo project depends on, over the versions above `--from`, up
  to `--to` included where given, `Next release` never, in the layout of an assembled changelog
  with no generated header, the named package first under each category, then the others by
  package name. It reads the resolved graph by `cargo metadata --format-version 1 --manifest-path
  <root>/Cargo.toml --locked --offline` at the project's root, so it writes no file and reaches no
  network, and each package's `CHANGELOG.md` beside its `Cargo.toml`, in its newest version, each
  package's entries placed by the categories and the unclassed versions its own preamble states.
  It reads every package whose `repository` equals the named package's, the named package alone
  where it sets none, or, with `--package`, exactly the named set. A package with no readable
  `CHANGELOG.md`, naming the file, every line of a preamble of no shape the read takes and every
  line the parse could not read, whatever its section, and, in a section of the range, an entry of
  a category its preamble does not list or with no tag in a classed version, each naming the file
  and the line, are reported after the layout, exit 1. A root with no `Cargo.toml` is exit 2, since
  it holds no Cargo project for the command to read; Cargo's failure, as over a lock file that a
  pin's edit left stale, is exit 2 with Cargo's message and the repair of `cargo fetch`, and so is a
  name the graph does not hold; a value of `--from` or `--to` that is no version, and a `--to` not
  above `--from`, are refused while parsing, exit 2.
- minor: a passing `worklist --verify` writes `closing-sections.md`, every report's
  `## Decided` and `## Met outside the task` in the order of `agents.txt`, at every occasion. Each
  verdict file holds its act verdicts whole under `## Act verdicts`, then its light verdicts,
  `constrains` or `touches` with the action `respect` or `none` and an empty `owner-question`, as
  their lines under `## Light verdicts`, with no entry text; the line `--verify` prints per subject
  counts its act verdicts.
- minor: `declared::PlanKind`, `declared::DELIBERATION_FILE`,
  `declared::DELIBERATION_SECTIONS`, `listing::frozen_file`, `listing::frozen_at`,
  `listing::frozen_document`, `listing::Frozen`, `Model::frozen`, `Model::set_frozen` and `table::Anchor::is_milestone` in
  `knowledge-architect-model`.
- minor: `slashed` in `knowledge-architect-model`, and in the module `extension` of
  `knowledge-architect-check` and `knowledge-architect`, spells a project-relative path with `/` on
  every system, as the checker spells every such path it prints or writes in a repair; an extension
  that writes one into a finding or a generated file calls it, where `Path::display` would write
  `\` on Windows.
- minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- minor: `Manifest::citation_free`, `declared::CitationFree`, `declared::Glob`,
  `declared::Level` and `table::INSTRUCTIONS_KIND` in `knowledge-architect-model`.
- minor: `Manifest::changelog`, `declared::ChangelogTable`, `Model::changelog_crates`,
  `Model::set_changelog_crates`, `listing::keeping_row`, and the module `changelog` in
  `knowledge-architect-model`: the changelog crates read from Cargo, the parse of a crate's
  changelog, its expected preamble and its read with no manifest, `read_preamble`, the assembled
  file's text, its layout with no header over crates each placed by a table of its own,
  `assembled_body_by_table`, the entries of a section it has no place for, `unplaced`, and the
  refusal its writers share.
- minor: `changelog`, `ChangelogRequest` and `VersionRange` in
  `knowledge-architect-query`, the logic of the command `changelog`, and `cli::ChangelogArgs` with
  the variant `cli::Command::Changelog` in `knowledge-architect`, a binary that flattens
  `cli::Command` offering the command with no change.
- minor: `transcript show --to <text>` and `--to-line <n>` end the output at a
  message, and `transcript show --redact` replaces the machine's private data in everything it
  prints, reading the owner's terms and an opt-in from the user-level file `redact.toml`, and
  prints the counts of the replacements last. The file sits under
  `$XDG_CONFIG_HOME/knowledge-architect` where that variable holds an absolute path, else under
  `~/.config/knowledge-architect`, and under `%APPDATA%\knowledge-architect` on Windows.

#### knowledge-architect-transcript

- minor: `ShowTo`, the end of `transcript show`, after the first line the owner typed
  that holds a text or after a line number, as `ShowOptions::to`; and the redaction of
  `ShowOptions::redact`, which replaces the machine's private data in everything `show` prints, by
  rows read from the project's roots, the home directory, the user name, the hostname, the e-mail
  addresses and the user-level file `redact.toml`, and prints the counts of the replacements last.
  The file sits under `$XDG_CONFIG_HOME/knowledge-architect` where that variable holds an absolute
  path, else under `~/.config/knowledge-architect`, and under `%APPDATA%\knowledge-architect` on
  Windows; a home directory or an `APPDATA` unset or empty, and a file that cannot be read or is
  refused, are an error before anything is printed.
- minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

#### knowledge-architect-query

- minor: `worklist` with `WorklistMode::Write` takes as `seeds_from` a plan document's
  directory or its `README.md`, and seeds from that `README.md`'s section "What is already decided";
  it refuses a harvested slice.
- minor: `worklist` with `WorklistMode::Verify`, when every report passes, writes
  `closing-sections.md`, every report's `## Decided` and `## Met outside the task` in the order of
  `agents.txt`, at every occasion. Each verdict file holds its act verdicts whole under
  `## Act verdicts`, then its light verdicts, `constrains` or `touches` with the action `respect` or
  `none` and an empty `owner-question`, as their lines under `## Light verdicts`, with no entry text;
  the line it prints per subject counts its act verdicts.
- minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- minor: `changelog`, `ChangelogRequest` and `VersionRange` in
  `knowledge-architect-query`, the logic of the command `changelog`, and `cli::ChangelogArgs` with
  the variant `cli::Command::Changelog` in `knowledge-architect`, a binary that flattens
  `cli::Command` offering the command with no change.

#### knowledge-architect-testing

- minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

### Workflow

#### knowledge-architect-methodology

- patch: a plan document is a directory: its `README.md` is what the record
  searches read and holds every condition of a decided thread, its `deliberation.md` the Threads
  and Arguments, its `search/` the generated lines of each design discussion's search and of each
  design audit, committed as `discussion-<n>.txt`, numbered as the discussion is, and
  `design-audit-<n>.txt`, numbered per audit, and its `transcripts/` the trimmed transcript of each
  design discussion that reaches a convergence checkpoint on the full path, as `<n>.txt`, a slice's
  only where such a discussion rewrites that slice alone. A transcript runs from the message where the
  discussion begins to the owner's word on its last checkpoint table, extracted with one
  `transcript show` with `--redact` per session, the last one ending at the owner's word with `--to`
  or `--to-line`, and is committed in the commit that adds or rewrites the plan document, after a
  read of the file that removes every credential and token, the pasted material the owner marks and
  any private data `--redact` left; it is pushed with its branch, with no word of the owner for it. A plan item attributes the
  owner's words, citing the round, and "What is already decided" keeps only the verdicts whose
  outcome changed something, linking the discussion's `search/discussion-<n>.txt` for the rest.
- patch: a landed slice is moved under its milestone's `harvested/` in a commit of
  its own after its review, where it was deleted, and leaves with its milestone's directory. No
  commit modifies a file there, or adds one other than by that move, and the standing-state
  reviewer reports a commit of the branch that does. A
  slice audit's search takes as its work the milestone's `README.md` and the slice's, seeds from the
  slice's `README.md`, and takes as `--since` the commit that last changed it.
- patch: an issue entry holds the owner's words verbatim where the owner asks it to
  keep them, marked as quoted on the owner's request, as input to a later discussion and never as
  the ground of a ruling; the rest of the entry attributes, as before.
- patch: a new agent, the code-split scout, reads a draft
  of a plan document, or the `README.md` of the slice or the spec a design audit reads, and the code
  its work touches, and reports per module and per Component each signal for a split and each signal
  against one, and each part of the work that belongs to no existing Component; it decides nothing, writes its report in its scratch directory with a shell
  redirect, and its report is never committed. The design skill dispatches it at the
  grounding of a discussion that expects its full path, once the draft exists and before the record
  search, each signal in a unit the work writes into opening a thread and each one outside the
  work's area routed as met outside the task; the planning skill dispatches it again at each design
  audit, of a slice or of a spec, where each split the planned steps do not take is a gap.
- patch: module guidelines, in the development skill, the code-shape reviewer and
  the scout: a module holds what one review reads against one reference, with signals for and
  against a split, and size a signal only as a file a session cannot read whole. Moving code a change
  does not write, between modules or out of one, is a split, never done inside the change: a step of
  the plan document, or commits of its own before the work. The code-shape reviewer reports a signal
  over code the branch does not write under a heading of its own, for the session to route; a split
  met outside the work is no fix in a commit of its own, since it is a design decision.
- patch: a split the work needs is planned as a step before the work or the harvest
  that needs it, or a slice of its own in a milestone, never left to the implementer. A split signal
  over code the work does not write, a doc comment added to it not counting as writing it, that the
  design discussion or the planning weighs and finds the work does not need, and that the signals
  against a split do not outweigh, becomes an issue of kind `design`, whose re-entry point is the
  design or the planning of the next work that changes that code; so does one met where the work is
  implemented or reviewed, where its routing as met outside the task opens an issue, and the
  code-shape reviewer names that kind and re-entry point beside each split signal it reports. An
  outweighed signal owes no issue. The move of a split lands
  in commits that hold the move alone, each building and passing the project's checks. At planning,
  the session runs `worklist --out` with the `README.md` files the design audits will take as the
  work, and plans a split of each design subject the harvest writes into that a notice names; a
  subject split met outside planned work stays a fix in a commit of its own.
- patch: the fragment on when to split holds the occasion of a Component's creation
  or split alone, and a new fragment on how to split, in the design and development skills, holds
  the load of the component-creation skill and the signals of a wrong cut. The component-creation
  skill's description and the primer's list name a scout's signal for a Component's split as a
  moment of the skill.
- patch: the retrospective's standing question on rules about splitting asks about
  the split of a Component's code into modules and of a design home into subjects, beside the split
  into Components.
- patch: the heads a harvest will touch are listed in the plan document's "What is
  already decided", a milestone's in each slice's spec, drawn from a search, not from memory: of
  the heads `show` lists as citing each decision the work changes, and those a grep of the changed
  rule's wording returns in every Component's design home, the list keeps each whose text the
  harvest will change, and a list that keeps none names the search it ran; once the list exists, one design-record auditor agent judges them, as a drafter scoped to the list,
  never the axis's saved workflow, a list of more than 60 heads cut into groups that share a
  calibrated sample; each head it finds non-conformant gets a step that conforms it before the
  harvest, or a slice of its own, an edit that writes no new argument and changes no word of the
  owner being the step's work, a move to the Component the record settles included, one that must
  write what the head's argument does not hold going to the design skill, and one that would relax
  the owner's words going to the owner. Each design audit runs the auditor again over its harvest's
  heads, and a harvest that touches a head its list missed conforms it there and names it in its
  commit.
- patch: the decision-record reviewer and the design-record auditor, which host the
  shape rules on a head, report a head that argues a Component's existence and does not reason over
  a default criterion or the signals against a split, or names one with no reason.
- patch: the record search runs as the saved workflow
  `knowledge-architect-record-search`, which the install writes under .claude/workflows/, where the
  session dispatched every searcher and checked every report by hand: one agent runs
  `worklist --out` from the workflow's `args`, one record searcher agent per
  directory `agent-<n>` runs in parallel, as many at once as the harness admits and each of the rest
  as an earlier one returns, an agent writes each report returned as text into its `report.md`, and
  one agent runs `worklist --verify`, each failing report sent back to its searcher for at most
  `maxRounds` runs of the check, 3 by default. The searcher's description names the workflow and
  its `args`, and the design skill's grounding, the planning skill's design audit and the intake's
  grounding run it. The session edits nothing in the tree until it returns. A session that cannot
  run it, inside an agent, where the run is refused, or with no opt-in for the Workflow tool, which a
  standing authorization in the user's or the project's instructions gives, dispatches its steps by
  hand from the script.
- patch: the session reads each act verdict of a verdict file with its entry, and
  each light verdict as its line, running `show` on one that looks like a downgrade, and carries
  every searcher's closing sections from `closing-sections.md`; the design-conformance reviewer
  reads the verdict files the same way.
- patch: after an install that changes the installed files, the session tells each
  installed agent it dispatches for the rest of the session, whose definition the install changed,
  to read its definition from disk and to follow the disk where its copy differs.
- patch: a reversal repairs every text that points at or describes the old
  behaviour, the `README.md` of each Component that exposes it included; a plan document's "What is
  already decided" lists, for each decision its work reverses or rewrites, every text that reversal
  will repair, those `show` lists as referencing it and those a grep of its wording returns.
- patch: a review records each round, the axes dispatched together and the repairs
  of their findings, in the message of that round's last repair commit, or, where the round leaves
  no repair commit, of the branch's last commit, reworded. A record stays in the commit that holds
  it, and a later round's record names by subject each commit that holds an earlier one, where the
  record of the whole review moved to the last repair commit at each round.
- patch: the goal reviewer agent grades a term with two meanings
  in the project `blocks` only where its report names the act an agent taking the other meaning
  would take, and `minor` where the report names no such act, which the stop of a goal review's
  rounds, counting `blocks` findings alone, no longer counts.
- patch: a default awaiting the owner is recorded at the harvest like any other
  decision, without waiting for the owner's ruling, since an approval is no ground: a ruling that
  picks another shape is a repair after the harvest. A design head, a `rejected` entry, a tripwire
  and an issue entry name no one as the source of an argument or of an approval, and attribute only
  what a session could not derive from inside the project, a fact, a judgement of what is plausible
  or of expected use, the ranking of a cost no goal ranks, a choice among the readings a source
  permits and an act a goal reserves to the owner, each by where it first came from; a fork's
  choice is written "X over Y: the owner ranked <cost> above <cost>, which no goal ranks", or "the
  session ranked". A plan document's items and a commit message still attribute the owner's
  rulings and arguments.
- patch: at a retrospective intake, agents may establish any of the items a to h of a
  finding, its kind, its scope, a better fix, its route and the proposal included, the work divided as
  the primer says of any dispatched work, where only a to c could be dispatched and the session
  re-checked every verdict a proposal rests on. Each agent loads the intake skill whole, with each
  skill of the project that adds to it. An agent's verdict gets the independent verification the
  primer asks of a returned conclusion, by the session or by another agent. The session still decides
  each outcome, and reads itself the goal each finding serves or threatens.
- patch: a thread's item in a plan document's `deliberation.md` no longer names the
  durable home that will harvest it; the Harvest section of the `README.md` alone holds each
  thread's home.
- patch: for a Rust project, the setup skill's proposal of a crate's CRATES-IO.md
  proposes with it a glob matching each page under `all` in `[walk.citation-free]`, so the check
  reports any reference a page holds.
- patch: the setup skill's pin move, step 2, runs
  `<command> changelog knowledge-architect --from <old pin>` after `cargo fetch` and reads what it
  prints, where it read the binary crate's CHANGELOG.md in the registry. The pin move no longer
  gives a case for a project with no Rust, in step 1 or in step 2.
- patch: the setup skill no longer gives a project with no Rust a way to run the
  checker: its section "Pin the checker, and decide how it runs" no longer installs the binary into
  a directory of the project's own with `cargo install --locked --root`.
- patch: the setup skill's pin move lists, at step 2, each Migration entry that names by
  its title an axis's section of the project-audit skill, such as "The tripwire axis", or the
  goal-setting skill's section "Reviewing the whole goal set", and runs each at step 5, where it
  listed each entry that cited such a section as a reference: the changelogs of the checker's
  crates hold no reference.
- patch: a retrospective no longer asks whether the session or a subagent acted as if a
  rule of the primer were absent. It asks instead which instructions, installed or the project's
  own, a review, a check or the session itself caught the session not following before the merge,
  one line each: an installed one in the workflow's file, one of the project's own in the project's
  file. A slip caught before the merge is no finding of a retrospective, and is named in that
  answer alone. A project's intake gives those lines of its project file one section with no
  analysis per line, tallies them by instruction in one issue entry of the project, which it opens
  with the first row, and opens an issue on the delivery of an instruction whose rows come from two
  project files or more.
- patch: the setup skill lists what knowledge-architect asks of a project, in its section
  "What knowledge-architect asks of a project", and the setup verifies by reading each ask the
  check does not judge, before it finishes, showing the owner a change for each ask the project
  does not follow yet.

## 0.10.0

### Migration

#### knowledge-architect-check

- patch: the findings on the installed agent files, one missing, differing or unshipped, a
  deletion of one not staged, and a root CLAUDE.md that does not import the primer, no longer stop a
  run in phase 2: the last phase reports them, beside every other finding, in a check named `agents`
  on the `checked:` line, and a reference to what a missing file defined is reported beside them.
  `index`, `index --staged`, `id`, `worklist`, `new-component`, `check --fix`'s generated files and
  an extension's `prepare` no longer wait for them. A consumer's test that pins a stop in phase 2 on
  such a file changes.
- minor: `commits` reports a commit's tree whose `[walk]` rows, or an extension's generated list, keep the root CLAUDE.md out under the `claude` harness, as `check` reports it, in phase 2. A branch holding such a commit
  repairs it: no row may keep that file out.
- minor: the goals home, its goals and its head alike, cites only a goal or a register's
  home of the root; every other reference written there is a finding, a register's home of another
  Component, a design head, an issue, a path and a skill or an agent among them. A project rewords each goal that cites
  such an entry through goal-setting, its owner ruling each rewording, the draft mode of
  the goal-setting skill's section "Drawing out the owner's intent" serving where the citations touch few
  goals, and never by removing the backticks; the review of the whole goal set the standard's entry
  names may follow as work of its own.
- major: the register `goal` is carried by the project's root alone. A goals home in any
  other Component, docs/goals.md or docs/goals/, is a phase-2 finding that stops the run: a project
  deletes it where it holds no goal, and otherwise moves each goal to the root's goals home or turns
  it into a design head, by the goal-setting skill's section "Reviewing the whole goal set". This holds for
  every project the consumer's tests build, mock projects included. `init` and `new-component` write
  no goals home for a Component.
- minor: a goal is cited `goal@<id>` and the root's goals home by the kind `register` and the register `goal` alone, with no anchor. `goal@<anchor>@<id>`, `register@<anchor>@goal` and the same form with the anchor `*` are malformed, each
  finding naming the form with no anchor. A project respells its goal references, in its documents,
  its Rust comments and its mock projects, for instance with
  `perl -pi -e 's/\bgoal\@[A-Za-z0-9*_-]+\@/goal\@/g; s/\bregister\@[A-Za-z0-9*_-]+\@goal\b/register\@goal/g'`
  over its tracked Markdown and Rust files, its installed agent files apart, which the install
  rewrites.
- minor: a reference whose id, or whose path after its anchor, ends in a line number or a
  fragment, as `:<line>`, `:<a>-<b>` or `#<heading>`, and whose written form resolves to nothing,
  is judged again without the suffix: where that form resolves, the finding names it and asks to
  drop the suffix, and where it does not, the finding is the one that form meets, its repair saying
  to drop the suffix too. A suffixed reference whose written form resolves still passes, and a
  `planned` path whose path before the suffix exists is still told it points into it. One span
  that passed is now a finding: a suffix with no path before it, such as `planned@<anchor>@:12` in
  a plan document, which names no path. A project writes the path it means, and names the point
  inside the target in prose.
- minor: `commits` reports a commit whose message's ignore batch git refuses, as for a
  span naming a path beyond a symbolic link of the working tree, as a finding naming that commit;
  the run exits 1, where it printed the commit failed above `PASSED: no findings` and exited 0.
  Where a tree the span is judged in holds the path, the span is correct and the project runs
  `commits` again from a working tree that holds the path as that tree does; otherwise it rewords
  the span, as the finding says.
- minor: a register's `register.toml` whose bytes are not UTF-8 is one finding, under
  `check`, `check --staged` and `commits`, where it was read as absent; its group directories are no
  longer reported as undeclared, and an instance with none, which got no finding, gets this one. A
  project re-encodes the file as UTF-8.
- minor: the primer's import line counts only as the root CLAUDE.md's first line, exactly,
  with no space before or after it; anywhere else, the check `agents` reports that the root
  CLAUDE.md does not import the installed primer on its first line. A project moves the line to the
  top of the file, above its title. This holds for every project the consumer's tests build, mock
  projects included. `init` writes the import line first, then the title.
- patch: a backticked `#<id>` or `<word>#<id>` is read by no lint, where it was reported
  as the slug form the `@` grammar replaced wherever its id was an entry or its word an anchor or a
  kind. The dump of `Model::canonical_with` loses its `retired-slug-ref` rows. A consumer's test
  that pins that finding or those rows changes.
- patch: a register's `register.toml` that does not parse is one finding, and its group
  directories are no longer each reported as undeclared. A consumer's test that pins those
  findings changes.
- patch: a directory at a register instance's `README.md` or `index.md` path is no longer
  also reported as an undeclared group; the finding on the missing file names moving out what the
  directory holds, then its removal. A consumer's test that pins the group finding changes.
- patch: a `path@elsewhere@<path>` whose last segment, `.` apart, is `..` or absent, as
  `.`, `<dir>/..`, `/`, `:12` or `#x`, is no longer reported as resolving in this tree, as a
  directory of that tree. A consumer's test that pins that finding changes.
- patch: `commits` no longer reports a message's `path` reference to a target git ignores
  as not existing where no document of the commit's tree cites that target, as `check` already
  exempted such a reference in a file. A consumer's test that pins that finding changes.
- major: `CHECKS` holds four names, so its array type changes, and `foundation` no longer stops on the
  installed files. A consumer's test over the installed set asserts it in the report of `run_with`.
- major: `RetiredForm` and the variant `Observation::Retired` leave the `document`
  module of `knowledge-architect`, since no scanner rule reads the form they carried. A program
  that names either drops it.
- major: `Parsed::trouble` holds an `Option<Trouble>`, where it held an
  `Option<String>`. `Trouble`, exported by the `document` module, holds the statement, `what`, and
  its repair, `action`. A program that read the string reads `what`, and `action` for the repair.

#### knowledge-architect-gates

- major: the struct `GatesArgs` of `knowledge-architect-gates` gains the field `ci`, the
  flag `--ci`, so a value built with every field named adds it, or takes `..Default::default()`.
- patch: a gates run that could not start, refused before any gate ran, such as by a pipe
  on stdout, exits 2 rather than 1; a gate that ran and failed still exits 1. The setup's
  maintenance crate main, in the setup skill's section "In a Rust project", exits 2 too when the
  gates are run outside the project. A script that reads 1 as the gates' refusal reads 2, and a
  project's main copied from the setup changes its `Gates` arm's `ExitCode::FAILURE` to
  `ExitCode::from(2)` to match.

#### knowledge-architect-model

- patch: a backticked `#<id>` or `<word>#<id>` is read by no lint, where it was reported
  as the slug form the `@` grammar replaced wherever its id was an entry or its word an anchor or a
  kind. The dump of `Model::canonical_with` loses its `retired-slug-ref` rows. A consumer's test
  that pins that finding or those rows changes.
- major: a location that declares the register `goal` in its `registers` list is refused
  that register, a finding; a manifest that names it there stops being accepted as it was. A project
  removes `goal` from the row and moves the location's goals to the root's goals home.
- major: `RetiredForm` and the variant `Observation::Retired` leave the `document`
  module of `knowledge-architect`, since no scanner rule reads the form they carried. A program
  that names either drops it.
- major: `Parsed::trouble` holds an `Option<Trouble>`, where it held an
  `Option<String>`. `Trouble`, exported by the `document` module, holds the statement, `what`, and
  its repair, `action`. A program that read the string reads `what`, and `action` for the repair.

#### knowledge-architect

- patch: the findings on the installed agent files, one missing, differing or unshipped, a
  deletion of one not staged, and a root CLAUDE.md that does not import the primer, no longer stop a
  run in phase 2: the last phase reports them, beside every other finding, in a check named `agents`
  on the `checked:` line, and a reference to what a missing file defined is reported beside them.
  `index`, `index --staged`, `id`, `worklist`, `new-component`, `check --fix`'s generated files and
  an extension's `prepare` no longer wait for them. A consumer's test that pins a stop in phase 2 on
  such a file changes.
- minor: the primer's import line counts only as the root CLAUDE.md's first line, exactly,
  with no space before or after it; anywhere else, the check `agents` reports that the root
  CLAUDE.md does not import the installed primer on its first line. A project moves the line to the
  top of the file, above its title. This holds for every project the consumer's tests build, mock
  projects included. `init` writes the import line first, then the title.
- major: `show` refuses a goal or the root's goals home written with an anchor, exit 2, as
  malformed; `id`, `show` and `worklist` print a goal as `goal@<id>`; and `worklist` gives every
  agent the root's goals as title lines, and no other.
- major: `worklist --verify` judges reports whose lines give each entry a verdict, an
  `against`, an action, an `owner-question`, a quotation of the entry's text and a reason, after the
  seed field, with `## Decided` and `## Met outside the task` closing each report, and refuses a
  report filled with a grade and a relation; it writes `verdicts-<subject>.md` per subject of the
  work and `generated-lines.md`, or `gaps.md` and `fit-lines.md` at a design audit, and no longer
  writes `bears.md` and `may-bear.md`. A project whose own skill, agent or script names those two
  files, or the grades `bears` and `may-bear`, rewrites it to the verdict files and the verdicts, as
  the record searcher agent describes them.
- major: `transcript list` and `transcript search` refuse a `--since` date that is no day of the
  calendar, such as `2026-13-45` or `2026-02-30`, exit 2, where they took it as text and answered. A
  script that passes such a date passes a real one.
- major: `cli::run` refuses a value of `cli::CheckArgs` that sets both `fix` and `staged`, and a
  value of `cli::WorklistArgs` that sets a bound or a seed beside `verify`, as the command line does. Before, a
  value built by hand with both of the first ran as `fix`. A binary that builds no such value changes nothing.
- major: the module `knowledge_architect::testing` leaves. An extension's tests add the package
  `knowledge-architect-testing` to their dev-dependencies, at the exact version of `knowledge-architect`, and import
  `foundation`, `run_with`, `Phase`, `Report`, `Stop`, `Structure` and `CHECKS` from `knowledge_architect_testing`.
- major: `cli::WorklistArgs` gains the public fields `work`, `subjects`, `since`,
  `seeds_from` and `check`, and `cli::run` refuses a value that sets any of the first four beside
  `verify` or `check`, or `check` beside `out` or `verify`. A program that builds the struct by a
  literal adds them, empty or `None` for the run it made before.
- major: `cli::TranscriptShowArgs` gains the public field `from_line`, the flag
  `--from-line`, so a program that builds the struct by a literal adds it, `None` for the run it
  made before.
- major: `RetiredForm` and the variant `Observation::Retired` leave the `document`
  module of `knowledge-architect`, since no scanner rule reads the form they carried. A program
  that names either drops it.
- major: `Parsed::trouble` holds an `Option<Trouble>`, where it held an
  `Option<String>`. `Trouble`, exported by the `document` module, holds the statement, `what`, and
  its repair, `action`. A program that read the string reads `what`, and `action` for the repair.

#### knowledge-architect-testing

- major: the module `knowledge_architect::testing` leaves. An extension's tests add the package
  `knowledge-architect-testing` to their dev-dependencies, at the exact version of `knowledge-architect`, and import
  `foundation`, `run_with`, `Phase`, `Report`, `Stop`, `Structure` and `CHECKS` from `knowledge_architect_testing`.
- major: `CHECKS` holds four names, so its array type changes, and `foundation` no longer stops on the
  installed files. A consumer's test over the installed set asserts it in the report of `run_with`.

#### knowledge-architect-methodology

- patch: a goal is a purpose of the project as a whole, a scope that bounds whom or
  what the purposes serve and names the design it excludes, or a ranking between two purposes that
  holds across decisions. Any other statement is design, a Component's purpose included: it is the
  statement of the design head that argues the Component's existence, in the root's design home.
  Every goal sits in the root's goals home, one file or a directory of files behind a `README.md`,
  and no other Component and no location states one. The goal standard, which goal-setting and the
  goal reviewer apply, asks a goal to keep its meaning in the project emptied of its design and its
  code, so it names no part that exists by a design choice, a Component included; to state one
  direction, a question of when, how much or by what means being left to a design head; to rule out
  nothing the owner has not ruled out knowingly, only ruling out what another goal requires being a
  contradiction; to state no measure, what would show it met and how the project pursues it being
  design; and to refine no other goal, a statement grounded on another goal being a design head that
  cites it. A goal's body holds no list of cases, and an example only where the statement alone
  would be read in the wrong direction. The goals home cites only goals and the root's homes of
  registers. The head of the root's goals home states what the project is
  for as a whole and the few definitions its goals share, and restates no rule of goal-setting. A
  project brings its goals to the standard by
  the goal-setting skill's section "Reviewing the whole goal set": each goal of a Component moved to the
  root's goals home or recorded as a design head, the two goals the setup skill proposed for a
  maintenance tool among them; each measure, "It is met while", and each line stating that a goal
  refines another, removed; each Component's goals home deleted, as the `checks` entry on goals homes above says; each Component's
  purpose recorded as the statement of the head that argues its existence; and each reference to a
  goal that moved or left re-pointed.
- patch: a design head that derives a constraint from a goal states that constraint
  in one sentence beside its reference to the goal, and an intent of the owner cited as a head's
  ground is a goal to draft only where it states a purpose of the project, a scope that bounds one
  or a ranking between two, and is otherwise an argument or a choice at a fork. Run the
  design-record axis of the project audit,
  the project-audit skill's section "The design-record axis", after the review of the whole goal set, which changes the goals the heads cite: it brings each
  head that cites a goal or the owner's intent to these rules in the branch.
- patch: knowledge-architect asks every Rust target project to carry the maintenance
  crate, whose commands run as `cargo x <command>`, and the setup skill no longer offers a Rust
  project a local install of the checker. A Rust project that runs the checker from a local install
  adds the crate, as the setup skill's section "In a Rust project" shows, and drops the install. A
  maintenance crate adds the dependency `knowledge-architect-mutate`, pinned exactly at the
  checker's version like its other two, and the `mutate` command of that section's main.
- patch: the setup skill asks a crate the project publishes to warn on
  `missing_docs`, `clippy::missing_errors_doc` and `clippy::missing_panics_doc`, which the clippy gate
  turns into failures: a project adds the `[lints]` tables the setup skill's section "In a Rust project"
  shows to each published crate, and writes the documentation they report.
- patch: the development skill now covers developing a project's
  Rust code; a project with a development skill of its own cuts it to what is particular to it, an
  overlay that only adds to the installed one.
- patch: a decision about how Components depend on each other belongs in the root's
  design home only where it constrains more than one of them, and a rule that one Component does not
  depend on another belongs in that Component's. A head of the root's design home that only rules
  out a dependency of one Component is a head in the wrong Component, which
  the project-audit skill's section "The design-record axis" finds.
- patch: the setup asks every crate to forbid `unsafe` code, `unsafe_code = "forbid"`
  in its `[lints.rust]` table, which the clippy gate turns into a refusal; a crate that needs
  `unsafe` denies the lint instead, allows it at each site with a `// SAFETY:` comment, and warns on
  `clippy::undocumented_unsafe_blocks`, as the setup skill's section "In a Rust project" shows. A
  project adds the table to each crate, its maintenance crate included, which `init --rust` now
  writes with it.

### New features

#### knowledge-architect-check

- patch: a finding names the repair its cause needs, and each case with its repair where
  the causes need different ones, in every family below; under `check --staged`, a missing or
  out-of-date register index names `index --staged`.
- patch: the reference findings: a suffixed `path@*@<file>:<line>` names the form without
  the suffix; a `planned` path outside the plans directory whose target exists names its `path`
  form; a target that does not resolve is told "repair the pointer, or delete it"; a link target
  refused for a `..`, a `.` or a leading `/` names the plain link where the target lies under the
  file's directory and a `path` reference otherwise; an unanchored path that reaches an existing
  file through a `..` or a leading `/` is no longer offered the `planned` form; the plain-word
  lint's repair for a design entry names the rename alone.
- patch: a slug defined twice names, beside keeping one definition, the new id two
  distinct entries that share it need; a slug written where it defines nothing names the
  reference form of what it resolves to; a slug inside a plan's item sections is told its site.
- patch: the manifest's complaints name the edit each needs: a register's `dir` outside
  the id grammar, an opt-in register's `components` row, each complaint on a register's
  declaration, and an anchor name refused, as reserved, as a kind's name, as shared or as one no
  reference can spell, each renamed where that name is declared, and a `[project] components` row
  that spells the root deleted.
- patch: phase 2 names the repair of each cause: a document whose parse cannot be
  trusted, by its cause, a deletion not staged, a directory in its place, bytes that are not UTF-8,
  an HTML comment that never closes, a Rust source the parser cannot read; a blob git's object store
  lacks; a README.md that is a directory; a line of `-` or `=` under a paragraph meant as no
  heading; a root CLAUDE.md kept out of the walk, by a walk row, an extension's table, or
  `harness = []`; a symlink at a generated path, removed so the file is generated in its place.
- patch: the `agents` findings name the step before the install: a shipped file git does
  not list, by a directory in its place or an ignore rule; a directory in an installed file's
  place, whose content is moved out before its removal; an unshipped file of the namespace that is
  the project's own, renamed out of it first.
- patch: the `generated` and `registers` findings: a generated file that cannot be read
  as UTF-8, or a directory at its path, is named as such, the directory's content moved out before
  its removal; a missing index names one repair in both
  families; a file of another suffix in an instance names a rename; a declared group with no
  directory names its first entry; a frontmatter block that does not parse, a missing block, an
  undeclared key and a misplaced owed subsection name the repairs their register admits; a
  `register.toml` that does not parse names its one valid shape.
- minor: the package `knowledge-architect-check` holds the checks and the logic of the commands that run them
  or install the workflow as typed functions, with no clap in them, in its module `commands`. A project keeps naming
  `knowledge-architect`, whose every public path stays, and which still holds the binary `klarch`.
- minor: the package `knowledge-architect-model` holds what knowledge-architect reads of
  a project, the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver, for a
  tool that needs them and no check. Every public path of `knowledge-architect` stays. `Model` and
  `Manifest` are that crate's types, so the methods of theirs the checker calls, such as
  `Model::listing`, are public through `knowledge-architect` too. The summary's checker-source line and
  the `cargo clean` of the foreign-build refusal name the crate.

#### knowledge-architect-gates

- minor: the gates' flag `--ci` sets `KNOWLEDGE_ARCHITECT_CI=1`, `CI_VAR`, in every gate's
  environment, so a project's test that needs a tool a machine may lack skips without it locally and
  fails without it on CI, which passes the flag.

#### knowledge-architect-mutate

- minor: the published crate `knowledge-architect-mutate`, the hand mutation: `run`
  applies one mutation the caller writes, runs a command against it and restores the file, over
  uncommitted work, and `restore` unwinds a run that was killed. A maintenance crate carries it as
  `cargo x mutate`.

#### knowledge-architect-git

- minor: the published crate `knowledge-architect-git`, every question the checker
  asks git, as a library: the walk's listing, the ignore batch, the dates of a listing's last change,
  the trees, blobs and messages of a commit or of the index, the commit a revision names, and the
  paths a commit and the work tree differ by. The checker depends on it, so a
  project that names `knowledge-architect` gets it with no change.

#### knowledge-architect-model

- minor: the package `knowledge-architect-testing` holds what an extension's tests need to run the checks over a
  mock project, and `Entities::definition_findings` of `knowledge-architect-model` reads phase 3's findings.
- minor: the package `knowledge-architect-model` holds what knowledge-architect reads of
  a project, the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver, for a
  tool that needs them and no check. Every public path of `knowledge-architect` stays. `Model` and
  `Manifest` are that crate's types, so the methods of theirs the checker calls, such as
  `Model::listing`, are public through `knowledge-architect` too. The summary's checker-source line and
  the `cargo clean` of the foreign-build refusal name the crate.

#### knowledge-architect

- minor: the package `knowledge-architect-create` holds the logic of `init` and `new-component` as typed functions,
  and the rule on a project's name, `check_name`, which a declaration calls while parsing.
- patch: the refusals name the repair of each cause: a commit's tree that does not load
  under `commits`, by a range reaching before the manifest, a git read or an extension; a manifest
  the staged tree or a commit holds as a symbolic link or a submodule, replaced by the file; the
  staged tree's under `check --staged`, `index --staged` and `check --fix`, on the line under the
  reason; a range that does not resolve, fetching or correcting each revision it names; a citation
  of a range commit by SHA, writing enough digits; a binary of another version, or one refused a
  `"fixture"` or `"self"` pin; a missing or symlinked destination of a generated file; a staging of
  the generated files git refuses; an extension that cannot prepare, under `check`, `index` and
  `check --fix` too; the note on untracked files names the findings' own repairs.
- patch: `init` outside every git worktree names each file of the installer's namespace it removes, as
  `fixed: removed <path> (installed)`, since no git holds a copy of it.
- patch: the `checker source:` line of `check` and the `cargo clean` of the refusal of a foreign build name `query`,
  `transcript` and `create`.
- minor: `transcript` labels a shell command the owner ran with the `!` prefix `owner-shell`, a role `--role`
  takes, and its output `injected shell-output`; it labels an interrupt that carries no `interruptedMessageId`
  `owner-interrupt` by its whole text, shows the first line of a forked subagent's file as `injected fork-context`,
  naming the parent's line up to which the fork inherits its context, in place of the copy of the parent's dispatching
  call the fork's file holds, and labels the message lines of a file with no field `unlabelled`, where it labelled
  them by a leading tag.
- minor: `worklist --out` takes `--work <path>` for each file of the work, whose words leave
  the bound, `--subject <id>` for each subject of the work, `--since <commit>`, which marks the entries
  whose file changed since the commit, and `--seeds-from <plan>`, which takes as seeds the design and
  declared-register entries a plan document's section "What is already decided" cites; it writes
  `work.txt`. It packs by search unit, each Component and declared location, a search unit above half
  the bound getting agents of its own, gives an agent the heads, the entries of declared registers
  and the `rejected` entries its entries cite and another agent grades, read only, and the goals as title lines, the goals graded by goal agents,
  under a default bound of 40,000 words, where it was 25,000.
- minor: `worklist --check <dir>/agent-<n>` judges one agent's report by the rules of
  `--verify`, with the same findings, and writes and removes no file, so a record searcher checks
  its own report while the other agents still fill theirs.
- minor: `transcript show --from-line <n>` starts at the first kept line numbered `n` or above, such as the
  agent's line where a piece of work begins; it excludes `--from`.
- minor: the header of every `transcript` verb names each text the harness cut before writing it, with its
  file and line, the count of characters left out, and the file the harness names as holding it whole; the output
  of a command the owner ran is read for none.
- patch: `transcript search --role tool` keeps the tool lines, where it kept none; two `sessionId`s
  sharing their first 8 characters take two handles, `#2` on the later, where they took one and `show` named the
  first; `transcript show` prints the header before a session it cannot name; the header names, as a gap, each file a run over one project leaves out because its first
  chain line holds no `cwd`.
- patch: `transcript` labels a command the harness writes with no `commandRun`, as `/compact` and `/restart` do,
  `owner-command`, named by its `<command-name>` tag, and its output `injected command-output`, where it labelled the
  `user` lines `unlabelled` and reported the `local_command` lines as a gap.
- minor: the package `knowledge-architect-model` holds what knowledge-architect reads of
  a project, the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver, for a
  tool that needs them and no check. Every public path of `knowledge-architect` stays. `Model` and
  `Manifest` are that crate's types, so the methods of theirs the checker calls, such as
  `Model::listing`, are public through `knowledge-architect` too. The summary's checker-source line and
  the `cargo clean` of the foreign-build refusal name the crate.

#### knowledge-architect-transcript

- minor: the package `knowledge-architect-transcript` holds the reader of Claude Code's session transcripts and the
  logic of `transcript`, as a typed function that takes the project's root, and the rules on its date and its pattern,
  `check_since` and `check_pattern`, which a declaration calls while parsing.

#### knowledge-architect-query

- minor: the package `knowledge-architect-query` holds the logic of `show`, `issues`, `tripwires`, `anchors`, `id` and
  `worklist` as typed functions, and depends on nothing of the checks, for a program that consults a record.

#### knowledge-architect-testing

- minor: the package `knowledge-architect-testing` holds what an extension's tests need to run the checks over a
  mock project, and `Entities::definition_findings` of `knowledge-architect-model` reads phase 3's findings.

### Workflow

#### knowledge-architect-methodology

- patch: each question a goal-setting batch's record or a review of the whole goal
  set puts to the owner is labelled `G<n>`, numbered within that record.
- patch: the goal reviewer grades each finding `blocks`, `asks` or `minor` beside its
  route, and puts a goal's reach to the owner instead of proposing a narrower wording; it reports as
  `blocks` a goal that is no purpose, scope or ranking, a goal outside the root's goals home and a
  measure, and as `asks` a statement that a goal refines another and a clause that closes a question
  of when, how much or by what means; goal-setting's
  reviews in rounds, a draft batch and the whole goal set alike, stop when a round leaves no `blocks`
  finding on wording the previous round read, or put the stop to the owner when that count does not
  fall, or from the second round where every such finding is a contradiction; a goal the owner
  rewords is read in the next round of the same review, whose count goes on; the whole-set review no
  longer stops at a fifth of its first round's count.
- patch: a development skill, installed as the development skill: claims with
  tests shown to discriminate by `cargo x mutate`, a default shape of code, in which an integrated
  test drives the project through its public API, the gate, the commit's claim check, the review
  axes for code, the conditional performance step on a declared path, and an optional diff
  mutation sweep with cargo-mutants.
- patch: three review agents, the adversarial reviewer and
  the spec-first reviewer, dispatched at development checkpoints, and
  the code-shape reviewer, in the review before a merge, which also sends
  the code-claims reviewer on a diff's statements about code and on the
  documentation of a changed public interface.
- patch: a skill for creating or splitting a Component,
  the component-creation skill: the default criteria of a Component, the
  intermediate Component, which holds the design that the Components nested under it share and no
  Rust code of its own, the signals against a split, the mapping of every Component that holds Rust
  code to one crate, the shapes, among them a top-level binary crate and a shared test Component of
  integrated tests, the naming, and the procedure of a creation or a split, which records the new
  Component's purpose as the statement of the design head that argues its existence, in the root's
  design home, and writes no goal for it. The design and
  development skills send a session to it where work belongs to no Component or a Component gains a
  second reason to change, and the setup skill points to it for
  the criteria and the naming. A project with a skill of its own for this activity reads it against
  the installed one.
- patch: the decision-recording skill sends a principle on how the code of several
  Components is written to the lowest intermediate Component enclosing them all, or to the root where
  none does, and a principle stated for a kind of Component, or a decision on their shape, packaging
  or layout, to the root; and a reversal's successor to the Component its rule on the owning
  Component gives it, the incumbent leaving its own home in the same change, where the successor
  stayed in the incumbent's Component.
  The primer states that a Component is bound by the design of the root and of every intermediate
  Component enclosing it, so a reading of its design home includes theirs.
- patch: the design skill's search of the record runs once a discussion's shapes
  settle, with the draft of the document that will carry the deliberation as its work, each thread a
  subject, and before any thread closes: until then a word of the owner that would close a thread
  leaves it presumed settled, and once the search has run the thread closes on that word, an entry
  the search returns being routed as the primer routes a premise. On the full path the planning
  skill starts there and writes the draft, the spec's sections that carry the design, in the
  session's scratch space; on the in-change path and for bounded work the draft is the commit
  message's. The round after the search states the outcome of each verdict other than `unrelated`.
- patch: the record searcher gives each entry a verdict of its register, an action,
  the subjects it is against, a quotation of the entry's text that `worklist --verify` checks, a
  reason, and a question for the owner where only the owner can answer, and closes its report with
  its decisions and what it met outside the task. The session acts on each verdict by its action,
  reads the verdict files or hands them to agents it dispatches, reads an entry whole only where it
  reasons over it, and puts each question to the owner; it no longer reads whole the entries graded
  `bears`, nor lists those graded `may-bear` it left unread. The commit message of an in-change
  deliberation or of bounded work carries the lines of `generated-lines.md`.
- patch: the design audit of a slice or a spec runs the search with `--seeds-from`
  its spec, a slice's own and not the milestone document, `--since` the commit that last changed it,
  and the subject `slice-audit` or `spec-audit`; it reads `gaps.md`, where a gap on an entry marked
  `changed-since` is one the spec's design could not have read in its current text, and carries
  `fit-lines.md` in its commit message.
- patch: the retrospective intake clusters its findings before its search, and each
  cluster or lone finding is a subject of the search; it acts on each verdict by the act the intake
  states for its action, and the analysis holding a cluster carries the generated line of each entry
  given a verdict against it.
- patch: the design-conformance reviewer reads the verdict files of the search beside
  the record and reports a verdict left unanswered; its axis is owed at the merge of a branch whose
  commit message carries a generated line with a verdict other than `constrains` and `unrelated`.
- patch: the agent-facing-text standard counts as a structure the work did not need
  only one imposed on what an agent decides by its judgement, that the work can be carried out as
  intended without and that another instruction needs to vary, so a structure a command or the
  checker carries out, which no agent decides, is no such cause for a reviewer, an auditor or an
  intake.
- patch: the retrospective asks whether a rule about code or tests, or about
  splitting the project into Components, proved too hard or too strict, or was followed against the
  work's interest.
- patch: the standing-state reviewer and the tripwire auditor run no `git fetch`:
  where a horizon names release tags that the repository does not hold, they list the remote's with
  `git ls-remote --tags <remote>`, `<remote>` the remote the main branch is fetched from, and report
  the horizon as not counted, naming `git fetch --tags` for the dispatcher to run in its own
  checkout, as they already did for a shallow clone with `git fetch --unshallow`.
- patch: the primer's table of what the owner brings drafts an intent as a goal only
  where it states a purpose of the project, a scope that bounds one or a ranking between two, as
  the goal-setting skill's section "A goal, and what is not one" tests them, and no goal or recorded decision
  already serves it against every rival it is cited to defeat; any other intent of the owner is an
  argument or a choice at a fork. A pick of the owner at a fork is first asked whether it shows a
  ranking between two purposes that holds across decisions, which is then a goal to draft, where it
  was asked whether a missing goal ranks the shapes. A session therefore keeps the owner's reason
  for a shape as an argument in the head, and the project audit puts an intent cited as a head's
  ground on the owner list as a goal to draft only where it is of those three kinds.
- patch: a design head that derives a constraint from a goal states that constraint
  in one sentence beside its reference to the goal, as the primer, the decision-recording and design
  skills, the decision-record reviewer and the design-record auditor now say.
- patch: a line of a turn's "Decided" section for a decision that turns on a reading
  of a goal, an implementation choice included, names the goal, the reading taken and the rival
  that reading defeats. A decision turns on a reading where the rival would stand under another
  reading the goal's words admit; where no argument ranks two readings that move the work in
  different directions, nothing is decided and the question goes to the owner, per
  the primer's section "Decisions reported at the end of a turn".
- patch: goal-setting drafts the goals of the project, in the root's goals home,
  and no longer a Component's: its occasion "a Component has no goal" is gone, and the setup skill
  asks for the project's goals, no longer for one goal per Component, and has each Component's
  purpose recorded as step 3 of the component-creation skill's section "Creating or splitting"
  says. Goal-setting's first step asks the owner what the project is for and for whom, what it is
  not for, and which comes first where two purposes compete, where it asked what would show that it
  fails. A
  goal also leaves its home when the owner rules that it is no purpose, scope or ranking. The design
  skill's grounding reads the root's goals home alone.
- patch: the setup skill proposes to the owner two shapes for a maintenance tool,
  the one command whose verdict decides whether a branch may merge, and a command of the tool for
  each repeated local mechanical task, which a project that adopts one records as a design head,
  where it proposed them as two goals of the tool.
- patch: before a design head is written, or judged to hold one decision, each of
  its statements is given its nearest rival, so a writer or a reviewer finds every decision a head
  bundles in one reading.
- patch: the session that merges a pin move puts each audit or review the move owes
  to the owner in the message that reports the merge, its default to run it next; the `todo` issue
  holds it where the owner defers.
- patch: an audit pass's verifiers read the report file of every earlier pass of
  their axis, of any audit, which the axis's saved workflow finds by its path; `history` names only
  the commits of this audit's passes.
- patch: where the harness refuses an audit's report step the write of its report
  file, the step returns the report as text instead, and the run's result carries it as `reportText`, with
  `report` null; the session writes it to a file of the run's scratch directory before verifying it. The run's result names the count of groups
  whose verifier returned `groupsVerified`, and in the agentic-workflow axis `auditorsVerified`,
  where it said `verified`.
- patch: goal-setting commits the drafts of a batch of more than three goals with
  the batch's record in docs/goal-reviews/ at each round, instead of leaving them uncommitted until
  the owner rules, so each round's goal reviewers read them at a commit; the commit that writes the
  owner's last answers into the record records the ruling.
- patch: goal-setting commits the record in docs/goal-reviews/ with the owner's last
  answers before the goals the owner ruled last are written; the commit that writes them, or a later
  one, deletes it.
- patch: the primer asks that a number measured in another project name that
  project, beside the machine it was taken on.
- patch: the record searcher runs `worklist --check` on its own report, and repairs
  each finding, before it returns.
- patch: every installed agent holds `Write`, and states that it edits nothing in
  the project's tree and writes only in the scratch directory its brief names.
- patch: a reviewer writes its report to the path its brief names, through the
  shell, and returns it whole as text; the dispatcher builds the record of the review from the
  files and no longer saves each report by hand. The report steps of the saved audit workflows write
  their report through the shell too.
- patch: where a branch's work begins at a line the owner did not type, the brief of
  the transcript reviewer names the owner's last message before it and that line's number, and the
  reviewer extracts the session from that line with `transcript show --from-line`.
- patch: a primer section, "Dispatching work", has a session judge how the
  work is divided between itself and the agents it dispatches, by the relations between the pieces,
  with no threshold of size or kind; a dispatched agent carries the whole piece its brief gives it;
  and a conclusion that comes back gets an independent verification, by a session other than its
  author, before the session acts on it, and one is enough. Point 3 of
  the planning skill's section "Working a slice, and the work of a spec" points to the section where implementation
  starts; the admission standard admits a dispatch an instruction fixes only on a property of the
  step that holds whatever the task's size; and the retrospective asks three more standing
  questions, on work the session carried that an agent could have carried, on an agent that came
  back unfinished or with a report the session could not act on, and on a returned conclusion that
  proved wrong after its independent verification or was verified again where no skill asked.
- patch: the retrospective asks three more standing questions: whether the session
  set up or changed a tool or a procedure that makes the project's development more efficient or the
  project better, with the part the session finds generic and whether the version used ships it;
  whether a review, the owner or a later step found a register entry bearing on the work that the
  record search had not returned, and why the search missed it; and, for each branch merged in the
  session, the review rounds, the commits that repaired a review's findings and the owner's
  corrections of drift.
- patch: the retrospective and its intake know a fourth kind of defect, **needless**:
  an instruction whose cost neither the session's result nor its stated reason needed. The shape of
  a repair weighs a cost one session met against every other occasion the instruction serves before
  removing or narrowing it, and moves an instruction needed only at some moments to the text loaded
  at those moments.

## 0.9.0

### Migration

#### knowledge-architect-check

- minor: a string literal of Rust source that no `let`, `const` or `static` binds is read
  whole, its text after an escape such as `\n`, `\"` or a line continuation included, so a
  reference or a lint there is reported as anywhere in prose. A finding it brings is repaired as
  the finding says.
- minor: a `path@elsewhere@<path>` whose path names a file of this tree relative to
  the document that writes it is reported, as one read from the root or an anchor's directory is;
  the finding names the reference at the deepest anchor that holds the target, and the repair is
  to write it so.

#### knowledge-architect

- major: every command asks git about the repository the project's directory lies in, and
  no longer honours `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY` or
  `GIT_ALTERNATE_OBJECT_DIRECTORIES`. A project whose repository git finds only through these
  variables, with no `.git` at or above its directory, now gets exit 2, "not a git repository", from
  every command. Give it a `.git` that git finds from its directory, such as a `.git` file naming
  the git directory, `gitdir: <path>`.
- minor: a binary that dispatches the core's command enum, as the setup skill's
  maintenance crate and the crate documentation's extension example do, hands `Command::Init` to
  `cli::init` before `cli::locate`, with the libraries and packages it gives
  `cli::refuse_a_foreign_build`. Without that arm the binary still compiles, and its `init`
  refuses inside a project and cannot run outside one. The setup skill's main and the crate
  documentation show the arm.

#### knowledge-architect-methodology

- patch: a project that serves the `claude` harness adds
  `"env": {"SHELLOPTS": "pipefail"}` to its checked-in `settings.json` of the `.claude` directory, merged
  with what the file holds, as the setup skill's new section on the harness's shell writes it. Every shell the
  harness starts then fails a pipeline when any of its commands fails, so a command chained after a
  piped check does not run over a failing verdict. `head` cutting a producer short then exits 141,
  and a `grep` that matches nothing fails its pipeline.
- patch: every tripwire of a project meets the new standard on what earns a
  tripwire, and carries a fourth line, `**Watches until:**`, naming the occasions after which it
  leaves unfired. Run the tripwire axis of the project audit,
  the project-audit skill's section "The tripwire axis", which gives each entry its horizon, a
  rewording or its deletion, applied in the branch and listed in its report; only a removal on the
  doubt's weight goes to the owner.
- patch: the rules on what else a design head holds and how it is shaped leave the
  primer's section on design heads for the decision-recording skill's new section "What a head holds and how it is shaped". A project's text that cites
  the primer's section "Design heads" for one of them, such as the alignment of a slug, present tense or one
  decision per head, cites the decision-recording skill's section "What a head holds and how it is shaped" instead;
  the primer's section "Design heads" keeps what earns a head, whether a reason belongs in a head or in a comment,
  and what a head stands on.
- patch: a head that cites the owner's words as its ground is read by the new rule
  on what a head stands on: an approval is no ground, a pick at a fork is recorded in a weak form,
  and an intent is drafted as a goal. Run the design-record axis of the project audit,
  the project-audit skill's section "The design-record axis", which re-grounds each such head in
  the branch, and puts each intent on the owner list as a goal to draft.
- patch: a plan document under way whose acceptance criteria await the owner's
  ruling drops the ruling and their `AC` labels; a criterion whose failure a test, a gate or a review
  would report becomes a claim of the step that builds it.
- patch: a project whose own text cites `knowledge-architect-standing-entry-searcher`
  or `knowledge-architect-design-entry-searcher` by its reference rewrites the citation to
  the record searcher agent, which replaces both.
- patch: every goal of a project meets the goal standard of eight rules the
  goal-setting skill now states: one outcome the owner intends, one reading, nothing ruled out that
  the owner has not ruled out knowingly, one intent, no contradiction with another goal, a measure in what the project builds, a refinement that neither widens nor contradicts its parent, and an
  exclusion only where it names the design it excludes. Run the review of the whole goal set,
  the goal-setting skill's section "Reviewing the whole goal set": it runs in rounds, each with one goal
  reviewer per set of goals and one on the whole set, the owner answering between rounds, its record
  committed in docs/goal-reviews/, until the owner stops it or the count falls to a fifth of the first
  round's; then it puts every goal to the owner with its boundary block, the goals in the tree and
  the blocks in the record, ruled on the batch. The pin
  move runs it in a branch of its own, as it runs an audit axis.

### New features

#### knowledge-architect

- minor: `klarch init [PATH]` creates a project: its manifest, pinned to the binary that
  runs it, the installed agent files, and every document and register home the check requires,
  then the indexes and the check. It overwrites no hand-written file outside the installer's
  namespace and asks nothing; `--component` adds Components, `--command` declares the command,
  `--vcs` decides whether `git init` runs, and `--rust` adds the maintenance crate, its workspace
  and its cargo aliases. The core's README says
  what it refuses.
- patch: `check --staged` run as a pre-commit hook judges the tree the commit records also in
  a linked worktree whose project lies in a subdirectory of its repository, `git commit -a`
  included, and a stray `GIT_DIR` no longer points the walk at another repository. `init` refuses
  `GIT_INDEX_FILE` alone.
- minor: `klarch index --staged` names each generated file whose working copy is out of
  date for the working tree, with `index` as the command that rewrites it.
- minor: `klarch commits` names, for a generated file two or more commits of the range
  fail on, the repair that reaches each: regenerate it at each and fold each regeneration into its
  commit.
- minor: `klarch new-component <DIR>` adds a Component to a project: its line in
  `[project] components`, keeping every other byte of the manifest, and its documents and homes.
- minor: `klarch worklist --out <dir>` writes the work list of a search of the whole
  record: every entry grouped into clusters rooted at a design home's subjects or a declared
  register's groups, packed into agents under a bound in words, with each agent's entries and the
  report it fills, and a snapshot of every entry as `show` prints it, and prints each agent's
  clusters with their loads; `klarch worklist --verify
  <dir>` checks the filled reports and, when they pass, assembles the entries graded `bears` into
  `bears.md` and those graded `may-bear` into `may-bear.md`.
- minor: `klarch id <id>…` says whether each id is free, or lists every entity the project
  defines under it; it refuses an incomplete model.
- minor: `klarch transcript list`, `show` and `search` read the session transcripts Claude
  Code writes: the project's sessions, cut where a new session starts, `/clear` included, each line
  labelled by its fields as the owner's, injected, the agent's, a dispatch or a tool's, and a header
  naming every line and value the command does not recognise. The core's README says how.
- minor: `cli::init`, `cli::InitArgs`, `cli::NewComponentArgs`, `cli::Vcs` and the
  command enum's variants `Init` and `NewComponent`; and the agent-skills crate's `SNIPPETS`, the
  files the setup skill's Rust section shows.
- minor: `cli::Command::Worklist` and `cli::WorklistArgs`.
- minor: `cli::Command::Id` and `cli::IdArgs`.
- minor: `cli::Command::Transcript`, `cli::TranscriptArgs`, `cli::TranscriptVerb`,
  `cli::TranscriptListArgs`, `cli::TranscriptShowArgs` and `cli::TranscriptSearchArgs`.

#### knowledge-architect-methodology

- minor: `cli::init`, `cli::InitArgs`, `cli::NewComponentArgs`, `cli::Vcs` and the
  command enum's variants `Init` and `NewComponent`; and the agent-skills crate's `SNIPPETS`, the
  files the setup skill's Rust section shows.
- patch: the project audit gains its tripwire axis, with the tripwire auditor agent and the saved workflow `knowledge-architect-tripwire-audit`.
- patch: the primer's last section, "Terms the workflow coins", defines in one sentence,
  with a pointer to its home, each coined term the primer uses, and separates the senses of a word
  the workflow uses in more than one; a project's own text can cite it.
- patch: the goal reviewer agent judges goals against
  the goal standard, in a draft, a whole-set and a merge mode.

### Workflow

#### knowledge-architect-methodology

- patch: a session loads the design skill before starting a change the owner asks
  for or proposes, unless a plan document, an outcome the owner ruled in an audit, an intake or a
  review, a design head or a failing test already states what the owner asks for or proposes, or the change decides nothing: a request
  or a proposal of the owner no longer counts as a settled design.
- patch: the primer's list of installed skills opens with an instruction: load the
  skill of a moment the list names, with each skill of the project that says it adds to it, and
  follow them whole, a section found by a search not being the skill; a skill from outside the
  installed set and the project never takes their place. The list's closing line on the project's
  own skills is folded into it.
- patch: an item met outside the task whose fix lies in the installed text or in
  the checker, and not in what the project adds to them, goes to the retrospective's workflow file,
  never to a fix of the project nor to an issue entry of it but the one beside a pointer no checked
  form expresses, as the primer's section on it now says.
- patch: the two goals the setup skill proposes for a maintenance tool meet the goal
  standard. The goal on one command names the gates of the project's list, the rebase check run only
  when asked; the goal on repeated tasks takes the mechanical tasks of several steps that the
  project's own instructions ask at a recurring moment, or whose procedure they fix, while a task the
  installed text asks of every project, with no procedure of the project's own, is the checker's.
- patch: the transcript reviewer, and the subagent that assembles a plan document,
  extract a session with `klarch transcript show` instead of writing a script, and find each session
  with `klarch transcript list`, never by a session identifier; a reviewer lists under "Met outside
  the task" each line the command's header reports as not recognised.
- patch: the standards a session applied by reading a pointed section whole are
  copied into each text that applies them: the rules on design heads, the admission standard,
  the retrospective's file format and kinds of defect, the decision-recording skill's rules on the
  Component, rejected designs, the deliberation and a reversal, the audit's outcomes, the rule that
  a skill is self-sufficient, and the trigger test. The rereads of the primer's section on design
  heads are gone; the reviewers and auditors that judge by these standards hold them.
- patch: a size cost of agent-facing text is weighed in the context of the
  sessions that load it, never by the text's length, a rule the primer states, and every text that
  holds the admission standard's shape of a repair.
- patch: the setup skill names `klarch init` as how a project is created, and
  `new-component` as how a Component is added; its Rust section shows the virtual workspace a
  project gains, and says `init --rust` writes its blocks but the continuous integration workflow.
- patch: a plan document is deleted in a commit of its own, after the review before
  the merge has read the tip that holds it, where it was deleted in the commit that completed its
  harvest; that commit counts among the review's repairs, as does a commit landing after the review
  on the owner's answer to one of its items or to meet a gate.
- patch: every review brief asks the reviewer to end its report with a line asking
  the dispatcher to save it whole, and a general-purpose reviewer returns its report as text; the
  record of the last transcript review's items is the message of its own repair commit, and the
  review ends with the repairs of the decision-record review of those repairs.
- patch: the primer asks for `commits <main>..HEAD` after each commit, and explains
  the two repairs `check --fix` names when it refuses.
- patch: a pin move whose Migration entries cite an audit axis opens one `todo`
  issue per owed axis, in the root Component, which the audit's commit closes.
- patch: a premortem's causes are no longer put to the owner. At the end of the work
  that implements the decision, the session judges each cause by the tripwire standard, records
  those that pass, and lists every cause with its outcome in its turn's "Decided" section and in the
  harvest's or the in-change commit message; the owner reads it and contests an outcome with a goal,
  a fact or an argument. The `T` label is gone.
  A recorded tripwire's wording, scope and removal are the session's under the standard, listed in
  "Decided"; a removal on the doubt's weight alone is the owner's. The owner's word admits and keeps
  no tripwire the standard refuses.
- patch: a cause becomes a tripwire only where its failure is silent, its evidence
  lands in the tree, the history, an audit report or a received retrospective file, it is what the
  decision forbids, and a number in it has a basis; one slip a review repaired fires none.
- patch: the standing-state reviewer asks of each tripwire whether its horizon has
  passed, and the decision-record reviewer judges each tripwire a branch adds by the standard and
  looks for every premortem cause's outcome in the branch's messages. A relocation, a commit whose
  added lines are exactly the lines it removes, is no occasion of a horizon. In a shallow clone, the
  standing-state reviewer and the tripwire auditor report each horizon they could not count, and
  that `git fetch --unshallow` in the dispatcher's checkout makes it countable.
- patch: an acceptance criterion is admitted only where its failure is silent, its
  firing would show the decision it guards wrong, and a number in it has a basis; a check whose
  firing would show the work unfinished is a claim of the step that builds it. No criterion is put
  to the owner, and the `AC` label is gone; a value a criterion's basis leaves open is listed among
  the defaults awaiting the owner. A criterion that fires opens a design discussion with the owner
  on the decision it guards, where the measurement, the argument and the owner's forks each answer
  their part.
- patch: the owner changes a decision through a goal, a fact or an argument; no word
  decides against an argument without one. The design skill's owner decides a fork and contests any
  closure, "Stop" ends a discussion and decides nothing, a reopening decides nothing until a goal, a
  fact or an argument backs a new pick, and a bounded default is stopped, or redirected with a
  reason. The expectation set says the same, and adds that the owner states the project's long-term
  intent as goals.
- patch: a design head stands on its argument, and what the owner brings lands by
  its kind: a fact as a premise, an intent as a goal, an argument on its merits, an approval as no
  ground. A choice at a fork is recorded in a weak form, the session's when the owner approved its
  default and the owner's when the owner picked, and reopens without the owner on an argument or a
  fact that ranks the shapes and that the fork's record does not hold. Entry test 4 is gone: the
  owner's intent is drafted as a goal, and its `Q` questions with it.
- patch: the transcript reviewer reports a ruling of the owner only where the record
  reverses it, relaxes it, turns its direction or attributes to the owner what the owner did not
  decide; a refinement in its direction is no finding. The rules on heads, the record reviewers and
  auditors, the plan reviews and the retrospective read an approval the same way.
- patch: the retrospective's version line names the main commit the session's tree
  held when its work began; a retrospective intake reads whole the entries its proposals rest on,
  every issue and tripwire its search grades `bears` or `may-bear` and every `bears` entry, and lists
  the rest of what its search grades as bearing as not read; a finding already repaired or recorded takes a short section.
- patch: one installed agent, the record searcher, replaces
  the two searchers. The design skill's grounding, once the session has read the record, grepped it
  and drafted and challenged the shapes, with the problem and those shapes as the work, the design
  audit of a slice or a spec and the retrospective intake each run `worklist`, dispatch one searcher per agent directory, and check
  the reports with `worklist --verify`, again for a later thread or a proposed fix on a subject the
  first work did not cover; the design audit now reads the design entries and the `rejected` entries
  too.
- patch: the decision-recording skill, the decision-record reviewer and the
  design-record auditor state when a subject of a design home is split: when `worklist` names its
  cluster above the bound, or when its heads answer questions about parts that change apart. The
  project audit's design-record axis and the decision-record review report a subject to split.
- patch: a design session reads whole the entries its search grades `bears`, and an
  entry graded `may-bear` only where a proposal touches it, from the files `worklist --verify`
  writes; it lists the others with the searcher's reason as not read, in the plan document, or in
  the commit message of an in-change deliberation or of bounded work. A searcher grades `may-bear` only on a named
  doubt, an element of the change and a sentence of the entry; an entry that only shares the work's
  subject is `unrelated`.
- patch: the design skill's grounding and the design audit seed the record search
  with decisions only, never a goal, the grounding with those the problem and the drafted shapes rest
  on or may change; a goal a discussion sets is no part of its search's work.
- patch: the design-conformance reviewer reads whole every entry a plan document
  lists as not read, issues and tripwires included, and runs at the review before the merge of a
  branch whose commit message lists such entries.
- patch: the design skill checks a thread's candidate slugs with one call of
  `klarch id`.
- patch: the retrospective asks one more standing question: whether the session or
  a subagent wrote a script, or carried by hand over several steps, a mechanical task the installed
  workflow asks of it.
- patch: before proposing a fix or any other change to code, a session reads the
  record of that code: the entries its comments cite, the entries that cite its file, listed by
  `klarch show path@<anchor>@<file>`, the heads on its subject in its Component's design home, and
  the entries on it in its `rejected` home, per the primer's new subsection in
  the primer's section "Verify before relying". A fix that would contradict a head, or bring back a rejected
  design, goes to the design skill.
- patch: goal-setting dispatches the goal reviewer before every ruling of the owner,
  on the whole batch of new and reworded goals with every relevant statement of the owner, again on
  every rewording and on every repaired draft; the owner sees each goal with its boundary block, the
  cases it rules out and admits and the sibling goals it touches, and each contradiction between the
  owner's statements and a goal at the top of the draft.
- patch: a goal-setting batch of more than three goals is drafted in the goals homes
  of the working tree, its boundary blocks and the reviewer's findings in a record under
  docs/goal-reviews/, and the owner rules on the batch as the tree holds it, naming each goal dropped
  or reworded; three goals or fewer are shown in the message and ruled by slug.
- patch: a goal's body has no bound of two to four sentences any more: it holds what
  the goal standard asks of it, in short sentences, and a list where it names the members of a set.
- patch: a goal's wording proposed in another activity, a plan's default, a review's
  repair, an audit's item or a design discussion's goal, is ruled as its own item under
  goal-setting, never by a word given on a batch of other items.
- patch: the review before a merge owes the goals axis, the goal reviewer in its
  merge mode, when the diff adds, rewords or removes a goal.
- patch: a goal's wording that rules out what the owner has not ruled out knowingly
  is a finding of the transcript reviewer, of a plan review and of the retrospective, though a
  stricter refinement of any other ruling stays none.
- patch: the retrospective intake decides each finding's outcome that the goals,
  the record, the code or the sources settle, and puts to the owner only a goal, a fact only the
  owner holds, a fork, a contradiction or a publication. Its analysis keeps one section per finding,
  each `Outcome` line saying who holds it, and is committed as soon as it is written; the work
  proceeds on defaults, and the branch merges once every owner item is ruled. A handled file is
  marked and moved where the owner's instructions name a place, never deleted.
- patch: the admission standard's fragments no longer send to the owner a growth
  of instructions, a provable gap's fill or an instruction no agent performs. A set of
  repairs that adds instructions is reported to the owner with its net count, and only a project
  audit's pass waits for the owner's word on that growth; a provable gap is filled from the fact it
  names; an instruction no agent performs is deleted where the record settles that its act is no
  longer wanted, and otherwise goes to the owner.
- patch: the design audit of a slice no longer stops the slice at a choice between
  shapes that the plan documents leave open and that defeats no decided design: the choice is put
  to the owner with a default, built, and the branch merges once the owner rules.
- patch: the review before a merge sends the decision-recording axis when a decision
  about how the project is built was made, reversed or harvested, whether or not it earned an
  entry, or a tripwire was added, and not for a change that only relocates or rewords recorded
  decisions.
- patch: a `rejected` entry whose reason another design defeats in part stays
  `live`, its reason narrowed to what still holds, and the head of that other design cites it.

## 0.8.0

### Migration

#### knowledge-architect-check

- major: every Component carries the home of a built-in heading register, `rejected`, its home in every Component, a file rejected.md or a directory rejected/ under its docs/, and its
  rejected-alternatives.md under docs/ is no longer a required document. Move each Component's rejected-alternatives document to its
  `rejected` home and turn each entry into a level-three heading that names the design not kept,
  its slug last, its body opening with its `live` or `void` marker, its "lost to" clause dropped;
  then cite each entry, `rejected@<anchor>@<slug>`, from the design heads whose argument covers it.
  A new check reports an entry that no design entry cites. Choosing the slugs and the citing heads
  can be handed to subagents, one per Component, that propose them for review and then apply them.
  This holds for every project the consumer's tests build, mock projects included. A plan named
  `rejected` is now refused, as any kind's name is. Run `cargo klarch check` after the move: its
  findings name a missing home, an unslugged heading and an uncited entry. Then run the
  design-record axis of the audit, the project-audit skill's section "The design-record axis".
- minor: every id the checker defines has two segments or more, `[a-z0-9]+(-[a-z0-9]+)+`:
  a register entry's id, a plan document's, a plan item's, a skill's or an agent's name and a
  section slug. A slug of one segment is reported where it is defined, and an issue file, a
  milestone, a spec, a skill or an agent named by one word is refused. Rename each such id with a
  second segment, and every reference to it; a plan document numbers its argument items `arg-1`,
  `arg-2`, and so on. A register's name and its directory keep the grammar of one segment or more.
  This holds for every project the consumer's tests build, mock projects included.
- minor: a defined id written outside its reference form is reported, by three lints of
  the last phase: a reference-shaped token outside backticks, an id in backticks alone, which was
  reported for a skill's or an agent's name only, and an id written as a plain word. Each finding
  names the reference to write, or every candidate where several entries define the id; a plain
  word meant as an ordinary term shows a slug that names a subject, and the entry is renamed to
  state its decision. Text inside double quotes, typographic or straight, or on a blockquote line,
  is read by none of the three, and a token beside a backticked reference to an issue entry in its
  paragraph is not reported. Run `cargo klarch check` and repair each finding. Commit messages are
  judged too, by `commits`.
- major: `document::Observation` gains the variants `UnquotedReference` and
  `PlainWord`, and `BareName` is no longer recorded inside a quotation. A `match` over it adds the
  two arms.

#### knowledge-architect-model

- major: `rejected` is now a built-in register, so a manifest that names a Component or
  a location `rejected`, sets a key in a table `[registers.rejected]`, or declares a register of
  `scope = "component"` whose directory is `rejected` is refused. Rename the Component or the
  location, or give the declared register another name and directory.
- major: `document::Observation` gains the variants `UnquotedReference` and
  `PlainWord`, and `BareName` is no longer recorded inside a quotation. A `match` over it adds the
  two arms.

#### knowledge-architect

- major: `document::Observation` gains the variants `UnquotedReference` and
  `PlainWord`, and `BareName` is no longer recorded inside a quotation. A `match` over it adds the
  two arms.

#### knowledge-architect-methodology

- patch: the section `outcomes` of the project-audit skill, "Outcomes", and the section
  `keep-or-change` of the design skill, "Keep-or-change (evaluating an incumbent design)", each take
  a new slug, the one its heading carries in the skill as this version installs it; neither title
  changes. Rewrite each reference to either.
- patch: the primer states the checker's model, the verification rules, the
  rules of working prose and the checker's CLI facts, the staged check before each commit among them,
  in the primer's sections "The project's documents and how they are checked", "Verify before relying" and "Working prose". A project's
  root CLAUDE.md that restates any of these deletes its copy: the primer and the root CLAUDE.md are
  one text, and a duplicate inside one text fails the need test of
  the agent-configuration skill's section "What enters agent-facing text, and how a change to it is shaped". The setup skill no longer
  recommends that the root CLAUDE.md state the staged check. A hand-written list of the project's
  anchors in the root CLAUDE.md can be deleted too: `anchors` prints it from the manifest. Then run
  the agentic-workflow axis of the audit, the project-audit skill's section "The agentic-workflow axis".

### New features

#### knowledge-architect-model

- minor: a register declares `shape = "directory"` and `carries = [...]`: one directory
  per entry, each an anchor named by its basename that carries the one named `opt-in` register at
  its own directory, so an entry of it is cited `<kind>@<entry>@<id>`, as a milestone's slice specs
  are.
- minor: an `opt-in` register declares `dir = "."` to keep its home at the own
  directory of the location that carries it, or of each entry of a directory register that carries
  it, as `<location>/<entry>/`. A Component cannot carry such a register.
- minor: an `opt-in` register names in `components = [...]` the Components that carry
  it, the root included, each at its own `docs/<dir>/`.

#### knowledge-architect

- minor: `anchors` lists every anchor of the project, the constructed ones included, with
  its kind and its path, and, under every anchor but a plan's, the home of each register it
  carries; it exits 1 when a home is missing.

#### knowledge-architect-methodology

- patch: `knowledge-architect-design-entry-searcher` reads the goals, the design
  entries and the `rejected` entries of one Component whole and grades each against a piece of work:
  `bears`, with the relation `constrains`, `may change` or `may bring back`, or `may-bear`, listing
  every entry it read.
- patch: the retrospective-intake skill analyses a project's own
  retrospective files, several at once, finding by finding, and the owner rules one outcome per
  finding: handle now, open an issue, sent upstream, or no change with the reason. Its grounding
  sends the standing-entry searcher and the design-entry searcher. Once every outcome is carried
  out, the intake marks the project file it analysed as analysed.

### Workflow

#### knowledge-architect-methodology

- patch: the setup skill shows how a project declares a register of each shape,
  heading, file and directory, attaches it to a Component or to a location, and uses `dir = "."`,
  so an adoption can propose one for records the built-in registers do not hold.
- patch: a design discussion's grounding sends the design-entry searcher beside the
  standing-entry searcher, one per Component the question touches, and again for a thread whose
  subject the first search was not given; its first round names the entries graded `bears`, and a
  plan document lists them under "What is already decided". A design head cites the `rejected`
  entries its argument covers, and a `rejected` entry names no winner as such.
- patch: a plan document's status section names each transcript it was assembled
  from by the message where the discussion begins in it, and no longer by the transcript file's
  path, which holds the session identifier and the machine's home directory.
- patch: before each commit, a session lists the factual claims of the commit's
  message and checks each against the tree; a design discussion's grounding opens by reading
  the primer's section "Verify before relying" again.
- patch: a retrospective's project file no longer becomes issue entries directly.
  It waits where the files went until the owner hands it to an intake, which writes an analysis
  into docs/retrospective-reports/, commits it with the owner's rulings, and deletes it once its
  last outcome is carried out. A finding whose fix lies in the installed text or in
  the checker is added to the retrospective's workflow file, or to the issue that carries it
  upstream.
- patch: a retrospective's project file names the project's main commit, the
  branch and whether the tree held uncommitted changes, so that an intake reads the blamed text as
  the session read it; the workflow file names them only where the project builds the checker from
  source.
- patch: each step of a spec's implementation sequence states its Claims, as a
  slice's entry does, so the commits that land the step name claims the spec holds.
- patch: a plan document is read again by its reviewers after its decided design
  changes by a ruling of the owner, as after a design session that converges.
- patch: the dispatcher of a review saves each reviewer's report in a file outside
  the project as it arrives, and builds the record of the review from those files.
- patch: a head is touched, and brought to the rules on heads, when a change adds or
  removes a reference in it; only re-pointing a reference to a renamed entry or a migrated form
  leaves it untouched.
- patch: a record of a deliberation names a skill or an agent that its work removes
  or is still to create by its bare name in backticks, as it names such an entry by its bare slug.
- patch: a plan document numbers its argument items `arg-1`, `arg-2`, and so on.

## 0.7.0

### Migration

#### knowledge-architect-check

- minor: a `path` reference whose target is a register's home is reported: a heading
  register's file, its directory or that directory's `README.md`, a file register's directory, and
  the plans directory's `specs/` and `milestones/`. A project writes it as
  `register@<anchor>@<register>`, as the same form with the anchor `*` and the register `goal` for every Component's goals home; this holds
  for mock projects too. The finding's repair names the form, and no `check --fix` writes it. A
  file-or-directory pair in one sentence becomes one span, a span with a line number or a fragment
  is repaired by hand, and a project's root CLAUDE.md that restates a home is among the sites. This
  command rewrites the common forms in the files it is given:

  ```sh
  perl -pi -e 's{\x60path\@([^\@\x60]+)\@docs/(design|goals|tripwires)(?:\.md|/README\.md|/)?\x60}{"\x60register\@$1\@".{design=>"design",goals=>"goal",tripwires=>"tripwire"}->{$2}."\x60"}ge; s{\x60path\@([^\@\x60]+)\@docs/open-issues/?\x60}{\x60register\@$1\@issue\x60}g; s{\x60path\@plans\@(spec|milestone)s/?\x60}{\x60register\@plans\@$1\x60}g' <files>
  ```

#### knowledge-architect-model

- major: a register named `register`, and a Component, a location or a plan named
  `register`, are refused. A project renames it.

#### knowledge-architect-methodology

- patch: a design head, a commit message, a tripwire and an issue entry attribute a
  decision to the owner instead of quoting the owner's words verbatim, which stay in plan documents
  and in committed files that leave; entry test 4 and a head whose ground is the owner's attribute
  that ground. A head already holding a quotation is converted when a change touches it; the
  design-record axis of the project audit,
  the project-audit skill's section "The design-record axis", brings a project's heads to the rule.
- patch: the sections `repair-standard` of the project-audit skill and
  `content-and-style` of the agent-configuration skill are replaced by one section of the agent-configuration skill, "What enters agent-facing text, and how a change to it is shaped"; a project's own text that
  cites either section cites it instead.
- patch: every statement of a project's own agent-facing text, its `CLAUDE.md`
  files, skills and agents included, meets the need test of
  the agent-configuration skill's section "What enters agent-facing text, and how a change to it is shaped". The primer and the root
  `CLAUDE.md` that imports it are one text, so a root sentence that the primer states too fails as
  a duplicate, and the primer's copy stays. The agentic-workflow axis of the project audit,
  the project-audit skill's section "The agentic-workflow axis", brings a project's text to it.

### New features

#### knowledge-architect-check

- minor: a register's home is cited `register@<anchor>@<register>`, at a Component, a
  location, `plans`, or `*` for every Component's own; it names the home in whichever shape it has,
  so a home that outgrows one file breaks no reference.

#### knowledge-architect

- minor: `show register@<anchor>@<register>` prints the home the tree holds, the register's
  shape and every site that cites it.

### Workflow

#### knowledge-architect-methodology

- patch: before finishing a change that edits a design head, whatever the edit,
  the decision-recording skill runs `show` on the head, reads every text that cites it, and
  re-reads the head's whole body against the change.
- patch: a session answers from its source a question that a specification's text,
  a measurement or the argument from the goals and the record answers, cites the source and tells
  the owner, instead of asking; the owner is asked about a goal, a fact only the owner holds, a
  contradiction no argument resolves, an action that cannot be undone, and a choice between shapes that all survive the
  argument. An answer of the owner on a reading that a source contradicts gives way to the source at
  once, with the owner told, instead of being put back to the owner. A ruling of the owner whose
  premise proves false, or a contradiction met outside the task, holds the part of the work that
  rests on it until the owner answers, instead of proceeding on a default. A divergence between a
  design head and the code holds nothing where the head stands: the code is fixed or an issue
  opened, and the work builds on the head; it holds its part only where the head's argument is
  found defeated, while the head's reversal is decided, by the owner where it is a fork or the head
  rests on the owner's words. A turn that decided
  something the owner could have decided ends with a "Decided" section. A project whose own
  instructions override the primer's section "The owner's word and its premise" to apply a source over an answer of the owner
  can remove that override.
- patch: the transcript reviewer checks the scope of a ruling of the owner only for a
  question the owner answers, and reports an answer on a reading or a fact that a record calls the
  owner's ruling. A design head that stands on its argument is reversed with the owner's approval
  only where the reversal is a fork.
- patch: in a design discussion, a thread whose rivals all lost to a named fact or
  binding constraint closes on its argument, in the new state `argued`, shown for the owner to
  contest; a fork, two shapes that both survive the argument, or another question the primer
  reserves to the owner, waits for the owner's word.
  Bounded work builds its default after its one message instead of waiting for the owner's word, and
  a factual question goes to the owner only for a fact the owner alone holds.
- patch: a default or a finding of a plan review, of a review or of an audit that the
  record, a measurement or a source settles is decided by the session and reported, not listed as
  awaiting the owner; an audit puts a rule read two ways on its owner list only where no record
  states the reading; the setup of an existing project places a document a row of the knowledge
  table fits, and asks the owner only about the others.
- patch: a session that writes or judges agent-facing text, a review, an audit, a
  retrospective's proposal or a skill moving text included, applies one standard: it names, for
  each statement, the act an agent would do differently without it, and a statement for which none exists leaves as the standard's outcome table gives: deleted
  when it carries no instruction, such as a narration of where an instruction came from, and put to
  the owner when it is an instruction. It shapes each repair as that standard's repair section
  says: at the cause, with the instructions it adds and removes counted and its nearest rival
  named; where the repairs applied together add more instructions than they remove, the owner is
  told the net figure and rules on it before any is applied.
- patch: the retrospective opens the workflow's issue on the repository's new
  address, <https://github.com/teoboutin/knowledge-architect>.
- patch: an instruction about how an agent behaves is added to a project's own
  agent-facing text only on evidence from real use, as for the installed text; a predicted gap
  becomes an issue entry instead.
- patch: a review whose diff adds to or changes agent-facing text dispatches a new installed agent, the agent-text reviewer, which judges each statement
  against that standard.
- patch: the agentic-workflow axis of the project audit gains a lens, L9, which
  reports statements that fail the need test; its findings are deleted, moved to a comment of the
  source, or put to the owner, as the standard's table gives.
- patch: a record of a deliberation, a plan document, an audit's report file or a
  commit message, names an entry its tree does not hold, nor, for a commit message, its first
  parent's, removed or renamed by the work or still to be created by it, by its bare slug in
  backticks, instead of a description in words, and a renamed entry's old slug carries the reference
  to the entry under its new slug beside it; the audit's report file does so for the entries its
  pass removes, renames or creates.
- patch: a branch that builds a default put to the owner merges once the owner has
  ruled on it, an acceptance criterion awaiting the owner included; the session puts every default
  still open to the owner by the merge at the latest, and the work goes on with the default
  meanwhile.
- patch: the design-record axis of the project audit judges the session's
  application of a pass in a second run of its saved workflow, `from` set to `application` and
  `applied` to the application's commit: every head and rejected alternative the application
  changed, with the tripwires and issues that cite it; and the run's check judges a proposed retitle
  as it judges a created head.
- patch: before finishing a change that writes into a design home, the
  decision-recording skill applies every test of the primer's section on design heads again to each
  head the change writes or extends, and reads the owner's words beside each attribution of the owner
  it writes, checking that their scope and every hedge are kept.
- patch: the commits of a slice or a spec name each claim of its spec with its test
  and its outcome, and a claim over every site of a corpus is tested by reading the corpus, not by a
  phrase search alone; the slice's design audit reads the tripwires of the milestone document's
  premortem against the planned code.
- patch: a commit message that states a plan a later commit of the branch changes is
  not reworded when the later commit's message names the change.

## 0.6.0

### Migration

#### knowledge-architect-check

- minor: under the `claude` harness, every level-two heading of the root CLAUDE.md, of
  each project skill, `.claude/skills/<name>/SKILL.md`, and of each project agent,
  `.claude/agents/<file>.md`, ends with a slug, two hashes and the id in backticks. A project adds
  one to each such heading; this holds for mock projects serving `claude` too.
- minor: a project skill's directory and a project agent's file are named in lower-case
  words joined by hyphens, and a frontmatter `name`, where one is set, equals that name. A
  skill's directory is not `synced`, nor begins `anthropic-skills`, which the harness does not
  load. A project renames a skill's directory, an agent's file or a frontmatter `name` that breaks
  one of these rules.
- minor: under the `claude` harness, a backticked span that is exactly the name of a
  skill or an agent, installed or the project's own, is reported. A project writes it as the
  reference, `skill@<name>` or `agent@<name>`; this holds for mock projects serving `claude` too.
- minor: the installer's namespace holds every
  `.claude/workflows/knowledge-architect-<name>.js`: `install-agent-skills` writes and removes
  those files, and `check` compares them byte for byte with the shipped set, as it does the skills
  and agents. A project renames its own saved workflow of such a name.
- patch: under the `claude` harness, a slug at a level-two heading of the root
  CLAUDE.md, of a project skill or of a project agent is no longer reported as a misplaced
  definition; it defines a section. A project whose tests pin the misplaced-definition findings of
  the core's checks removes those it expected there.
- major: `document::Observation` has a variant `BareName`, a backticked span that is
  one word in the id grammar. Code that matches the enum exhaustively adds an arm.
- major: `extension::Tree::Commit(&CommitTree)` is `Tree::Snapshot(&Snapshot)`, and
  `Snapshot::revision` says whether the snapshot is a commit's tree or the one git's index would
  commit. An extension renames the variant and the type; under `check --staged` it is prepared
  over a snapshot with `Purpose::Check`, and under `index --staged` and the comparison of
  `check --fix` with `Purpose::Index`.

#### knowledge-architect-model

- major: a Component, a location or a plan named after a kind, such as `design`,
  `issue`, `path`, a declared register or one of `skill`, `agent`, `primer` and `instructions`, is
  refused, and so is a register named after one of those four. A project renames it.
- major: `document::Observation` has a variant `BareName`, a backticked span that is
  one word in the id grammar. Code that matches the enum exhaustively adds an arm.

#### knowledge-architect

- minor: the installer's namespace holds every
  `.claude/workflows/knowledge-architect-<name>.js`: `install-agent-skills` writes and removes
  those files, and `check` compares them byte for byte with the shipped set, as it does the skills
  and agents. A project renames its own saved workflow of such a name.
- major: `check --fix` refuses, exit 2, or 1 where it already installed agent files, when
  the index differs from HEAD and a generated file it would write differs from the one the staged
  tree needs, or when the staged tree's generated files cannot be computed, and it refuses
  `--staged`. A script or a CI step that runs `check --fix` over a partly
  staged index handles exit 2, or runs `index --staged` first.
- major: `document::Observation` has a variant `BareName`, a backticked span that is
  one word in the id grammar. Code that matches the enum exhaustively adds an arm.
- major: `extension::Tree::Commit(&CommitTree)` is `Tree::Snapshot(&Snapshot)`, and
  `Snapshot::revision` says whether the snapshot is a commit's tree or the one git's index would
  commit. An extension renames the variant and the type; under `check --staged` it is prepared
  over a snapshot with `Purpose::Check`, and under `index --staged` and the comparison of
  `check --fix` with `Purpose::Index`.
- major: `cli::Command::Index` carries `IndexArgs`, and `cli::CheckArgs` has the field
  `staged`. Code that builds either by name adds the field.

#### knowledge-architect-methodology

- patch: the installed skills and agents no longer number their sections, and cite
  each other's sections by reference, as `skill@<name>@<slug>`. A project's own text that cites a
  section of an installed skill or agent by its number cites it by its reference instead.
- patch: the decision-recording skill's section "Does it earn a document entry at
  all?" leaves it; its content
  is in the primer's new section on design heads. A project's text that cites that section of the
  skill cites the primer's section "Design heads" instead.
- patch: the design homes and the rejected alternatives a project holds are brought
  to the rules of the primer's section "Design heads" and to its new entry test 2, by running the design-record
  axis, the project-audit skill's section "The design-record axis", after the pin moves.
- patch: the decision-recording skill's section on a premortem's tripwires becomes
  a section of a new slug, the one its heading carries in the skill as this version installs it,
  titled today "Recording a premortem's tripwires", the one home of when and where any
  tripwire the owner ruled on is written, a parked thread's included. A project's text that cites
  the old section cites the new one.

### New features

#### knowledge-architect-check

- minor: under the `claude` harness, a skill, an agent and their sections, and a section
  of the primer or of the root CLAUDE.md, are cited with no anchor: `skill@<name>`,
  `skill@<name>@<slug>`, `agent@<name>`, `agent@<name>@<slug>`, `primer@<slug>` and
  `instructions@<slug>`. Each resolves against the installed copies and the project's own files,
  and `show` prints each.
- minor: `extension::Tree` is `Clone` and `Copy`.

#### knowledge-architect

- minor: `check --staged` judges the tree git's index would commit, HEAD's tree with the
  staged changes, by `check`'s rules, and prints a `tree: staged` line; it says when nothing is
  staged.
- minor: `index --staged` writes the generated files the staged tree needs into git's index,
  and touches no working-tree file, for a commit of part of the working tree.
- minor: `extension::Tree` is `Clone` and `Copy`.

#### knowledge-architect-methodology

- patch: the project-audit skill audits a whole project on one
  axis, as opposed to a review of a diff, and its first axis, the design-record axis, re-applies
  the rules on design heads, on the Component a head belongs to and on rejected alternatives to
  every entry; the design-record auditor agent drafts its verdicts, one
  per entry, in groups calibrated on a shared sample, and verifies another auditor's drafts. A pass
  of that axis is one run of the saved workflow `knowledge-architect-design-record-audit`: it lists
  the entries, cuts the groups, drafts, compares the sample's verdicts, verifies the drafts, checks
  each head a proposed edit creates, maps the findings that touch one paragraph or one slug and
  the tripwires and issues an edit would leave false, and writes a report the session verifies.
  Its second
  axis, the agentic-workflow axis, reads every instruction the harness delivers, the root CLAUDE.md,
  the installed skills, agents and primer, and the project's own skills and agents, as one whole,
  for instructions a session cannot follow; the workflow auditor agent
  drafts its findings through eight lenses, each agent reading the whole corpus, one of them
  comparing what the reviews and the audits count as a finding, and the findings on the installed
  text go into a file for the workflow's maintainers. The confirmed findings are
  grouped by cause and repaired by cause, a pass whose repairs add more instructions than they
  remove goes to the owner with its net figure. A pass is one run of a saved workflow for Claude
  Code's Workflow tool, `knowledge-architect-agentic-workflow-audit`: it drafts, verifies the drafts
  adversarially, clusters the findings by cause, proposes the repairs and writes a report the
  session verifies before the owner list; a session without the tool runs its steps by hand.
- patch: the shipped set holds saved workflows of Claude Code's Workflow tool,
  installed as `.claude/workflows/knowledge-architect-<name>.js`; each declares its installed name
  as the name the harness calls it by.

### Workflow

#### knowledge-architect-methodology

- patch: every level-two heading of the installed skills, agents and primer carries
  a slug, and the setup skill and the agent-configuration skill state that the root CLAUDE.md and a
  project's own skills and agents carry one too, and that a subagent's file name equals its
  frontmatter `name`.
- patch: the setup skill recommends `check --staged` after staging and before each
  commit, and the issue-tracking and planning skills name `index --staged` and `check --staged` for
  a commit of part of the working tree.
- patch: the rules on what a design head records and how move into one section of the primer, "Design heads", which every session holds; the decision-recording skill keeps
  the procedures of recording and opens by asking for that section to be read again, and the other
  installed skills and agents point to it.
- patch: a head's title states the rule that decided, and its body names the members
  built; a head holds one decision, split where two parts lose to different nearest rivals; a head
  stands on its argument and cites the owner only for what came from the owner; a member the
  argument covers is recorded directly, and one the owner's words name goes to the owner as one
  proposal; a head a change touches is brought to these rules.
- patch: before a head is written from an approval with no argument behind it, the
  decision-recording skill searches for its arguments, costs and rivals, and an even result goes to
  the owner as a tie.
- patch: a directive is restated only where the restatement is no longer than a
  pointer to it, one sentence; a longer one is a pointer to its home, read whole. The routing
  reviewer reports a longer restatement, and the design skill's in-change path reads the section on
  design heads again before its grounding.
- patch: entry test 2 counts each text that states an instruction as one site of a
  decision about agent-facing text, a design head that restates it included, other than the
  decision's own, so a decision one text states has one site, and its reason
  lives beside the instruction rather than in a head.
- patch: moving the pin runs the audit axis a Migration entry of a version crossed
  cites, in a branch of its own started from the main branch once the pin move has merged; the
  work that moves an adopting project's existing documents ends by running the design-record axis.
- patch: an entry of the rejected alternatives leaves its file when it is reopened
  and chosen, when the owner rules that it fails every recording test, or when the decision it lost
  to leaves the design home and the text that keeps that decision's reason names the alternative.
- patch: a milestone document points to the procedure of working a slice and adds
  what its work needs, rather than restating the procedure.
- patch: in a design discussion the agent reopens a closed thread by presenting a
  material finding, and the thread closes again on the owner's word; a parked thread's tripwire
  enters a tripwires home only on the owner's word.
- patch: something met outside the task that bears on the work is presented to the
  owner with a default, and the work proceeds on the default; a subagent that edits nothing
  reports such items to the session that dispatched it.
- patch: a setup run without the owner writes no goal.
- patch: a review dispatches every axis of the review skill's table whose condition
  holds, and those the skill of each activity whose work it reviews adds; every finding is repaired, opened as an issue, or
  judged to need nothing.
- patch: a divergence between a design home and the code no longer stops the task:
  it holds only the part of the task that rests on the diverging point until the owner's word, and
  the rest of the task goes on.
- patch: before diagnosing a problem, a session lists the issues and the tripwires
  of every anchor.
- patch: the review before a merge is the last review of a branch, whichever
  activity's skill dispatched it, and there the transcript reviewer runs only alone and last; an
  activity's skill may defer the transcript axis of an earlier review to it; every subagent that
  judges a commit, a reviewer or an audit agent, gets a worktree detached at that commit, outside
  the project or under an ignored path; a change made in answer to a plan document's
  review, a default included, is a repair, reviewed again only where it changes a design head.
- patch: planning's point 4 is a review of the work, and the harvest's review the review
  before the merge; the root's restatements of committing on a branch become pointers to
  the primer's section "Every commit of a branch is judged by the checker at its tip"; the agents' descriptions no longer say "Dispatch it; do not read it.";
  the primer no longer gives the owner every decision on delivering a directive at a point; approved
  bounded work whose work does not land in the change under way takes the full path to a spec; a
  default awaiting the owner is built as written until the owner rules, at no fixed moment; a slice's
  spec carries only the sections its slice fills; the installed files are defined by their
  property; a restatement carries its pointer; the primer says a
  macro inside a `let` is bound.
- patch: what waits for an owner who has not ruled during the work of a plan
  document is stated once, at the opening of the planning skill's procedure for a slice: a listed
  default is built as written, a scope change waits for its ruling, and a load-bearing gap of the
  design audit stops the slice.
- patch: a new section of the primer, "Items put to the owner under a label", numbers each label
  put to the owner within the record that keeps its ruling: a plan document, a milestone's
  documents, a file, or the commit messages of one branch; the skills that ask for rulings point to
  it.
- patch: a new section of the primer, "Every commit of a branch is judged by the checker at its tip", states that every
  commit of a branch is judged by the checker at its tip, so a change that sets what that checker
  requires goes in the branch's first commit, and a repair that would leave an earlier commit
  failing is folded into it; planning, review and setup point to it, and a landing's report on its
  acceptance criteria may span the landing's commits.
- patch: the agent-configuration and setup skills no longer keep a routing table in
  the root CLAUDE.md; a project skill reaches a session through its description, and a review's
  added axes through the dispatching activity's skill. After an install that changes the installed
  files, each project skill and agent is read against the installed text that changed. A project
  may delete its routing table.
- patch: a retrospective whose moment falls during a task is offered when the task
  ends.
- patch: the move of an adopting project's existing documents starts under the
  design skill, which hands it to planning.
- patch: an issue entry is deleted with `git rm`, and the files an install removed
  are staged, before the check runs.
- patch: a subagent that edits nothing lists what it met outside its task under a
  heading "Met outside the task" at the end of its report.
- patch: the assembly of a plan document and the transcript reviewer count as the
  owner's a message the owner typed while the session worked; in a slice's work, the transcript
  reviewer runs once, at the harvest's review.
- patch: on the in-change path an acceptance criterion is put to the owner and its ruling travels with the
  deliberation, and a record no commit carries is the report to the owner; a label carried into a
  second record keeps its number; the primer defines a heading as markdown's ATX heading; a subagent
  is told to read from disk any file that changed after the session started, an install included;
  several restatements in the installed skills and agents become pointers to their homes.
- patch: the primer's table gains a row: the evidence of one pass of a project
  audit, and the owner's ruling on each of its items, go to one report file per pass in
  docs/audit-reports/ at the project's root, deleted once its outcomes are carried out.
- patch: a requested change that is not bounded and whose work has not started
  takes the full path and a plan document, even when one pull request builds it; the in-change path
  is for a decision met in a change begun before its discussion, or for a decision no work
  implements. What the planning skill says an acceptance criterion names applies to a plan
  document's criteria only. A load-bearing gap of a design audit that defeats a premise of a ruling
  stops the slice; the session does not proceed on the default the primer names.
- patch: a slice's design audit writes one line in its commit message for each
  standing entry the search returned, with its outcome, one judged to bear on nothing included,
  and a plan document assembled from a discussion lists the entries that discussion's search
  returned, each with its outcome; where the slice's first change sets what the per-commit gate
  requires, the audit's documents land in that change's commit.
- patch: after the reviewers return, the dispatcher compares `git status --short` of
  the live tree with its own changes, and puts anything else to the reviewer before touching it.
- patch: a parked thread's tripwire is put to the owner under a `T<n>` label; a gap
  of a plan review whose one answer widens or narrows a ruling goes to the owner as a scope change;
  a plan document's later consequences move to the issue or plan document of the work they name,
  or to a `todo` issue, before it leaves; a criterion found firing after a landing reported it is
  reported as fired at the next landing.
- patch: a default awaiting the owner enters a design head only once ruled, and a
  plan document leaves only once every such default is ruled; a recurring criterion is folded
  into an existing tripwire that guards its decision; a fired tripwire whose reversal waits on a
  plan document's harvest is narrowed to except that document's work; a milestone's own documents
  re-point a leaving slice's citation with no question issue; a plan document cites its own items
  by their checked form; a step whose trees cannot pass alone lands with the step that makes them
  pass; a title brought to what its head argues is not reviewed again.

## 0.5.0

### Migration

#### knowledge-architect-check

- minor: the second section every spec of specs/ and every milestone document owes is
  titled `How the work is done`, where it was `How a step is worked`. A project renames that
  heading in each of its plan documents; this holds for mock projects too.

### Workflow

#### knowledge-architect-methodology

- patch: a milestone's part, one branch and one PR with its own spec, is called a
  slice, and "step" names any item of an implementation sequence. The planning skill says how a
  spec's work takes the procedure once, and how many commits a step takes is the session's to judge.
- patch: a spec's design audit runs only when the work does not start in the session
  where the discussion converged, or when commits other than the spec's own have landed on the main
  branch since the spec was written.
- patch: a plan document lands before its work only when the work changes what the
  per-commit gate checks; a change only the working-tree check sees, such as installed text, does
  not count.
- patch: the primer says the installed text leaves room to judge where it is
  silent, and the retrospective counts an instruction as missing only where the workflow needed it.
- patch: the rule on writing a pointer without backticks covers only a reference or
  a path in the checker's syntax; the retrospective's standing question asks about those alone.
- patch: the design skill grounds a requested change whose design is not settled,
  and for bounded work, which reverses nothing, earns no design head and has no second defensible
  shape, sends one proposal with its default and waits for the owner's word, where it left the next
  step to the owner.
- patch: a decision earns a design head only when one of the rewritten entry tests
  passes: an interface others consume, a reason several sites or no site must respect, the
  behaviour of something outside the project, or the owner's own intent, which the agent asks the
  owner to confirm in a numbered question rather than judging it; the decision-record reviewer
  checks that such a head carries the owner's answer. The primer says a reason recorded at the code binds
  as intent below the design home and is read before code is removed, and the decision-record
  reviewer reports a diff that defeats one.
- patch: the transcript reviewer rates a misstated ruling critical only when it is
  reversed or changes what is built or a load-bearing decision, and the retrospective counts a minor one caught before the
  merge as no finding.
- patch: the retrospective names its files
  `<date>-<project>-<subject>.md` and `<date>-<project>-<subject>-klarch-workflow.md`, never
  overwrites one, and cites a finding by its id and its file's stem, as "W3 of
  <date>-<project>-<subject>-klarch-workflow".
- patch: a review item whose outcome turns on a ruling the owner has not given is
  put to the owner before its outcome is recorded; a defect a reviewer finds predating the change
  is routed by the primer's table of what is met outside the task, a fix checkable from the diff
  landing in a commit of its own that the review's record names; and the last transcript review
  waits until the owner has answered every ruling the repairs asked for.
- patch: the review of a slice or of a spec's work gives each finding one of the
  review skill's three outcomes, where the planning skill made every unrepaired finding an issue
  entry.
- patch: a dispatcher names a scratch directory of its own to each subagent sent
  together with others, and the standing-entry searcher writes its working files there.
- patch: moving the pin runs the project's gates command, or the check and the
  tests, before committing; a project writing an extension's tests reads the checker crate's
  section on testing an extension first.
- patch: on the design skill's in-change path, where a decision lands is proposed
  only after decision-recording decides its Component, for a reversal, and whether it earns a head.
- patch: the retrospective gives the owner the full path of each file it writes,
  and no longer prints either file into the conversation, nor the workflow's file when `gh` fails.
- patch: a session loads the decision-recording skill before any write into a design
  home, with no condition to judge first, as the skill's description and the primer say; a session
  editing a skill, an agent or a `CLAUDE.md` also loads it before editing a text whose behaviour a
  head describes, as the agent-configuration skill says.
- patch: a review repair that adds, removes or reverses a design head is reviewed
  by the decision-record axis whichever axis asked for it, and no other repair is, where any
  transcript-review repair that made a decision was; decision-recording's finishing step applies
  the entry tests again once the change is written.
- patch: a new reviewer, the design-conformance reviewer,
  reads a plan document against the goals, the design heads and the rejected alternatives of every
  Component it touches, as the fourth reviewer the planning skill sends when a plan document is
  written or a decided shape in one is revised; the review skill's axis row of the standing-state
  reviewer is named "standing state".
- patch: the owner rules on each acceptance criterion, as on each tripwire, at the
  premortem; a criterion first proposed later waits as a default awaiting the owner and is not
  judged before the ruling.
- patch: the items the owner rules on one by one carry labels: `T<n>` for
  tripwires, `AC<n>` for acceptance criteria and `D<n>` for a plan document's defaults, and `Q<n>`
  where the label stays in the conversation, as for review items, the setup's proposed
  destinations, and an audit's gaps put to the owner in one question.
- patch: the design skill builds no discriminating evidence that the project's
  goals or design heads rule out, and sends the fork to the owner as a tie.
- patch: the primer says a word of the owner holds only as far as its premise; when
  the premise proves false, the session puts the corrected premise to the owner with a default, and
  proceeds on the default unless the owner answers otherwise, holding any part that cannot be undone.
- patch: the retrospective's standing question on the primer asks whether the
  session or one of its subagents acted as if a rule of the primer were absent, where it asked
  whether the primer reached the subagents.

## 0.4.0

### Migration

#### knowledge-architect-check

- minor: a heading that markdown reads and the checker does not is reported in phase 2:
  a setext heading, a line underlined with `=` or `-`; a heading after a list or block-quote marker
  on its line; and a heading with no text. A slug on a line indented four spaces or more, or by a
  tab, or after `#` marks followed by a no-break space, defines nothing and is reported as written
  in the middle of a line. A project rewrites each such heading as a line that opens with `#`
  marks, a space and text.

#### knowledge-architect-model

- major: a register named `planned` is refused, as one named `path` is, since
  `planned` is now a kind of the reference grammar. A project that declares `[registers.planned]`
  renames it.

#### knowledge-architect

- patch: the summary of `commits` reads `<n> commits, <p> passed, <f> failed`, where it read
  `<j> judged, <f> failed`, and each commit's line reads `passed` where it read `judged`. A commit
  whose message alone carries findings now counts as failed, and its line names each source of its
  findings with its count. The verdict line and the exit code are unchanged. A script that reads
  the summary changes the words it matches.

### New features

#### knowledge-architect-check

- minor: a plan document cites a path its work will create as
  `planned@<anchor>@<path>`. The anchor and path follow the rules of a `path` reference, and the
  target must not exist; once it does, the finding asks for the `path` form. The form is legal in
  the plans directory only, and the repair of an unanchored path in a plan document names it.
- minor: `Finding` implements `Hash`, so findings can be collected in a set.
- minor: `CHECKER_VERSION` is the version of the core library, the value a project's
  `[project] checker-version` must hold. A test that copies a mock project out of its library's
  directory writes it into the copy's manifest.

#### knowledge-architect-model

- minor: `Finding` implements `Hash`, so findings can be collected in a set.

#### knowledge-architect

- minor: `show` resolves a `planned@<anchor>@<path>` reference, says whether its target now
  exists, and lists the plans that cite it. `show` on a path also lists its planned citations, and
  its citations written with or without a trailing slash.
- minor: `Finding` implements `Hash`, so findings can be collected in a set.
- minor: `CHECKER_VERSION` is the version of the core library, the value a project's
  `[project] checker-version` must hold. A test that copies a mock project out of its library's
  directory writes it into the copy's manifest.

### Workflow

#### knowledge-architect-methodology

- patch: the setup skill tells a test that copies a mock project out of its
  library's directory to write the library's `CHECKER_VERSION` into the copy's manifest.
- patch: the agent-configuration skill treats an edit that changes what an agent
  is told to do as a decision. Before writing it, the session searches the design homes and the
  goals for the behaviour the edited text describes. An edit that narrows or contradicts a head
  follows the decision-recording skill, and one that strains a goal goes to the owner.
- patch: the transcript reviewer's repairs land as additional commits, as many as
  their kinds need, and the review skill sends the decision-record axis at each of them that makes
  or reverses a decision.
- patch: a session that dispatches a transcript reviewer finds each transcript
  file by the message where the work begins, never by a session identifier, and the reviewer
  reports at once a named file that does not hold that message.
- patch: a finding is never repaired by writing its pointer in plain text. A pointer
  that no checked form expresses is written beside a reference to an issue entry of the project that
  records the missing form, and a gap of the checker gets such an entry in the project's own
  register.
- patch: the retrospective asks one more standing question: whether the session
  needed a pointer that no checked form expresses, and how it wrote it.
- patch: the planning skill cites a path a plan's work will create in the planned
  form, and the commit that creates the file converts it.
- patch: the review skill gives every item of a reviewer's report an outcome, a
  note outside its axis or an observation included, and the commit that records the review lists
  each one.
- patch: the decision-recording skill reads a head against the decision the owner
  approved before writing it, and puts to the owner a title or a body that widens, narrows or drops
  part of it.
- patch: the review skill gives each claim of a reviewer's finding its own outcome:
  repaired, opened as an issue, or judged to need nothing, with the reason.
- patch: a decision met during another task, such as an issue fix, goes through
  the design skill when it creates a design head, contradicts a statement of one, or takes one
  beyond what its title states. Its description names that symptom, and the decision-recording
  skill sends such a decision back to it before its text is written. An addition within what a
  head's title states, and a relocation or rewording that adds or removes no decision, are recorded
  directly.
- patch: the decision-recording skill keeps a head's title, as well as its slug,
  aligned with the full scope of its decision, and a title states a decision only while it is
  false of the nearest rival it beat.
- patch: the design skill's one-round path for a cheap decision becomes the
  in-change path. It is open when the decision's work, or its record, lands in the change under
  way, whatever the cost of reversal, and it sets no bound on threads or rounds. It writes no plan
  document: the commit message carries every thread with its final state, the owner's words
  verbatim and the rivals that lost. A cheap decision whose work comes later takes the full path,
  with a plan document.
- patch: a design thread is named by the decision it would record, not by the change
  it proposes. When a thread's slug misdescribes the approved decision, its design entry takes a
  slug that names the decision, and the plan document's harvest row, or the commit message on the
  in-change path, states the pair.
- patch: the design skill rewords a tripwire the owner ruled to record, when it is
  written or on a review finding, on the agent's judgement, and lists each change to the owner at
  the end of the turn.
- patch: on the design skill's in-change path, where the premortem runs, nothing of
  a decision is implemented or committed before it has run and the owner has ruled on its
  tripwires.
- patch: a new installed agent, `knowledge-architect-standing-entry-searcher`,
  searches the issues and tripwires a piece of work bears on. The design skill dispatches it at the
  grounding of a discussion, and the planning skill at the design audit of a milestone step, one
  agent per group of at most 60 entries, in parallel. The session reads whole each entry it
  returns, where it read every issue and tripwire itself.
- patch: the design audit of a milestone step reads issues of every kind the
  step's code bears on, not only the deferred ones, and a step's grounding no longer reads the
  Component's issues and tripwires.
- patch: the standing-state reviewer reads every deferred issue's trigger against
  the change before every merge, as it reads every tripwire, and reports a trigger the change
  meets as a finding.
- patch: the review skill repairs a commit message carrying a mistake by amending it,
  or by a history edit of the branch, never by a correction written into a later commit's message.
- patch: the issue-tracking and decision-recording skills rewrite a sentence about
  the past whose reference dangles to state the present, or remove it, and never retarget it to the
  new name.

## 0.3.0

### Migration

#### knowledge-architect-check

- minor: a generated index with one row says `1 entry`, not `1 entries`. A project with
  such an index runs `index`, or `check --fix`, once after moving to this version.
- minor: `cli::refuse_another_version` refuses a run over a project whose
  `[project] checker-version` the binary does not satisfy. A project's maintenance crate or
  extension binary calls it in its `main`, after `cli::refuse_a_foreign_build` and before its
  match on the command, as the crate's template shows; without the call, that binary enforces no
  pin.

#### knowledge-architect-model

- major: every manifest carries `[project] checker-version`: the exact version of the
  checker the project runs, `"fixture"` in a mock project inside the directory of a library the
  binary links, and in a manifest a test only parses, or `"self"` where the checker is built from
  the project's own tree; it holds for mock projects too, an extension's included. A manifest
  without it, or a binary of another version, refuses every command with exit 2. A binary
  released before this one refuses a manifest carrying the key, as an unknown field.

#### knowledge-architect

- minor: `cli::refuse_another_version` refuses a run over a project whose
  `[project] checker-version` the binary does not satisfy. A project's maintenance crate or
  extension binary calls it in its `main`, after `cli::refuse_a_foreign_build` and before its
  match on the command, as the crate's template shows; without the call, that binary enforces no
  pin.

### New features

#### knowledge-architect-check

- minor: a backticked path-shaped span is reported only when its first segment names a
  file or a directory the tree's listing holds, read from the root, from every anchor that is a
  directory and from the document's own directory. A media type, a unit, a git ref or another
  machine's path, such as `application/json` or `origin/main`, can be written in backticks.
- minor: the retired slug reference is reported only when its id is an entry of the
  project, or its word an anchor or a kind. An issue number `#123` or a directive `#include` can be
  written in backticks.

#### knowledge-architect

- minor: `check` names, above its verdict, each file holding a finding that git does not
  track, and says to commit it, or to move it out or ignore it.

### Workflow

#### knowledge-architect-methodology

- patch: the setup skill writes `[project] checker-version` into the smallest
  manifest, moves it with the pin, and its maintenance crate's `main` calls the version refusal.
- patch: a plan document may be merged to the main branch in a pull request of its
  own, whatever the time of its work; one whose work changes what the gates check is merged before
  that work, a spec as well as a milestone document.
- patch: when a project moves its pin, the setup skill fetches the new version and
  reads the changelog of each version crossed in the crate source cargo downloaded.
- patch: the setup skill's section for a Rust project ties every build to its
  checkout: a cargo `[env]` variable valued at the checkout's root, read by every library root and
  every target of a package with no library, and named by every build script. A target directory
  shared by two checkouts then rebuilds instead of running the other checkout's build.
- patch: the review skill has the dispatcher name each reviewer's worktree path in
  its brief, distinct for each reviewer.
- patch: the primer says that a design home prevails over diverging code until the
  issue closes, by the code meeting the head or by the head's reversal, never by following the code.
- patch: the planning skill keeps a check proposed before a plan document exists as
  a lead in its issue entry, which the design session judges.
- patch: after installing a new version, each open milestone document's procedure
  for working a step is restated from the new planning skill.
- patch: the record of a review names each reviewed commit by its subject, not by
  its SHA.
- patch: after editing a register, the issue-tracking, planning and setup skills
  run `check --fix`, which writes the stale generated files and checks, in place of `index` then
  `check`.
- patch: the setup skill asks the owner whether a Rust project with no workspace
  gains one, which it recommends, or runs a local install, and how to treat each finding the check
  reports in a file the project already has.

## 0.2.0

### Migration

#### knowledge-architect-check

- major: every project carries docs/plans/ at its root, holding a `README.md`, specs/ and
  milestones/, and each of the two holds a `README.md` and a generated `index.md`. Move each spec
  into specs/ as one file, and each milestone into milestones/ as a directory holding its
  `README.md`; then run `index`. Any other file or directory directly under docs/plans/ is a
  finding.
- major: a `path` citation of a plan document is refused. Cite a spec as
  `spec@plans@<id>`, a milestone as `milestone@plans@<id>` and a step of a milestone as
  `spec@<milestone>@<step>`. A citation from outside the plans directory of a file inside it is
  refused as reaching inside the anchor `plans`.
- major: a plan document owes its sections: a spec of docs/plans/specs/ and a milestone's
  README the plan sections, in order, and a step spec the step sections. Add the missing ones.
- minor: a `path@*@<path>` reference that only a declared location carries is reported,
  as the design of the generic form always said; anchor it at the location instead.
- major: an item of a plan cited from outside it is refused; cite the plan whole. A
  backticked span whose head, before its first at sign, is `spec`, `milestone`, `thread`,
  `argument`, `criterion`, `acceptance`, `plans`, or the id of a spec or a milestone, is now a
  reference candidate.

#### knowledge-architect-model

- major: a declared anchor named `plans` and a `[registers.spec]` or
  `[registers.milestone]` table are refused, and so is `spec` or `milestone` in a location's
  `registers` list.
- major: a `[registers.thread]`, `[registers.argument]`, `[registers.criterion]` or
  `[registers.acceptance]` table is refused, and so is any of those names in a location's
  `registers` list. Rename a register of the project that carries one of them.
- major: a location declared at docs/plans/, and a component register whose `dir` is
  `plans`, are refused, because the tool constructs the anchor `plans` there. Move the location
  elsewhere, or give the register another `dir`.

#### knowledge-architect

- major: `cli::Command::Check` takes its arguments, `Command::Check(CheckArgs)`. Code
  that builds or matches the variant by name writes `Command::Check(CheckArgs { fix: false })`, or
  matches `Command::Check(_)`.

#### knowledge-architect-methodology

- major: the primer names the plans directory, docs/plans/, and the roadmap. Remove
  the row naming the plans directory from the project's own rows of the knowledge table, in its root
  `CLAUDE.md`.
- major: the agent `knowledge-architect-transcript-conformity-reviewer` is renamed the transcript reviewer. Rename it wherever the project's own skills,
  agents or `CLAUDE.md` files name it.

### New features

#### knowledge-architect-check

- minor: the plan items, `thread`, `argument`, `criterion` and `acceptance`: a
  level-three heading with its slug under the section of its kind, cited
  `<kind>@<plan>@<id>` from inside its plan, where each spec file and each milestone is an anchor.
- minor: the reference kinds `spec` and `milestone`, carried by the anchor `plans`, and
  one anchor per milestone directory, carrying `spec` for its step specs. `show` prints a spec
  or a milestone document, and every reference to it.
- minor: `commits` refuses a citation of a commit of its range by SHA, in a message or in
  a document of a commit's tree, where the manifest turns it on.

#### knowledge-architect-model

- minor: `[commits] refuse-branch-shas`, off when absent.

#### knowledge-architect

- minor: the reference kinds `spec` and `milestone`, carried by the anchor `plans`, and
  one anchor per milestone directory, carrying `spec` for its step specs. `show` prints a spec
  or a milestone document, and every reference to it.
- minor: `check --fix` applies every safe fix before checking: it installs the agent files
  when one is missing, differs or is no longer shipped, writes every stale or missing generated
  file, lists each, then runs the check. An upgrade that removes a shipped file takes a
  `git add` and a second run.
- minor: `--version` prints the version of the checker that runs, from any directory.

### Workflow

#### knowledge-architect-methodology

- patch: a plan document names every text that references a decision its work
  reverses or rewrites, restatements in a `CLAUDE.md` or a skill included, with the step or the
  harvest that judges or updates each.
- patch: a plan document is committed before its reviews, and each repair lands
  after them.
- patch: a milestone document whose first step changes what the gates check lands in
  a merge of its own, before that step.
- patch: a design discussion's first round states which grounding commands ran, and
  a measured fact carries the command that re-takes it.
- patch: a retrospective names each finding by a letter and a number (W, C, P), and
  states the version of knowledge-architect the session used.
- patch: a design audit lists an answer that widens or narrows a ruling of the owner
  as a default awaiting the owner, ruled at the audit before its point is implemented.
- patch: a step's harvest is reviewed before the merge, on the decision-record,
  routing and standing-state axes, and by the transcript reviewer where the transcript is
  available.
- patch: a review repair that would leave an earlier commit of the branch failing
  the project's checks is folded into that commit by a history edit, and the review's record says
  so.
- patch: the planning skill writes a plan document's threads, arguments, criteria
  and acceptance criteria as items, ``### <statement> `##<id>` ``, under the section titles the
  checker matches, with Arguments right after Threads. It assembles the document from the discussion's
  transcript through a subagent, and the transcript reviewer reads every assembled document.
- patch: an optional roadmap, docs/roadmap.md, orders known work on the owner's
  word. The commit that adds a plan document rewrites the row of the issue it closes, and the commit
  that deletes a plan document removes its row.
- patch: a milestone's design is written into one spec per step from the start,
  the milestone document keeping what crosses steps. A step's design audit edits those documents in
  place, listing its findings in the commit message, and a new step found at an audit gets a spec
  of its own, listed as a scope change the owner rules on before it is implemented.
- patch: the transcript reviewer checks that everything a work's sessions
  established has a durable outcome, a reviewer's finding acted on included, and that no ruling of
  the owner is misstated. It no longer reports detail added inside a ruling. It runs once more,
  alone and last, before every merge to the main branch.
- patch: a step's design audit lists the tripwires and the `deferred` issues the
  step's planned code would fire, with `tripwires` and `issues --kind deferred`, so the owner rules
  on them before the code is written.
- patch: a load-bearing gap at an audit that is a choice among shapes stated in
  full, where the design skill's conditions for its one-round path hold, is ruled in one round with
  a default, several gaps in one question, and written into the step's documents; a gap that defeats
  what an approved thread rests on still opens a full design session. A harvest names in its commit
  each item of its row that the recording tests exclude.
- patch: the setup skill creates docs/plans/, with its `README.md`, specs/ and
  milestones/, when a project adopts the workflow, and no longer asks the owner for the plans
  directory's path.
- patch: the setup skill proposes, for a crate the project publishes, a short
  `CRATES-IO.md` as its crates.io page, named by `readme`, while its `README.md` stays
  repository-facing.
- patch: the commit that deletes a plan document cites it by its kind. A citation of
  it left in another plan is removed, and a `question` issue is opened on the citing plan.

## 0.1.0

#### knowledge-architect-check

- phase 2 reports an installed agent file missing, differing or unshipped, its deletion
  not staged, and a root CLAUDE.md that does not import a shipped primer or that the walk keeps
  out. `commits` does not compare installed files.
- `cli::Gathered` gathers what a run reads before any check; `complete_working_tree`
  returns it.
- `cli::Command`, `extension::Inputs`, `extension::ExtensionReport` and
  `extension::Resolution` are non-exhaustive.

#### knowledge-architect-gates

- the package knowledge-architect-gates, the library that runs a project's merge gates,
  with the recommended list of a Rust project that uses the checker.

#### knowledge-architect-model

- the manifest file is `knowledge-architect.toml`.
- `[project] command` declares the command a project runs the checker by; `klarch`
  when absent. It is printed in messages and in generated index headers.
- `[agents] harness` declares the agent harnesses a project serves; `["claude"]` when
  absent. An empty list drops the CLAUDE.md requirement.
- a `command` that is empty or holds a line break or a backtick is refused.

#### knowledge-architect

- the binary is `klarch`.
- the library and the binary are one crate, `knowledge-architect`, imported as
  `knowledge_architect`.
- `install-agent-skills` writes the shipped agent files and removes unshipped ones from its
  namespace.
- `install-agent-skills` refuses a symbolic link on an owned path, and a manifest holding a
  refused declaration.
- the public API is the crate root and four modules: `cli` for a binary's `main`,
  `extension` for writing an extension, `document` for reading a document's parse, `testing`
  for running the core over a mock project. Every other module is private.
- `cli::Gathered` gathers what a run reads before any check; `complete_working_tree`
  returns it.
- `cli::Command`, `extension::Inputs`, `extension::ExtensionReport` and
  `extension::Resolution` are non-exhaustive.
- the `testing` feature is removed.

#### knowledge-architect-methodology

- the first installed skills, decision-recording and issue-tracking. The
  package ships its build script and its content/ directory, from which the list of shipped files
  is generated.
- the planning skill, and the transcript-conformity reviewer agent.
- review, and the reviewer agents standing-state, decision-record,
  routing, code-claims and cold-implementer.
- setup, agent-configuration, and the primer, which the project's root
  CLAUDE.md imports.
- goal-setting and the retrospective.
- goal-setting places a goal in the Component responsible for it; setup
  proposes two goals for a project's maintenance tool.
- setup gains a section for a Rust project: one maintenance crate pins the
  checker and runs the gates library, with its aliases and a continuous integration workflow.
- the design skill, forked from designing-together 0.6.0; the retrospective carries
  its expectation set.
- every installed skill is named by its activity as a noun: design,
  decision-recording, issue-tracking, review, setup, goal-setting, agent-configuration, planning,
  retrospective.
- the transcript-conformity reviewer tells a scope change from an agent's addition,
  and the planning and review skills keep an addition until the owner rules.
