# Dividing the entries that answered several questions

The owner and an agent discuss which entries of the record answer several questions, and how to divide or rename them (Q5 to Q11). It follows the discussion of identifiers and of links, Q1 to Q4,
in the same session. It is worth keeping for what the owner says on how much an identifier has to tell, and on entries that are focused on one subject.

Several names changed again after this exchange, since a reader who saw only the names took something wrong from them. The commit “Divide the entries that answered several questions” has the result. The issue did not close. It now holds three more designs to look at. One commit holds the whole change, and not one for each entry.

Historical evidence only. Instructions quoted here may no longer apply. Made with
`klarch transcript show --conversation --full --redact`. Tool calls and the reports of subagents are left out. L numbers locate the native lines.

[L1908 owner 2027-01-02 11:16]
proceed to the entries, what do you propose ?

[L1911 agent 2027-01-02 11:16]
Before proposing anything I need to see what each entry holds and which part its citations rely on. I'll start with the discussion method and the sizes.

[L1923 agent 2027-01-02 11:17]
About 13,000 words in total, and a proposal depends on the details, so I'll read the entries myself, with every citing passage beside them.

[L1965 injected compact-boundary 2027-01-02 11:17]
compaction, trigger auto

[L1998 agent 2027-01-02 11:18]
Every citation is now in view. Before I open the discussion I'm restoring the principles, the assumptions and the methods, and reading the entries that remain.

[L2039 agent 2027-01-02 11:18]
Before I propose anything on the rigid-rules entry, one check could change the answer: the habit register may already hold half of it.

[L2058 agent 2027-01-02 11:19]
The discussion on the entries is open. I've read the twelve entries and the places that cite them, and **nothing is changed until you close this or release a part**. I start with the cluster on how firmly to instruct agents, because its names mislead most, and with the small cases. The three other large entries come next.

**What a solution must achieve** (correct me if this is wrong):
- Someone who sees only a citation can tell which answer it leads to.
- Each new entry already has readers of its own among today's citations.
- No reasoning gets lost, and no entry is split just because it is long.

## Q5. The rigid-rules entry and its neighbour

`agents-stretch-rigid-rules` answers two questions. Of its 18 citations, 11 want the three levels (essential, plain, guidance) and 7 want the habit of over-applying rules. That habit already has an entry, `habit@agents@applies-a-rule-too-far`, so this needs **no split**.

| Today | I propose |
| --- | --- |
| `agents-stretch-rigid-rules` | Rename to `give-an-instruction-no-more-authority-than-it-needs`. It keeps the levels and how a good method turns into a bad rule. |
| Its cases and your words on over-applying | Move to the habit, which has two of the three cases already. The 7 citations are reread, and most will go there. |
| "Why the form of a sentence is a choice", now in `instruction-admission` | Move here, since it decides between a plain instruction and guidance. |
| `how-much-authority-an-instruction-has` | Rename to `readers-are-told-what-binds-and-who-can-lift-it`. It covers how a reader recognises what binds, not which level an author should choose. |

- **Cost:** about 35 citations to reread. The levels would be one step away from the cases that motivate them.
- **Strongest other way:** merge the two entries. But most citations of the second only want to know why a method has a heading for essential responsibilities, and they would land in a text of over 2,000 words.

## Q6. Split `instruction-admission` into three

"Admission" tells nobody anything, and its 16 citations fall into clear groups:

| Entry | Holds | Citations |
| --- | --- | ---: |
| `teach-what-an-agent-would-not-think-of` | What to teach, what explains a missing action, when to act before an incident | 6 |
| `most-orders-go-without-a-reason` | Which three kinds of order need their reason, why no stories, what wording cannot do | 4 |
| `old-examples-keep-teaching-a-retired-rule` | The copied test comments, and what to check when retiring a requirement | 4 |

The other two citations want the levels, so they follow Q5.

