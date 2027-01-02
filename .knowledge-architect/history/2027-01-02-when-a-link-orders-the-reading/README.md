# When does a link to a reference order the reading? · 2 January 2027

What the owner and the agent said after the discussion "Why does an identifier tell what its entry teaches?" of 1 January 2027, which is archived too. There we had agreed that no link only offers a page. Here the owner notices that this made up events for links that only cite one, and a premortem goes from an order
back to a suggestion, after an earlier study was found.

Historical evidence only. Instructions quoted here may no longer apply. Made with
`klarch transcript show --conversation --full --redact`. Tool calls and the reports of subagents are left out. L numbers locate the native lines.

[L1617 agent 2027-01-02 10:35]
[left out: the report on the renames that had just been merged]

**What's left from our discussion**

1. **The links that only offer a reference.** You agreed these get the next branch. About 50 links in the methods need a judgement each: name an event and order the reading, or drop the link. I'll show you every link I'd drop before removing it.
2. **The entries that may hold several subjects.** I'd bring you a proposal for each after that.

One decision for the first branch is yours. Our design says some readers won't follow the link to the premortem page and accepts that, which contradicts the new rule. I recommend turning it into an order: read the page before closing a discussion whose direction would be costly to reverse. Such discussions are rare, so the order would seldom come for nothing. The alternative is to keep it as a stated exception.

Should the premortem link become that order, and shall I start the branch?

[L1618 owner 2027-01-02 10:36]
agreed on the change to premortem instruction

[L1621 agent 2027-01-02 10:36]
Starting the branch for the links, with the premortem order as one of them. First I need every link to a reference, with its context.

[L1651 agent 2027-01-02 10:37]
I've judged all 101 links. Most of the weak ones only need an event and an order. Now I'll read the passages I want to change in full, so the edits fit their sentences.

[L1693 owner-queued 2027-01-02 10:38]
are all the existing use of links actuallly needing a read, or used as a "citation" ? Let's not invent events just to fulfill a rule about how to write links between handbook pages

[L1715 agent 2027-01-02 10:39]
I count 16 of 42 taken back. The previous branch changed links under the same absolute rule, so those need the same test.

[L1724 agent 2027-01-02 10:39]
Those all hold: each step really needs its page. I'm committing and sending two reviewers, while the gates run in parallel.

[L1741 agent 2027-01-02 10:40]
No, not all of them need a read. Many links were citations, and I had invented events for them. I looked at every link I had changed and asked one question: would the reader do the step worse without the page?

- **16 of the 42 are plain links again.** For example, I had written "Before you look, read Learn from outside the project" where the design method only asks who else had the same problem.
- **26 keep the order**, because the step really needs the page. Most had a clear moment already and only said "see", such as "If an agent stops without a report, read how to continue it".
- **No link is dropped.** I had planned to propose four for removal, but they are plain citations and do no harm.

**The rule itself was the cause.** Author said "Never only link to a reference", without exception. It now says:

> **If a step goes worse without a reference, tell the reader to read it, when, and what it gives.** Agents pass over "see". Name an event that they notice and that seldom comes for nothing, or they ignore it. Where the sentence does without the page, a link is a citation. Leave it, and invent no event for it.

The design explains this too: an order that mostly comes for nothing teaches agents to ignore the others. I checked the links changed on the earlier branch with the same question, and each of those steps does need its page.

**The premortem** is now an order in two places:

- **Discuss, at the close:** if a direction you chose would be costly to reverse, read how to do a premortem and do one before you propose to close. Skip it if you already did one for this direction. Then tell the owner what it showed.
- **Design:** the same order before such a direction is settled, for work without a discussion. For other directions it stays a choice.

Two reviewers are reading the branch now, one for the instructions and one for the record, and the full gates are running. Nothing is merged yet.

[L1753 agent 2027-01-02 10:41]
All nine gates pass on the links branch. I'm waiting for the two reviewers.

[L1773 agent 2027-01-02 10:43]
Good findings. I'll repair them, and wait for the record reviewer before I commit.

[L1785 agent 2027-01-02 10:43]
The first finding matters. An earlier study of ours argues for keeping the premortem optional, and you didn't know that when you agreed. I'm reading it at the source.

[L1794 agent 2027-01-02 10:43]
The study holds up, and it weakens what I told you. I'll finish the other repairs, leave the premortem part alone until you've decided, and bring you the facts.

[L1799 agent 2027-01-02 10:43]
That section turns out to be only about widening the test run, so my narrower link would lose the rest of the page's help. I'm putting the previous sentence back.

[L1807 agent 2027-01-02 10:44]
The link changes are done and reviewed. But I have to reopen the premortem order: the record reviewer found evidence against it that I hadn't shown you, and two of my arguments for it were weak.

## What speaks against the order

- **A study of ours recommends keeping it optional.** It took a partial look at 81 old plan documents with a premortem. Within a design discussion, only one premortem reopened a choice, and that was in the earliest weeks. The ones it listed otherwise brought small improvements: a missing case, an extra check, an overloaded step split in two. I didn't know of this study when I made my recommendation.
- **"Such discussions are rare" has no source, and is probably wrong.** Our own Design method lists stored data, interfaces that others use and behaviour that users rely on as costly to undo. For a library that is ordinary work, so the order would come up often.
- **My real reason was the link rule.** The premortem link contradicted "never only link", so I proposed an order to remove the contradiction. You've since corrected that rule, and the contradiction is gone with it.

In its favour, the study also found that most of the old cost came from the paperwork afterwards, which no longer exists. And agents do tend to skip what is only suggested.

## What I recommend

Go back to the earlier text in Design and remove the order from Discuss. Design already asks the main question right there: suppose we built it faithfully and the owner still considers it a failure, what happened? An agent can try that without opening the page, so the link is a citation. I'd also record what the study found, so that nobody has to dig it out again.

## The rest of the branch

The reviewers found no invented event among the orders that remain. I made these repairs:

- **AGENTS.md:** it now tells agents to read how to find an exchange with you before relying on it. Without that page they easily see your "yes" and miss the question.
- **Setup:** one link I had turned back into a citation does need its page, and a step that got lost is back.
- **Author:** the rule now has one test, whether the reader does the step worse without the page.

Nothing is merged. All gates passed before these last repairs and will run again before the merge.

Should I take the premortem order back out and restore the optional wording, as I now recommend?

[L1810 agent 2027-01-02 10:44]
The Windows run for the renames passed too, so pull request 348 is fully finished.

On the links branch, only the premortem question is open: should I take the order back out and restore the optional wording? I'll finish and merge the branch once you've answered.

[L1811 owner 2027-01-02 10:47]
agreed restore the optional wording for premortem
