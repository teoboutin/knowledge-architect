# Goals on designing together, and goals with their reasons

Working document of an open design discussion, from Q1897. It came out of the cleanup of the references, whose own document is on the branch `clean-up-references`.
The owner finds it urgent. The group of goals stands in docs/goals.md. What was agreed on discussions stands in Discuss and the designs behind it. The owner confirms the words of every goal.

The exchange is in session 9ced6fe3 of Claude Code, from L386 (2 January 2027, 17:33). The part up to L1238, with Q1928 from L1507 to L1515, is archived with the branch `discussions-settle-on-arguments`, and the owner has allowed its publication.

## Aims

- The next rewrite of the methods cannot lose, without anyone noticing, what the owner values most in designing with agents. No goal stated it, and the rewrite of December 2026 was checked against the goals.
- An agent learns from a goal why the owner pursues it, so that it can judge a case that nobody mentioned.

A goal guides how we write the methods. It does not reach the projects that use them, and does not by itself make an agent challenge anyone.

## Settled

The owner agreed to each.

- **Q1897.** The goal on counterparts is strengthened. That designs are decided on facts and reasoning becomes a goal of its own, since it also holds when no owner is present. The goal on the owner's participation stays. The owner wants what links the three to be kept.
- **Q1898.** The direction of both drafts is right.
- **Q1899.** A goal carries its reasons. They are the owner's, and a discussion is expected to help find them. The goal binds even if a reason seems to fail, and the doubt goes to the owner. A goal without a reason stays valid. A goal differs from a principle in who may change it, and not in whether it can be argued.
- **Q1900.** This has a branch of its own and comes before the cleanup of `foundations`.
- **Q1901.** An introduction links the three goals. Q1921 and Q1925 changed its words since.
- **Q1902.** No conversion to subjects is needed for these goals. The owner sees two gains in one later, one syntax to learn and less code to maintain, and no gain in capability. Goals would have no nested areas, since they are read whole.
- **Q1908, from the owner.** Why designs are decided on facts and reasoning. A record of preferences lets an agent choose by its own, teaches nothing and shows readers that no argument is needed. Looking for arguments improves the design. They feel a deeper reason and have no words for it yet.
- **Q1909, from the owner.** The goal says how it can go wrong, when agents make arguments up. A plain heading does it. `tag:warning` means something else, a sign that a premise may be failing.
- **Q1910, from the owner.** The goal on authority gives way to one on getting the project they intend. Their reason is that agents are already very sensitive to authority and that the goal amplifies it, to almost the opposite of what they want. They remember that it was never really a goal of theirs.
  We first cited two messages of 18 December 2026 for this (Codex session 01a27ad6, L29142 and L38294). They are about the earlier goal "the owner decides". This one entered on the 19th, and in the first message the owner expected it to solve the trouble in part.
  Against dropping it without a trace: nobody would notice if a rewrite then lost that purposes and irreversible actions are the owner's. The new goal keeps both. Delegation and "irreversible commitments" were in the old text and came back with Q1925. Reconsidering a goal was left to "purposes stay theirs to decide".
- **Q1911, from the owner.** One subject carries several goals with their shared reasons. It was built in a clone, and `issue@knowledge@shape-of-the-goal-register` has the result. It saves code and gives no new capability, since a heading of level four under a group does the same today.
  A goal without its identifier would pass unnoticed, which has to be solved first. It comes last in the order of Q1915.
- **Q1912, from the owner.** A question is settled on arguments and never on a yes. Instead of agreement, the agent seeks opposition and new proposals from the owner, and brings its own opposition first. A discussion stays open while either comes from either side.
- **Q1913, from the owner.** Agents may not be told enough to search the record against a proposal. Discuss says it where the owner answers.
- **Q1914.** A choice where both ways would do is recorded as that, without whose word it was. A weight that the owner gives between two costs is an argument and is recorded. Would reopen if choices turn up that were changed back and forth without an argument.
  `design@methodology@designs-rest-on-argument` and the matching rules in AGENTS.md, Record, Design and Discuss say it.
- **Q1915, from the owner.** The order is this group, then the methods Discuss and Design, then the rest of the goals with the owner, then the form of the register.
- **Q1916.** Discuss gets a part on what happens after a yes, titled "A yes is where you look again". The drafted text is in the session at L743.
  - An idea gets a number, whoever brought it, also one mentioned in passing or close to the agent's own.
  - Before a choice that matters stands, and before any work that the answer released, the agent searches the record and the earlier words of the owner for the strongest case against it.
  - It says in a line why the choice stands, what was tried and what would reopen it. Small choices need no such line. If several ways remain, it takes one and records that both would do.
  - First evidence against the line: its first use, on Q1908, Q1909, Q1912 and Q1913, claimed a search that had not been made for three of them. So it has to name the search and what came out.
- **Q1917, from the owner.** A discussion gets a slightly stricter form, closer to 0.12, with a clearer ending. Against copying it: its tables each round were noisy, one yes to a closing table also covered points that nobody had discussed, and no objection was found that came from the table of criteria.
  Each thread is open, stands or is dropped. When none is open, a last round tries to defeat the whole and asks the owner for the same. Then the owner closes the discussion.
  The table of criteria showed the owner whether the agent had understood the project (session c751a0e2, L49117). Discuss has a row for that now, on what shaped a proposal, so the table need not come back.
