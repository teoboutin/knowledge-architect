# What old studies in retired plans still had to give

The owner asks an agent to look for conclusions of old studies that the project no longer uses, and they discuss what to bring in (Q16 to Q20). It follows the discussions of identifiers, links and entries,
Q1 to Q15, in the same session. It is worth keeping for what the owner says on findings from outside the project (Q18), and for why Review keeps its sentence on when to stop repeated rounds (Q20).

Some statements changed afterwards. The list of what nobody read, in the message of 13:22, is wrong, and so is the sentence of 13:24 on a clean rebase, which needed another repair. The commit “Name repairs of code among those that deserve a reader, and use
what old studies had left” has the result and the right list.

Historical evidence only. Instructions quoted here may no longer apply. Made with
`klarch transcript show --conversation --full --redact`. Tool calls and the reports of subagents are left out. Passages on personal configuration and on another project are left out and marked. L numbers locate the native lines.

[L2758 agent 2027-01-02 12:44]
Windows passed too, so pull request 351 is fully done and nothing of mine is still running.

The next step is yours: shall I start with the unused conclusions in retired plans? I'd compare the ten findings of the old study with today's record and bring you what is missing, before changing anything.

[L2759 owner 2027-01-02 12:51]
start with the unused conclusions in retired plans

[L2762 agent 2027-01-02 12:51]
I'm starting with the issue and the study itself.

[L2786 agent 2027-01-02 12:51]
Most of these suggestions sound familiar from today's Design and Discuss. I'm now checking each one against the record, above all those I can't place.

[L2834 agent 2027-01-02 12:52]
The study on designing with the owner is compared. **Nearly all its advice is in today's methods, but some of the evidence behind it is not.** Nothing in the project is changed.

**Already used:** developing your idea and the agent's equally, checking what an accepted choice entails, restating what is settled, asking questions that don't just invite a yes, the vocabulary lesson from Ventus, and comparing with the system you replace. [Left out: a sentence on personal configuration.]

**What didn't arrive:**
1. **The published research behind our way of discussing.** Version 0.12 had about a page of it in a README, and today's project cites none of it. It covers why argued disagreement beats seeking consensus, why invented opposition is worse than none, and why common examples narrow ideas. It also lists the results that speak against our methods.
2. **A count of how you answer.** In one long discussion, 76 answers to questions that invite a yes had a median of 15 words, and 18 answers to open ones had 69. It shows a connection and not a cause. Discuss gives the advice without this count.
3. **Don't argue for a redesign in the middle of an incident,** but come back to it afterwards, before the pattern is forgotten. I found this nowhere.
4. **A working document says up to which message it is current.** That would help when it's compared with the conversation after a compaction.

The issue says the other studies can rest if the first yields little. In advice it yielded little, but the lost evidence made me look further. So I've sent seven investigators through the other reports of that plan: the rest on design, and those on implementation, investigation, planning, first contact, review, authoring and recording. I left out the reports on rebuilding the knowledge model, about 400 KB, which are about our code and not our methods.

When they're back, I'll check their claims and bring you one short list of what I'd add and what I'd leave out.

[L2917 agent 2027-01-02 12:55]
The first report is back, on investigation. Again, nearly everything is already in the project, and nothing argues against a choice we make today. Two points may be worth a decision:

- [Left out: a point on personal configuration, as a limit of what we observe here.]
- **Nobody asks an investigator which entry they almost reported** and why they set it aside, although we have cases where that was where the answer lay.

I'll check both claims myself when the other six reports are in, and then bring you one list.

[L2923 agent 2027-01-02 12:55]
The second report, on implementation, is in: almost everything is used, and nothing argues against a choice we make today. Of its four small points, two seem worth keeping:

- **An open question of ours now has an answer, as far as a search can tell.** An issue asks whether you ever discussed dropping the advice on measuring performance. The saved exchange of that time doesn't mention it, so it looks like an oversight and not a decision. Your view of 26 December on that issue still holds.
- **Something you agreed to isn't recorded.** A restructuring already judged worthwhile is a matter of scheduling, and its merit isn't reopened unless the reasons change. You said yes to that, and today's designs don't say it.

