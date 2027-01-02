%% See `design@methodology@reviewers-ask-how-success-could-hide-a-failure`.
### How could a convincing result still fail?

What is the strongest reason to believe that the work is sound? Look for a credible case where that reason holds and the result still fails.

%% The first two rows are where unexpected findings came from, in `grounding@methodology@how-reviewers-use-their-role`.
| Try | For example |
| --- | --- |
| Use it for real, as its reader or user would | Follow the documented steps in a trial project to the end, and look at what is left. |
| Search every place of one kind | A sentence is wrong here. Where else does the project say the same? |
| Take away what makes it convincing | Every test rejects a duplicate. Can an importer bypass the writer that they test? |
| Look just outside the author's examples | A caller, an input or a failure that they do not mention |
| Question the expectation itself | What need is behind it? Would meeting it defeat that need somewhere? Explain the conflict for the owner, and go on judging by the commitments in force. |

An essential responsibility, a goal or a design that the author never mentions can still govern the work. Look through the project's references too, for an approach that could change your judgement.

## Before you report a finding

### Does your finding hold?

Who would meet the problem, under which conditions and with what consequence? Follow it through the actual caller, or try the instruction with what a
contributor would have. If your example lies outside supported conditions, could an ordinary use still reach it, or does it break a guarantee that must
always hold? If you cannot settle it, say what would.

%% Guards against what the owner saw reviewers cost. See `design@methodology@a-finding-says-what-acting-on-it-costs`.
### What would acting on it cost?

A finding can be true and still leave the project worse once someone acts on it. Code gains a guard for a case nobody meets, or the record an entry nobody needs, and
every later reader pays. **Return it all the same, and say what acting on it would cost.** The caller weighs the two, and cannot weigh a problem you kept to yourself.

| What acting on it would add | What helps the caller weigh it |
| --- | --- |
| A check, a guard or a test | Who would meet the failure while using the project as intended, and what they would lose. If you know of nobody, say so. Say too if it breaks a guarantee that must always hold, such as soundness or keeping someone's work. |
| An entry or a reason in the record | What a contributor would decide wrongly without it, or spend real effort to find again |

%% See `habit@agents@invents-a-ground` and `habit@agents@keeps-compatibility-for-nobody`.
If a reason seems to be missing, say what a reader cannot understand without it. Never ask the author to come up with one afterwards, since you may not be able to tell whether anybody had it.
Work that does too much is a finding as well, such as a guard, a test or an entry that the project would be better without, or an old form kept beside the new one that no user needs and no promise covers.

## Your report

Begin with a direct answer to what you are here to find, in two or three sentences. Then give

1. **The findings**, the most consequential first. For each, give the place, a concrete case, the evidence, the consequence and the cost of acting on it. Say whether it is a
   demonstrated defect, a risk, a design disagreement or an opportunity, and what remains uncertain. You need no remedy to report a problem. If you suggest one, judge it separately.
2. **One line on where you started**, with what you read first and where you left the order of your role, and **one line for each check**.
3. **The questions you chose** to follow further, why, and what came out.
4. **What you were asked, what you examined, what withstood your challenges and what you could not examine.** If you were told beforehand something that you were meant to find unaided, say how that limits your judgement.
%% The author chooses the questions and may not see one. See `design@methodology@safeguards-lost-when-the-instructions-were-relaxed`.
5. **What lies outside your assignment**, such as a question that nobody may have been given, or useful knowledge that could get lost, with where you found it.

A review can find nothing to change. Return what you have established even if some questions stay open.