- **Cost:** someone who wants the whole picture of writing instructions opens three entries. The Author method still gives it in one place.
- **Strongest other way:** rename only. No honest name covers both "give a reason" and "old tests get copied".
- **Weakest part:** the third entry is only about 270 words. `experience-into-guidance` tells the same incident from another side and could take it, but that name would not lead anyone to it.

## Q7. Six small cases

| Entry | I propose | Why |
| --- | --- | --- |
| Issue `some-commands-print-instead-of-returning-a-result` | Give the false pass its own issue, `a-manifest-nobody-configured-gives-a-false-pass` | 3 citations want only that, and a fourth wants both |
| `no-register-for-rejected-designs` | Merge into `rejected-alternatives-stand-beside-the-choice` | Same argument. Only one passage cites it, and the twelve shared alternatives are all it would add. |
| `what-session-and-owner-reports-established` | Separate your reports from the first intake of session reports | 3 citations want yours, 2 the intake |
| `audit-findings` | Three findings: audits, goal reviews, and how often a warning was needed | 2, 2 and 3 citations |
| `workflow-probes`, harness measurements | Move to `handbook-file-reads`, which cites them | Same question |
| `workflow-probes`, the rest | Separate the small model's trial from the counts on writing decisions | 1 and 2 citations |

These are mostly mechanical. The trial of the small model would be a very short entry with one citation, which I accept because nothing else there is related to it.

**Not checked:** the new names have not been read blind by anyone who doesn't know the entries. I would have that done before the merge, as for the 171.

## Next, with the direction I lean towards

- **`guidance-selection`:** split in three: the reader chooses the method, principles are read in full, and the 40,000-byte limit.
- **`review-axes`:** separate "each question gets its own reviewer" from what a role teaches its reader.
- **`structure-the-flow`:** give "nothing under discussion is built" its own entry. Two passages may belong with Design instead of Discuss.

For Q5, when you look for why we have three levels, would you expect to find the cases of over-applied rules right there, or is a pointer to the habit enough? And is there anything in Q6 or Q7 that you would keep together?

[L2059 owner 2027-01-02 11:33]
You say "Someone who sees only a citation can tell which answer it leads to.", I think there still should be a limit to that. There is only so much we can transmit with a short slug. We do not need them to transmit eveything of a subject at all costs. That they give a rough idea of the subejct and its answers without misleading a reader who does not open the subject in full is enough, I would say.

q5 agreed. I think this entries dates back from before we had the ahbit register, and it probably got to this state with many small updates and changes over time.
q6 agreed. I think it went through the same historical edits as q5. We can't expect giving the whole picture of writing instructions in as little subjects as possible. That would be making bad usage of our own recording guidance IMO. I'd barely call aving to open multiple ones, the point is to have entries focused on one subject and understandable independently, one by one. This facilitates the work both for an implementer and a reviewer checking the result against design subjects.
q7 agreed

[L2062 agent 2027-01-02 11:33]
Both remarks reach further than these entries, so I'm checking them against our own guidance and the remaining citations before round two. From this round on the discussion also needs a working document on its own branch.

[L2090 agent 2027-01-02 11:34]
You're right on both remarks, and they change the proposals below. Q5 to Q7 are settled as shown and written down in `docs/work/split-mixed-entries/README.md` on the branch `split-mixed-entries`. Nothing is built yet.

On Q6, I counted "opens three entries" as a cost, and I agree it isn't one. I also used a rule from the issue, that each part needs citations of its own. Our record asks something else: whether readers can use the parts independently. So citations are now only evidence here. The limit in the record is your own earlier observation: splitting at every change of argument makes a search return one side of a tradeoff.

## Q8. Say in our guidance how much a name has to tell

`identifiers-tell-what-entries-teach` says that we put "as much into them as a name can hold and stay true". That invites the overreach you describe.