The reports on design, planning with first contact, review, authoring and recording are still to come.

[L2935 agent 2027-01-02 12:55]
The third report, on recording, is in, and its second point matters most. Again, nearly everything else is used.

- **An open issue recommends something we gave up.** `how-to-find-where-a-project-misses-its-goals` says we adopted a test for splitting entries: parts that lose to different alternatives. That test led to seven disputes and was replaced on 6 December. This is the same kind of trap as the premortem, because someone who takes up the issue could bring it back.
- **Names that state one case go out of date with the next case.** An agent once judged that 27 of 189 titles did that. Our new design on identifiers doesn't mention this cause of renames, which is easy to avoid. It fits what you said about names giving a rough idea.
- **Checking quotations by tool is costlier than our record suggests.** It reads as if one search had trouble, but it was nearly all of them. Three open issues propose such a check, and none mentions the cost.

Still to come are design, planning with first contact, review and authoring.

[L2956 agent 2027-01-02 12:55]
The design report is in, and it corrects something I told you. I said the advice against a redesign in the middle of an incident was nowhere. It was weighed on 1 January, when we went through the small instructions of 0.12, and left out with reasons. So I take that point back.

**From the report itself:** almost nothing is left. The strongest case is about selection forms. An agent put four design questions to you in one, and you picked its first option each time. Then you wrote "This is not a discussion. You are proposing shapes without exposing arguments and rationale". Discuss already advises against such forms, but without that case.

**The plan held more than my copies.** I took them from 21 December, and by its retirement on the 25th it had about 60 more reports, for example on foundations, examples and the migration. I'm not sending anyone through those now. So far these studies yield few and small points, and I'd rather decide with you once the reports on planning, review and authoring are in.

[L2966 agent 2027-01-02 12:56]
The report on authoring is in, the fifth of seven. Nearly everything is used here too, and two points touch a choice we make today:

- **Reviewers can miss an instruction that nobody needs.** In one case, five specialised reviewers did. Our instructions reviewer has the question "What could go?" only as an optional idea and not as a check made every time. Against making it a check: it's one case, and such a check could remove a safeguard that only looks idle.
- [Left out: a case from another project.]

It also measured something that could help if anyone proposes a strict entry test for instructions again. Under the old one, the text still nearly tripled.

I'm waiting for the reports on planning with first contact, and on review.

[L2977 agent 2027-01-02 12:56]
The report on review is in, and it has the strongest finding so far. **It concerns a choice you made on 23 December without all the evidence we had.**

You left it to whoever does the work whether a repair gets another independent reading. As the only risk, you were told about eight faults in decision records. Two cases in code were not mentioned, neither then nor in the design today:
- In one, the first repair left five failures on accepted inputs and eight mutations that no test caught. The next left two and four, and the third only gaps in tests. So the rounds did settle down, while our design says they could go on without end.
- In the other, a reader who was sent only by chance found that repaired code dropped a crate's entries.

In the first case you had also asked that repairs which change behaviour be read again by the code reviewers. That request isn't in our record.

This doesn't show that the rule is wrong. These are two selected cases, and in a third, repairs that nobody read again have no known fault. But it's what you should have had in front of you, so I'll check both cases at the source and bring you the question properly.

Now only the report on planning and first contact is missing.

[L2987 agent 2027-01-02 12:56]
All seven are in. Before I propose anything, I'm checking the claims that would decide something at their sources.

[L3008 injected compact-boundary 2027-01-02 12:57]
compaction, trigger auto

[L3045 agent 2027-01-02 12:57]
Next I'm checking the last claims at their sources: the two retrospectives, the split-test wording, Plan's history, Q459 and the quotation counts.

[L3071 agent 2027-01-02 12:57]
Two last look-ups: what Review tells a contributor about repairs today, and the advice on Plan.

[L3082 agent 2027-01-02 12:58]
I've finished with the unused conclusions in the retired plans. Seven agents compared the first edition of the old studies with today's project, and I checked the claims below at their sources unless I say otherwise. **Nearly everything of value is already in use.** One finding deserves a real decision, two are smaller choices, and the rest are small corrections. Nothing has been changed yet.