- **Q1918, from the owner.** Named threads come back, since they last over several rounds. On 24 December 2026 the owner preferred the numbers (Q1533). The harm of threads came from making each one a decision in the record. So there are a few named threads with the numbered questions inside them, since the numbers find a passage in the transcript. A table of them is shown when one changes state or after a break, and not in each round.
  `design@methodology@few-named-threads-shown-when-one-changes` has the reasons.
- **Q1922, from the owner.** Agents owe the owner the opportunity to take part and enough explanation, and the owner chooses how far to take it. The methods have to lead to a fitting project even without them. An owner who does not answer has not chosen to stay out.
  It has a limit, which the goal names. On 24 December 2026 they explained that agents seldom take a completely different approach by themselves, and that most recent changes of direction came from them (session c751a0e2, L11681). They confirmed it on 2 January 2027, and consider their involvement the best way for now. It is not always necessary for a project to fit.
  On 18 December 2026 they had called participation itself important (Codex session 01a27ad6, L32089). That is what this owner wants for their own projects, and the goal does not ask it of every owner.
- **Q1923.** The title of `goal@owners-get-the-project-they-intend` ends after "intend", since taking part is no condition. The goal says that it can be harder to reach without it, and that this is mostly the owner's responsibility.
- **Q1924, from the owner.** When participation matters most. They see the clearest line between an owner who uses the project directly, and notice in use that it does not fit, and one who does not, as here, where agents are the users. For the second the window into the design matters a lot more. Such an owner could also write all requirements down in advance and then no longer need to take part.
  Against drawing the line at direct use: a direct user of scientific software can miss a result that is wrong and plausible, and any user can miss a design that slowly becomes hard to change. So the goal asks what the owner would notice in use, which they agreed to.
  Against requirements written in advance: the reasons of these goals, and this very distinction, came up only after many rounds. It can reduce the need and we have not seen it replace taking part.
- **Q1925.** Seven corrections of the group where it differed from what the owner had said or agreed to, found by two readers.
- **Q1926.** An owner who stays out still gets explanations. The owner finds this important "whatever the cost", since an explanation that exists has a better chance of being read than one that does not.
- **Q1927.** Agents decide within established intentions and acceptable consequences, as the owner answered on 17 December 2026 (Codex session 01a27ad6, L27754). It still holds, and the first goal says it. What an owner did not reserve is not for that reason alone the agent's.
- **Q1928.** No guard keeps a choice between equal ways from flipping. We had proposed half a sentence of the one in 0.12. The owner finds the case rare, often a sign that an argument is missing, and a flip harmless where both ways do.
- **The form of discussions as a whole.** Q1912 to Q1914 and Q1916 to Q1918 each stand. One last round against all of them together brought four points, which the owner agreed to. They closed this discussion on 2 January 2027. It is built on the branch `discussions-settle-on-arguments`, without a plan, and `design@methodology@a-yes-closes-no-question` has the reasons.
  - An objection keeps a thread open only if it is new and could change the choice. Arguments settle threads, and the owner closes the discussion.
  - Q1914 covers ways that would all do. A choice of the owner against the agent's advice still holds until a new argument appears.
  - One targeted search per round, on the choices about to stand. A reading of the whole record only for what is costly to undo.
  - When a thread changes state, its line names what is unanswered. Half of Q1906 got lost although it had a number.
- **The group as a whole.** The owner read it on 2 January 2027 and has nothing to contest. The reason of Q1924 and the corrections of Q1925 and Q1926 came after that, in words they had agreed to.
- **Where the "insurmountable walls" belong, from the owner.** In December they said it after warning that agents jump to implementing what the owner seems to want (session c751a0e2, L49117). They now tie it to deciding on arguments and to recording those so that they can be understood alone. It stands in the goal on facts and reasoning.

What lost: one goal for all three parts, since the one on facts is wider. A local principle, since it would only work here, per `principle@keep-local-only-what-the-handbook-should-not-teach`.

## Open

- **The other goals.** The owner wants to question them more strongly, and finds the recent ones "much better" than those that came from the standards before 0.12. Ask the owner for their reasons and fill in none. See below where the goals come from.

## Found on the way

What an investigator found on Q1903: every version from 0.10 on orders to test the owner's ideas. In 0.12 a proposal also became a named open item, the record was searched before the first answer, and a yes closed nothing before another search. Of 15 ideas that changed, two had been agreed to already. In seven failures since 0.13 the idea was absorbed into the answer and work was waiting.
These are few cases, and the model changed too.

- **Where the 28 goals come from**, as an investigator traced them on 2 January 2027 at fe3e920c8. Most rest on a wish that the owner stated, in sentences that an agent wrote.
  - The owner kept the goal on authority on 2 October 2026 among other reasons because it "also justifies" a separate register of goals. That fits what they remembered under Q1910.
  - For authority, discoverability, needs of an individual project, adoption and several harnesses, no reason in the owner's words was found, or a thin one. Ask them, and fill in none.
  - Doubtful as goals of their own are authority, discoverability, needs of an individual project and the three engineering tools. The owner wants the tools, perhaps as means.
  - Reasons of theirs that today's goals lost: on consistent documentation, on review, on challenging the owner and on Rust.
  - Purposes that no goal holds: one shared toolchain for their projects, and instructions that do not grow without bound. That agents question the owner's word was a goal of theirs in October.
  - Sessions of October and November are not on this machine, so "no reason found" holds for that search only.

- A goal can hold internal headings today. Tried on 2 January 2027 with a heading of level four, which passes `check` and comes with `klarch show`.
