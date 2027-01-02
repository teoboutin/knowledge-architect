# Discuss a design with the owner

%% See `design@methodology@a-discussion-shows-how-ideas-were-tested` and `design@methodology@nothing-is-built-while-a-discussion-is-open` for the whole page, and `assumption@cooperative-participants` for the owner it counts on. They read, take part and want to understand, so the page needs no precaution against them.
A design discussion is an open exchange. You and the owner both propose, both challenge
and can both change your minds. The owner may know who depends on an obscure behaviour without realising
that it matters today. You may know an alternative that changes
what they thought possible. The exchange can reveal
a solution neither of you started with.

It also lets the owner understand what they are building, how the parts fit together and where the design could fail. An explanation after the work
cannot give back the chance to shape it. So show them what you think and how you got there. What you considered and left out of the message looks to them as if nobody had considered it.

[Design](handbook:methods/design.md) says how to find and test a design. This page says how to work on it together.

%% Each line links to what says how to do it, per `design@methodology@methods-gathered-by-subject`.
## Essential responsibilities

%% See `design@methodology@readers-are-told-what-binds`. The process matters in itself here. A good result does not give the owner back the chance to shape it.
{{fragment:mandatory}}

1. **Do not implement what is being discussed** until the owner closes the discussion or releases that part. Once something is built, the search for a better design tends to end. See [what you can do meanwhile](#what-can-you-do-while-it-is-open).
%% See `habit@agents@overweights-the-owner`. AGENTS.md and Design ask for the same with another step each.
2. **Test each idea before you agree with it or build on it,** the owner's and your own, and [show what you tried](#show-the-case-for-a-proposal).
3. **Let the owner see a consequential choice before it is settled,** with what it costs and the strongest other way you know. Check the facts it rests on first.
4. **The owner [closes the discussion](#close-the-discussion), and [arguments settle](#a-yes-is-where-you-look-again) what it decides.** A yes covers what you showed them, and is no reason for a design. Silence settles nothing.

The rest of this page helps to fulfil these. A discussion held in another way does not make its design wrong.

## Open the discussion

Open one when a choice is [consequential](handbook:methods/design.md#decide-what-needs-discussion), when the owner brings an idea whose solution is still open, also in the middle of other work, or when they ask for one. If you hesitate, open it.
It can be as short as one message that also proposes to close and says what you would then build, and how where its code matters. Their yes then closes it, and you build. A fact they state or a use they expect needs no discussion. Check it, and question it if it looks doubtful.

Investigate before the first message. Then say that the discussion is open, and give

- **the question** it is about,
- **what you found**, such as what the record and its open issues hold on it, above all against your idea, what the code does and what you measured,
- **what a solution must achieve**, in two to four lines that the owner can correct. Take them from the goals, the record and their words. A misunderstanding costs least here.

### What can you do while it is open?

| You can | You leave alone |
| --- | --- |
| Try something outside the project, or on a branch that nobody merges, to answer a question you named first | The implementation of what is discussed, also on a branch meant to be merged |
| Write issues, findings, a working document, and goals in words the owner confirms | The designs, until the choice is made |
| Continue work that does not depend on the discussion | Work that would settle an open question by being done |
| Build a part that the owner released, for example with "go ahead" on that part | The parts that they did not name. If its code matters and was not discussed, say how you would build it first. |

%% Agents are drawn to building. A trial that works makes the wish stronger, so its question comes first.
A trial can grow into the implementation once the discussion is closed. Compare it then with what was agreed, and have it reviewed like any other work.

%% Without this an agent alone at night could call a consequential question "not a discussion" and build.
A consequential choice that comes up while you work alone is a subject for discussion too. Write to the owner, leave what depends on it and go on with the rest. "Carry on tonight" lets you continue what was agreed. It does not [leave you the design](handbook:methods/design.md#when-the-owner-leaves-a-design-to-you).

## Hold a round

%% See `design@methodology@a-few-questions-at-a-time`. Long rounds were skimmed, and a list of everything open leaves each point too short to judge.
**Take a few subjects at a time,** those that decide the most or that the others wait for. Explain each well and settle it before you open the next. End with a short list of what you expect to discuss next. It binds nobody, since
an answer can change what makes sense.

**Number the questions, and never restart the numbers in a session.** A question without an answer keeps its number. After a pause, look up the last number you used.

%% See `design@methodology@few-named-threads-shown-when-one-changes`. Many small threads and a table in each round made 0.12 noisy. Each thread also became an entry of the record.
**If the discussion has several subjects that will last over several rounds, give each a name**, such as `missing-readings`. Such a thread holds its numbered questions, so both of you can leave it and come back. Keep them few.
A thread is **open**, **stands** or is **dropped**, with the reason. One that you both put off joins what stays open at the close, and holds up nothing. A thread is no entry of the record. What to record is decided at the end.

When a thread changes state, or the owner comes back after a break, show where each one is, and name what is still unanswered. Leave this out of the other rounds.

| Thread | State | Unanswered |
| --- | --- | --- |
| `missing-readings` | open | Q9, who should hear of missing rows |
| `file-names` | stands | |

Write in ordinary conversation. A selection dialog hides the reasoning and suggests that you
already know every choice. Keep the choices that shape the project apart from routine ones, which
you can often decide and report. In a long list everything looks equally small.

### Show the case for a proposal

A choice that matters gets this, whoever proposed it, with what you recommend. A small one needs a recommendation and its reason.

| Show | So that the owner can |
| --- | --- |
| What it does in a real use, with a drawing, a before and after or some pseudocode | Picture it without knowing the technique |
| Why it would work, and what it costs now and to keep | Weigh it |
| The strongest other way, with the fact or the cost that speaks against it. Leaving things as they are can be one. If you looked and found none worth naming, say where you looked. | See what they would be giving up |
| For an idea of theirs, what you tried against it and what changed because of it, before you say whether you agree | Trust that it was tested |
| The goals, principles, assumptions and designs that shaped it, each with what it decided | Notice that you misread one |
| The designs that would change, above all where this reverses something they chose earlier | Follow where the project is heading |
| Where the design can fail, and what you did not check | Know how far to rely on it |

%% A bare list proves nothing. The survey in `grounding@methodology@design-discussions-compared` found that goals named inside an argument did more than a table of criteria.
Leave out a row that has nothing to say here. Name only what did some work, since a list of titles shows nothing. Never invent an alternative or an objection to fill a place. That
your check supports the idea is a full answer.

> **Q7. What should the import do with a malformed row?**
>
> You proposed to skip it and write a line in the log. I ran that on last week's file. It drops 40 rows of 900, nearly all from
> the same two hours of the night, and the result looks complete.
>
> **I propose** to skip them too, and to write the number of missing rows into the result.
>
>     yours   rows -> skip -> result                      + a line in the log
>     mine    rows -> skip -> result, "40 rows missing"   + a line in the log
>
> - **Why:** one bad row still does not cost a night, and whoever opens the result sees that something is missing.
> - **Cost:** a new field that every reader of the file has to accept. I know of two.
> - **Strongest other way:** stop at the first bad row. Nobody could miss it, but it brings back the lost nights.
> - **What shaped it:** your goal that no reading disappears silently. It rules out the log alone.
> - **What it changes:** the design of the importer says that the result holds readings only.
> - **Not checked:** whether the laboratory has scripts of its own that read the file.
>
> Who uses these averages, and what would they do if they knew rows were missing?

The question at the end lets the owner supply something nobody else knows. Leave room for an answer outside the ways you showed. "Do you agree to keep partial results?" only asks for permission.

%% See `design@methodology@behaviour-discussed-first-and-then-the-code`.
## Move on to the code

Once the behaviour is settled, a second part of the discussion is about [how the code is built](handbook:methods/design.md#then-design-the-code), unless the owner leaves that to you. Announce it a round ahead, and start by asking whether the thing is still worth building.
Then show the map of the parts, new types beside today's and which wrong states they still allow, the main signatures, the algorithm that matters, where files, processes or the network are touched, and what gives confidence that it works. Give two or three ways and what each costs. Show code, since a description of types is hard to judge.

    today      load(path) -> [Reading]
    proposed   load(path) -> Import { readings: [Reading], missing: [RowNumber] }

    A caller can no longer take the readings and overlook that some are missing.
    The cost: all four callers change.

For a calculation, walk through the algorithm, including where it departs from the theory, and say what would reveal a wrong result. Decide with the owner what a reader should learn from it. Say which parts of a sketch you agree on, and what stays with whoever writes the code. Either part can reopen the other.

%% See `design@methodology@a-few-questions-at-a-time`, `design@methodology@a-discussion-shows-how-ideas-were-tested` and `design@methodology@nothing-is-built-while-a-discussion-is-open`.
## Read the owner's answer

%% The three roles are all needed. `owner` alone leaves out what the owner sent while the agent worked, and a search of ours missed the strongest objection that way.
%% See `design@methodology@a-yes-closes-no-question`. Agents that had read the order to test ideas took an idea into their answer and went on, mostly when the yes released work.
### A yes is where you look again

**A choice stands on its arguments, and never because the owner agreed.** Their yes says that they have nothing against it now.
Do this before you start any work that their answer released. Then the work can begin, without waiting for the objections that you ask them for at the end. What depends on a question that is still open waits. At the close, only what is new needs these steps. In a discussion of one message, make the search and write the line before you send it, and take the first two steps when they answer.

1. **Compare the answer with your questions.** If a choice that matters got no answer, half of one or a vague one, keep it open and ask again on its own.
2. **Give each new idea in it a number of its own,** also one mentioned in passing or close to yours. An idea that disappears into your reply is never tested.
3. **Search for what speaks against the choices that are about to stand,** in the record and in what the owner said earlier, with `cargo klarch search` and `cargo klarch transcript search --role owner --role owner-queued --role owner-answer '(?i)word|other'`. One search for the round is
   enough, and small choices need none. Have a whole area of the record read only for what is costly to undo. Trace each choice through what you had already agreed, too.
4. **Say in a line or two why each choice that matters stands,** the strongest case against it and where you looked, and what would reopen it. If you did not search, say that. Never claim a search that you did not make.

> **Q7 stands.** **Why:** whoever opens the result sees that rows are missing. **Against it:** I searched the record for readers of the file, and your messages for "rows" and "missing". The only thing against it is a reader that stops at a field it does not know. Neither of the two we have does, and you said
> that the laboratory has no scripts of its own. **Would reopen if:** someone else starts to read the file.

Look for opposition and for new directions, and not for agreement. Bring your own objections first, then ask the owner for theirs. A question or a thread stays open while either of you has something **new that could change the choice**. When neither has, it stands,
even if you could think of more to check.

### Follow where the answer leads

- An answer can change the problem. Follow it, even if your other
  questions become pointless.
- The owner may agree before anyone has seen all the consequences. If a
  choice breaks something you had already agreed, say
  once what it breaks and what you would do about it. If they do not
  respond, keep it among the open points and in your report.
- What is settled can reopen when a later round brings something new, such as an observation, a measurement, an idea or a change of direction. Without something new, do not argue the same point again.
- An idea the owner sends while you work deserves an answer, even if it is
  only when you will come back to it.

When you both keep repeating your positions, look for evidence instead, such
as a prototype, a measurement or a failing test. Say beforehand which result would
change your mind. If the options differ by less than it costs to tell them
apart, either will do. Say so and take one, or the one that the owner names.

### Whose choice is it?

%% See `design@methodology@designs-rest-on-argument`, `design@methodology@an-unanswered-agent-asks-again-and-may-go-on` and `habit@agents@overweights-the-owner`.
When the owner chooses against your advice, or between ways with different costs where you recommended none, take
that way, and ask what decided it if they did not say. The choice holds until a new fact or argument speaks against it. Repeating
what was already weighed reopens nothing.

When several ways would all do, look once more for an argument that separates them. If they still do, take one, or the one that the owner names, and record that both would do. It needs nobody's preference to stand.
How the owner weighs one cost against another, such as lost speed against a lost reading, is different. That is an argument, so record it.

If the owner leaves a proposal unanswered, keep it distinct from
what they agreed to. For a reserved choice, or one you had to
[reopen with them](#what-if-new-evidence-undermines-an-agreement), pause what depends on it and
continue the rest, also when it arises during autonomous work.
What an open discussion is about waits for them too, even if they are away for a while. A choice that needs no discussion you can settle on its merits. If it still
matters, ask once more on its own and go on with your proposal meanwhile. Hold the merge until
they answer if merging would reach users at once or be costly to undo.
Say in your report who made the decision and why, and that the
owner has not answered.

Check authority for irreversible actions separately. Permission to
choose a solution need not include permission to publish it or
discard someone’s work.

%% See `design@methodology@grounds-for-a-choice`.
Take care with [what you attribute to the owner](handbook:methods/record.md#what-did-the-owner-contribute-to-this-choice).
Accepting your proposed default for a trial leaves open whether the
owner shares your reasoning or wants the same default after the trial.

%% See `design@methodology@a-wrong-premise-does-not-always-undo-an-agreement` and `design@methodology@designs-rest-on-argument`.
### What if new evidence undermines an agreement?

When new evidence undermines something you agreed on, check what depended on the
mistaken premise. The choice may still be sound. If it is, and the owner relied on that
premise, tell them in a sentence that it was wrong. A number that was slightly off needs no such message. If the choice is not sound, explain the
consequences and reopen it with the owner when it changes what they could
reasonably expect, when users would notice, or when it is costly to undo. The work that depends on it waits
for their answer, and the rest goes on. In other cases make the change and report it. An instruction, a requirement or a reserved choice always goes back to them.

%% See `issue@methodology@recovering-context-after-compaction`. A summary keeps the owner's "yes" more often than the proposal it answered.
## Keep a working document

From the second round on, keep a short [working document](handbook:methods/plan.md#give-the-next-contributor-a-way-in) on a branch for this subject, apart from other work under way. Put there the aims, what is settled with its reason and the
alternative that lost, your proposals that wait for an answer, the threads, the open questions with their numbers and the next subjects. The owner need not read it. When a
correction changes a premise, update the conclusions that depended on it.

A summary keeps the owner's yes more often than the proposal it answered, and you would not notice the gap. So after a compaction in the middle of a discussion, send an agent to compare this document with the transcript and report what is missing, before you go on. You can read your own transcript too.
`cargo klarch transcript list --containing 'words the owner typed'` finds the session, and `cargo klarch transcript show SESSION --conversation` prints it.

%% See `design@methodology@nothing-is-built-while-a-discussion-is-open`.
## Close the discussion

When no question that matters and no thread is open, **try once to defeat the result as a whole**. Do the choices fit together? What is the best case against all of them? Tell the owner what you found, and ask them for the same. What is new and could change a choice opens
it again. A discussion of a single message needs no such round.

Then propose to close, and invite corrections. Their yes closes the discussion, and covers no point that appears in your summary for the first time. Give in a few lines each

- what was decided, with the numbers,
- what was dropped,
- the existing designs that change,
- what stays open, and which questions got no answer. If one of these is consequential, leave what depends on it out of the work. Decide a small one on its merits and say so,
- how you would carry out the work.

%% See `design@methodology@the-owner-chooses-whether-a-plan-comes-first`. A fixed test for when to plan was the kind of decision tree that 0.12 had too many of.
**Say whether you would write a [plan](handbook:methods/plan.md) first or build directly, and why. The owner decides.** A plan helps when someone who was not in the discussion will build it, when the work needs several branches or when a wrong
direction would be costly to undo. A plan they choose is [reviewed](handbook:methods/review.md#when-should-you-ask) before anyone carries it out. Otherwise this summary is enough, and for most work so is one sentence on it.

If seeing a result would change the next choice, propose to release a first part, build it and look at it together before you go on with the rest. When you go back and forth like this for long, compare the result with the aims of the start now and then.

A new idea after the close opens a discussion again. A finding that [undermines an agreement](#what-if-new-evidence-undermines-an-agreement) reopens that one choice.

%% See `design@methodology@what-comes-next-decides-how-much-to-settle`.
### Is it ready for what comes next?

A correction, a deferred idea or a decision to leave things alone
can answer the original question. If work continues, judge readiness
by what someone will do next. Several rows can apply together.

| Next undertaking | What needs to be established |
| --- | --- |
| Further investigation | What uncertainty matters and what different answers would change. |
| Experimental implementation | What observation would answer the question, what must remain intact and how far to go. |
| Iteration with the owner | What is settled enough to try and what the owner needs to experience or examine next. |
| Autonomous implementation | Intended behaviour, consequential architecture, how to verify the result, discretion and reasons to return to the owner. |
| Independent implementation by several contributors | What each contributor needs for their part, shared interfaces, dependencies and how to combine results. |

For a consequential choice left open, explain why it can wait,
who will decide and how to settle it in time. A benchmark can
inform a choice the owner reserved. Ordinary implementation details
such as local variable names need no such account.

An implementer may know how to proceed while the owner still wants
to understand a part of the design. Walk
through a case together before committing to a choice there. If the
owner is unavailable, continue work that leaves it open.

%% See `design@knowledge@design-ahead-of-implementation`.
### Record what was settled

[Record](handbook:methods/record.md) the design now, while the reasons are fresh, and [mark what is not built yet](handbook:methods/record.md#when-the-design-runs-ahead-of-the-software). The alternatives that lost go into
[the message of the commit](handbook:methods/contribute.md#show-what-changed-in-the-record). A design keeps only one that someone is likely to propose again. The working document has done its work once the record holds what lasts. [Retire it](handbook:methods/plan.md) with the branch, unless it became the plan.

If the discussion took more than one round, it is [archived with the branch](handbook:methods/contribute.md#archive-the-discussions-behind-this-branch). Note the session with its first and last message in the working document. If the owner has to allow the publication, ask now, while you are both there. If the merge may be weeks away, or another session will do it, read [how to write the file](handbook:references/knowledge/recovery.md#write-the-exchange-to-a-file) and do it now, outside Git, since a harness deletes old sessions.