## Q16. Who reads a repair that changes code?

On 23 December you left the reading of repairs to the agent's judgement. The agent warned you about eight faults from unread repairs, but they were all in the project record. It didn't mention two code cases from 27 November:

| Case | What fresh readers found in the repairs |
| --- | --- |
| Changelog command | First repair: 5 failures on valid inputs and 8 mutations no test caught. Second: 2 and 4. Third: no failures, and 3 test gaps. |
| Changelog checks | A command that silently dropped a crate's entries, and 10 uncaught mutations. That reader was only sent because the first one had been lost. |

- **Why it matters:** you expected fewer faults because reviewers now propose fewer bad actions. These faults were in code the repairs had written or moved, so that reason may not cover them. In the first case you had also asked for every behaviour-changing repair to be reviewed again.
- **Limits:** these are two selected cases and give no rate. One Thaum branch merged unread repairs with no known defect.

**I'd keep the agent's discretion and make two changes to Review:**
- Its examples of when a reader pays would include "adds or changes what the code does". Today they are a new consequential choice, or something the reviewer had tested.
- It says to stop and rethink "if each round finds faults in the last repair". I'd add "and they are not getting fewer", because the first case would have been stopped while it was converging.

The design would also get both cases. The cost is more readers on code repairs. The strongest alternative is to make that reader mandatory. It would catch more, but it brings back the repeated rounds you wanted to end, even for tiny repairs.

## Q17. Should Plan say that the record can change under a plan?

A branch was rebased onto ten commits, one of which had already recorded the defect its plan asked to record. It then opened a duplicate issue. Plan asks whether a new caller has appeared or someone has done part of the work, but doesn't mention new designs or issues.

I'd add that, both for picking up a plan and for taking in other people's commits. It costs about a sentence. The case against is that review caught this duplicate before the merge.

## Q18. Should we restore the literature behind design discussions?

Version 0.12 compared our discussion method with about a dozen published studies, on real dissent, agreement-seeking and when examples narrow ideas. No record mentions them now. I'd keep them as one finding with their limits, and add no instruction. I haven't read the papers, so I'd check each one first and drop any I can't confirm. The alternative is to leave them in history, since no current choice depends on them.

## Small corrections I'd make together

- **Splitting entries:** an open issue says we adopted a "better sign" for when to split an entry. That test was dropped on 6 December after seven disputes, and the issue doesn't say so.
- **Checking quotations:** the record keeps one search where all 14 agents failed their first check. The agent's report says it also happened in 19 of 19 and 22 of 25, which matters for three open issues that propose such checks.
- **"No correction by the owner" in 75 of 95 branches:** add that this only counts drift you noticed.
- **Postponed restructurings:** you agreed in December that one already judged worthwhile is only a matter of scheduling. The design doesn't say so.
- **Names that list today's cases:** they go out of date with the next case. An earlier audit judged 27 of 189 titles to be like that.
- [Left out: the same point on personal configuration.]
- **Your answers:** questions asking for agreement got a median of 15 words, and open ones 69. This is an association only.

## What I'd leave out

- The other counts on plan gaps, shared passages and record growth, because they wouldn't change a current choice.
- Further examples of points the record already makes.
- A ban on redesigning during an incident, which was judged and set aside on 1 January.

## Q19. Should we read further?

About 60 later reports are mostly unread, and nobody has checked 92 issues deleted in two clean-ups for observations worth keeping. I'd send two agents: one for the reports on subjects the first set didn't cover (foundations, assessment, migration and operations), and one for the deleted issues. I'd skip the rest, given how little this round found. Stopping here is also defensible.

If you see a better way on any of these, or know something about those November repairs that the reports miss, tell me.

Do you agree that I make the Review, Plan and literature changes (Q16 to Q18) and the small corrections on a new branch, and send those two agents (Q19)?

[L3083 owner 2027-01-02 13:15]
q16 q17 agreed
q18 I am hesitant on this. I htink most of these items were pretty good grounding, but agents tend to exagerate the weight of findings from outside, especially on the subject of agent behavior, or to over generalize outside observations without sufficiently comparing the full context, and without weighting sufficiently that we have potentiallly many more way to leverage and act differently in our workflow than there were in condisitons observed outside.
I want to avoid these kind of generalisations entering the project withoug being properly weighted, and preferably in a discussion with me.
Maybe we can leave this in an issue for later. This is not urgent.