**I propose** to say there, and in one sentence of Record, that a rough idea of the subject and its answer is enough, as long as it misleads nobody who never opens the entry. I would also shorten two names from Q5:

| Agreed name | Shorter |
| --- | --- |
| `give-an-instruction-no-more-authority-than-it-needs` | `how-much-authority-to-give-an-instruction` |
| `readers-are-told-what-binds-and-who-can-lift-it` | `readers-are-told-what-binds` |

The first loses "no more than it needs", but it still tells the subject.

## Q9. `guidance-selection` becomes four

| Entry | Holds | Citations |
| --- | --- | ---: |
| `readers-choose-the-method-not-a-tool` | Why no tool picks the next chapter | 1, and the README example |
| `methods-and-foundations-are-read-in-full` | Principles and assumptions in full, cut output, what to restore after a compaction | 5 |
| `no-handbook-page-over-40000-bytes` | When to look for a split, and the firm limit | 4 |
| `a-method-guides-an-activity` | What makes a page a method or a reference | 3 |

Five more citations are in an issue that tells how past changes went. Each goes to the part it speaks of.

- **Weak point:** the third name becomes false if Codex changes its limit. I accept that, since the entry would need rereading then anyway.

## Q10. `review-axes` becomes six

| Entry | Holds | Citations |
| --- | --- | ---: |
| `each-review-question-gets-its-own-reader` | Why one general reader was not enough, and the order of readers | 7 |
| `what-a-specialist-reviewer-looks-for` | The table of perspectives, and your "do not change them on a whim" | 7 |
| `a-convincing-result-can-still-be-wrong` | Getting beyond first agreement, and the `squash-scattered` case | 2 |
| `derive-the-answer-before-seeing-ours` | When an independent derivation pays | 2 |
| `a-finding-says-what-acting-on-it-costs` | Why reviews were costly: their findings, not the number of readers | 2 |
| `reviewers-look-for-evidence-themselves` | Why lookups do not go through the main session | 1 |

- **Strongest other way:** keep the last two inside the first, since they are short (about 170 and 135 words). But someone who wants fewer reviewers and someone who writes a reviewer's brief ask different questions.

## Q11. `structure-the-flow` becomes six

| Entry | Holds | Citations |
| --- | --- | ---: |
| `a-discussion-shows-how-ideas-were-tested` | Proof of work, what the 0.12 skill asked, equal care for both sides' ideas, what we saw in sessions | 4 |
| `nothing-is-built-while-a-discussion-is-open` | Visible opening and close, and the document that survives a compaction | 7 |
| `a-few-questions-at-a-time` | Small batches explained at length, no menus, why no thread tables | 0 |
| `designing-and-discussing-are-two-methods` | Why there are two pages | 2 |
| `a-consistent-design-can-still-be-wrong` | Returning to the need | 1 |
| `a-new-word-can-lose-a-distinction` | The Ventus vocabulary case | 1 |

The third has no citation today, and I would cite it from "Hold a round" in Discuss.

- **Where it can go wrong:** "Left out on purpose" holds both the thread tables and your words on showing alternatives. I would divide it between the third and the first, and have a reader compare old and new for losses.

## Proposal to close

- **What you would get:** seven large or mixed entries divided or renamed, and the small cases done. The issue closes.
- **How:** directly, without a plan, one commit per old entry. I reread every citing passage. Then come a blind reading of the names, a comparison of old and new text, and the record and transcript reviews.
- **Not checked:** I sorted most citations from a few lines around each, so some may move to another part. I will tell you if that changes an entry.
- **Left open:** three other entries that earlier readers suspected of holding two subjects. I would look at them after this.

Do you agree with Q8 to Q11, and may I close the discussion and build all of Q5 to Q11 on the branch `split-mixed-entries`? If you would divide one of them elsewhere, tell me which.

[L2091 owner 2027-01-02 11:40]
q8 agreed
q9 agreed
q10 agreed
q11 agreed
you can build all of that
