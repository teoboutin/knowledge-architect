---
kind: opportunity
---
# How can an audit discover where a project misses its goals?

A review follows a change. It needs a reason to look elsewhere, so two explanations nobody touched can disagree for months, and an
issue can stay open long after something else resolved it. The owner found that we offered no way to review a project as a whole.

Assessment now teaches how to look for what is worth changing, and has questions about alignment with the project's
purposes, per `design@methodology@assessing-existing-work`. We have not seen anyone carry one out. Try those questions on
real work, and decide from the experience whether more guidance would help.

## What to look at

The owner named two subjects, in a list to be completed.

- Whether the design agrees with itself as a whole, rather than for one branch.
- Whether the code follows the design, and both follow the goals.

The owner left a third open: whether the goals are met, and whether the project collects enough evidence to tell. They said that this can never be
settled mechanically. It was to be discussed when they say so.

- Goals carry no measure, so they may hold the work to them less well than when they had one. A merged change that moved against a goal without anyone
  noticing would be a reason to take this up.
- That nothing serves a goal yet is no defect. A new goal is expected to be unmet, and a new project has goals before any design.
- A measure taken from use is often hard to obtain, and we rejected making it part of a goal. See
  `issue@methodology@a-target-project-collects-no-feedback-from-use`.

A session added every open issue read against the project as it stands. A diagnosis can be out of date, or a condition to resume the work met without
anyone noticing. We did this three times in December 2026.

- On the 24th, just after the handbook had been rewritten, investigators read about 200. Of the 19 closed, ten described something that was gone or answered. Most of the
  others were repaired.
- On the 25th agents compared 135 with the code, in the course of repairing them.
- On the 26th three investigators read 118. None was settled. About a dozen had a statement that was outdated or incomplete. One commit had made
  three of these wrong, and two could have been found from the names of the changed files. See `habit@agents@leaves-an-issue-out-of-date`.

The first pass, after a large change, found the most to close. We did not record what any of them cost.

## What earlier audits taught

**Compare a sample of the judgements with the owner.** In October 2026 four agents read all 178 design entries we had, and judged each
against the tests for keeping one. The owner then read every entry that had failed, five random ones per group that had passed, and some of their own choice. Their
disagreements were the valuable result. An entry that the tests admitted and the owner found useless showed that a test was too permissive.
Agents that apply a test show how agents read it, and not whether it is right. Before the run, the session and the owner had also settled which result would show that we record too much, that this is rare, or that a test
is wrong. The session set the threshold at one entry in five.

**Judge a ruling of the owner from history.** The session that followed up the first audit judged from the entries' text alone whether the owner had ruled on
something. The rulings were in commit messages and deleted plans.

**The test given to the auditors can be wrong.** Another audit asked, for 189 entries here and 219 of thaum, "would reversing one part leave the
other standing?" That separated rules from their own exceptions. Four of the audits independently reported a better
sign, parts that lose to different alternatives. We adopted it, and gave it up on 6 December 2026, since reviewers read its words in
two ways and had seven disputes over it, per `grounding@methodology@counts-on-the-old-rules-for-decisions`. So neither is a test to give to auditors. Record asks
instead which answer a reader would come looking for, per `design@knowledge@design-subjects`.

**Agents sent together do not judge alike.** One of these audits reported that agents it had sent out itself used different thresholds, so its counts are uncertain.

**A new rule can concern records nobody thinks to read.** When thaum moved to 0.7.0, the audit for a new rule on naming the owner read the design
alone. 21 of the 28 records that broke the rule were issues.

**One rule over every text of one kind works too.** An audit read every message of the checker against
`design@check@finding-names-the-repair`, with one agent per group of files. Those who repaired the messages verified the findings.

If two questions need the same selection of the record, prepare it once. The owner also suggested that an audit and a review of the same
subject get compatible instructions for judging it.