q19 agreed on sending two agents to take a quick look. There should not be that much things of value that we forgot in there.

[L3086 agent 2027-01-02 13:15]
I'll make the Review and Plan changes (Q16, Q17). The literature (Q18) becomes an issue that records your concern and says to weigh each finding with you before it enters the project. You didn't object to the small corrections, so I'll include them and you'll see them listed in the pull request.

I'm sending two investigators now for a quick look, one at the later reports and one at the deleted issues, and preparing the branch meanwhile.

[L3108 agent 2027-01-02 13:15]
The branch is ready. Before I edit, I'm restoring the methods and principles I need, which the compaction dropped, and opening the remaining sources.

[L3137 agent 2027-01-02 13:15]
Sources confirm the main claims. A few remaining passages to open before editing.

[L3156 agent 2027-01-02 13:15]
I have what I need. Checking the neighbouring passages that say the same things, so they don't end up disagreeing.

[L3176 agent 2027-01-02 13:16]
Now the edits.

[L3196 agent 2027-01-02 13:17]
Small wording repairs, then I commit this state and wait for the two readers.

[L3205 agent 2027-01-02 13:17]
The agreed changes are on the branch `features/unused-study-conclusions`, committed and pushed. The record check passes. Nothing is merged, and the reviews and full gates are still to come.

**What changed**
- **Review (Q16):** a repair that "adds or changes what the code does" is now among those that deserve another reader, and the agent still decides. Agents stop and rethink only when the faults are "not getting fewer". Contribute had a near-copy of the first sentence, so I aligned it. The design now has both November cases.
- **Plan (Q17):** it now asks whether a design or an issue on the subject was added or changed. Agents ask again when they bring in other people's commits.
- **Literature (Q18):** an issue now holds the list, your concern, and what to check before any of it enters the record. It asks that what is left comes to you. I also noted your concern in the design on learning from other systems, where an agent planning a survey would look. The list has about twenty works, not the dozen I told you.
- **Small corrections:** all seven are in. You didn't comment on them, so tell me if you'd rather leave one out.

**Worth knowing for Q18:** the record already has a page of outside studies on agent behaviour, added in December, and some of our texts cite it. It states its limits, but your concern applies there too. I left it alone and noted it as a lead in the new issue.

The two agents are still reading the later reports and the deleted issues. Once they report, I'll check what they found and bring you anything that needs a decision. Then I'll send the branch to its reviewers, so they see the finished work once.

[L3220 agent 2027-01-02 13:18]
The later reports yielded nothing: every lead is already in the record, was declined by you, or concerns machinery that is gone. I'm spot-checking that at its two most consequential places.

[L3225 agent 2027-01-02 13:18]
Both places say what the agent reported, so the later studies need no change. The agent only skimmed the 27 migration reports and left out some groups, such as later ones on planning and review. I'll say so when I close the issue about these studies.

The agent on the deleted issues is still working. When it reports, I'll check its findings, finish the branch and send it to review.

[L3239 agent 2027-01-02 13:19]
Three small leads survive. I'm checking each at its source, including rerunning the shallow-clone case.

[L3264 agent 2027-01-02 13:21]
The gates pass. I'm sending two fresh reviewers in parallel: one for the delivered instructions and one for the project record. The reader of our exchange goes last.

[L3275 agent 2027-01-02 13:22]
The quick look at the remaining material is finished, and as you expected, little had been forgotten. The branch is now with two reviewers, and all gates pass.

**Later reports:** nothing to add. Every lead is already in the record, was declined by you, or belongs to machinery that is gone.

**Deleted issues** (89, not the 92 I told you): three small things were missing, and I've added them:
- **Shallow clones:** in a clone without full history, Git names the wrong commit as the origin of a line and reports no error. I reproduced it: the line came from the first commit, and three commands named the fourth. The page on recovering reasons now tells agents to fetch the full history first.
- **Departures from our advice:** six sessions in late 2026 followed our shared text, or began to, because this project's exception stood somewhere else. Setup now says to put an exception close to where a reader acts.
- **Session reports:** a report on how the harness behaved should name the harness and its version. According to the deleted issue, you proposed this in November.

With that, I've closed the issue about unused conclusions in retired plans. **Not everything was read:** the later reports on planning, review, implementation, design and recording were left out, and the migration reports and about 30 of the deleted issues were only read in part. Given how little the rest gave, I'd stop here. The commit message lists what was left out.

Next I'll handle the reviewers' findings, and then a last reader compares the result with our exchange. After that I'll show you what changed in the record and open the pull request.

[L3294 agent 2027-01-02 13:24]
Useful findings. I accept most of them: the condition lost in Contribute, a limit for tiny code repairs, and moving the shallow-clone warning ahead of the searches it protects. I'm looking at the exact places while the record reviewer finishes.

[L3316 agent 2027-01-02 13:24]
I've handled the findings on the instructions:

- **Contribute:** the lost condition is back, so a clean rebase doesn't call for another reading.
- **Review:** a line of code whose effect you can check directly needs no reader. I left the "not getting fewer" wording as we agreed it. Steadily fewer faults are a sign of progress, and another round stays the agent's choice.
- **Plan and Contribute:** Contribute now also asks for new designs and issues when other people's commits come in. Someone who rebases in the middle of the work reads that page, not Plan. You agreed to the question itself, and this is a second place for it.
- **Recovering reasons:** the shallow-clone warning now stands before the searches, and says what to do if fetching isn't possible.
- **Setup:** it now names a way to put an exception close to the reader.

The record check passes, and these repairs aren't committed yet. I'm waiting for the project record reviewer, so that I can look at both sets of findings together.

[L3326 agent 2027-01-02 13:25]
The most important finding speaks against wording we agreed in Q16, so I'm reading its evidence, and the passages behind the other findings.

[L3359 agent 2027-01-02 13:28]
Both reviews are in and I've handled their findings. All gates pass on the repaired branch. **One finding changes something you agreed to, so I need your answer before I merge.**

## Q20. Withdraw half of the Review change from Q16?

You agreed to two changes in Review. The first stays: a repair that "adds or changes what the code does" is named among those that deserve a reader.

The second would have changed when agents stop:

| | Text |
| --- | --- |
| Shipped today | "If each round finds faults in the last repair, stop and reconsider the design or the standard being applied." |
| What we agreed | The same, but only if the faults "are not getting fewer". |

**My argument for it was weak.** I had one code case where the faults fell to zero. The reviewer found the opposite in our own record: the review of your goals went from 136 findings in the first round to 28 in the third, and 25 of those were about the previous round's repairs. You ended that review yourself. With the new wording, a falling count like that could have been read as permission to go on.

I've put the shipped sentence back on the branch. It asks agents to reconsider, and doesn't forbid another round, so the good code case could still have continued. The design now explains both cases.

## Other findings that changed something

- **Your concern about outside studies (Q18):** my text only covered designs that rest on a study. It now covers any entry into the project, including as grounding. The page where agents would add a study says so too.
- **Plan (Q17):** I had left out a condition. A quick look at incoming commits is enough only if none of them changes a design the plan rests on.
- **Contribute:** it now also asks for new designs and issues when other people's commits come in, since someone rebasing reads that page.
- **Small repairs of code:** Review now says that a line whose effect you can check directly needs no reader.
- **Closing the old issue:** the premortem episode that led to it would have been lost, so I moved it to the issue on preserving evidence.

I declined one finding. Two of the small corrections, on postponed restructurings and on names that list today's cases, stand only in our designs and not in the methods that other projects receive. I see too little evidence to add instructions for them. The commit message also lists the conclusions I left out.

After your answer, a last reader compares the result with our exchange. Then I open the pull request, show you what changed in the record, and merge once the checks pass.

Do you agree to keep the shipped sentence on when to stop, and drop the "not getting fewer" condition?

[L3360 owner 2027-01-02 13:33]
q20 agreed

[L3363 agent 2027-01-02 13:33]
Agreed, the shipped sentence stays. Now the last reader compares the result with our exchange.
