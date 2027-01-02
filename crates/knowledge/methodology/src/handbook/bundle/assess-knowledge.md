# Could a contributor rely on the project record?

%% See `design@methodology@assessing-existing-work` and `design@methodology@recovering-reasoning`.
Use this alongside [Assessment](handbook:methods/assessment.md) when
the question is what readers can learn from the accumulated record.
Use [Recording](handbook:methods/record.md) to judge the explanations
and connections you find.

%% A pass over such sentences removed instructions and permissions with the agreements. See `design@methodology@designs-rest-on-argument`.
If an entry speaks of the owner, its text may not show whether they agreed or gave an instruction. Settle that in the commits and saved
exchanges before you propose to change it. If nothing is left of them, say that it is uncertain, and read [how to keep what could be an instruction](handbook:references/knowledge/recovery.md#decide-what-to-do-with-each-argument) before you edit.

Ask what can safely disappear, what still
serves a purpose but misleads, and which constraints a reader could
miss. To make a first reading manageable, set aside material that seems
obsolete. Before proposing removal, check what a reader would lose
and [what depends on it](handbook:methods/investigate.md#who-draws-a-conclusion-from-what-changes).
Check which [implementation gaps](handbook:methods/investigate.md#find-the-knowledge-behind-the-answer)
still describe the software.

## Start with a decision someone could get wrong

Suppose a contributor wants to remove an expensive conversion from
an importer. Could they tell which consumers need the converted values?
Try approaching the question from two directions.

- **From the work.** Start at the conversion. Follow comments, callers,
  tests and the terms an implementer would search for. Where would
  they first learn of a consumer outside this repository?
- **From the promise.** Start with what users are told the export
  contains. Find where the project explains that promise, what
  implements it and what would detect a breach.

If you already know the answer, give a reader the proposed task before
showing them the explanation you expect them to find. Compare where
the two routes lead. An informed reader who starts with the exact
identifier has already solved much of the discovery problem.

| What happened? | What to examine next |
| --- | --- |
| The reader reached the right conclusion by tracing several releases. | What established knowledge would spare the next reader that search? |
| The explanation exists but neither route reaches it. | Try the titles, area introductions, terminology and connections where a reader first has a reason to look. |
| Two accounts lead to different conclusions. | Check dates, conditions, intended behaviour, actual behaviour and any agreed gaps before judging which account needs repair. |
| Both routes agree. | Could both repeat the same mistaken assumption? Look for an independent observation, an external commitment or a decision only the owner can explain. |

## Why did someone miss what the project knew?

%% See `design@knowledge@where-knowledge-was-lost`.
When work overlooked something that was known, follow that knowledge from its source to the choice. Repair a defect in the software right away. Find where
the knowledge stopped before you change the record or an instruction because of it. The likeliest explanation is enough, if you say that it is one. A second copy of a passage helps nobody who read the first one and misunderstood it, and it has to be kept up to date too.

| Where it can stop | What to look at |
| --- | --- |
| Nobody wrote it down. | Could they have learnt it at all? |
| It is written where no tool recognises it. | Does a lookup of that kind of knowledge show it? |
| They never looked, since they were sure or saw no occasion. | What could have told them, where they made the choice? |
| The search does not lead to it. | Start with the problem alone, in the words of someone who has it. |
| It did not reach them in time. | The assignment or the exchange they really had, and the record at the revision they used. That a lookup works today does not show that it did then. |
| They read it and understood something else. | What did they take it to mean in their case? |
| They understood it and did otherwise. | What stood against it? They can have been right. |

Several can hold at once. If the evidence does not tell them apart, say so.

## Read through a change in meaning

Take a promise that has changed. Follow an incoming citation and
state the conclusion its author drew. Would you reach it from the
current text? Suppose the export now includes a unit only on request.
A reader following the link can still find the unit description while
the importer assumes every file carries one.

Try the reverse lookup from the promise too. Would a contributor
changing it find that importer? Search outside the set of references.
A missing link matters when it hides a consequential connection.
An unnecessary one can suggest that a decision depends on a premise
it merely illustrates.

For a finding used in design, check whether the reader encounters
its limits in time. Compare what a lookup delivers with the source
and its enclosing introductions. If the reader needs a qualification
before relying on the result, decide whether to repair the explanation,
the connection or the tool delivering it.

## What should survive a rewrite?

Pick a subject whose solution has changed. Compare the problem the old
approach solved with what the new one protects. A restriction may have
lost its purpose. A rejected alternative may explain why an attractive
simplification would bring the problem back.

When the reason is missing, read [how to recover it from history](handbook:references/knowledge/recovery.md).
A reader can reconstruct the earlier concern while another traces
current behaviour. Where they disagree, look for a later ruling or a
changed premise. Old records may organise the question entirely
differently.

Imagine removing apparently obsolete material from a small group of explanations.
Can someone still understand the problem, challenge the reasoning
and find the uses that depend on it? Check across the boundary of
the group. A short local account can hide a cost paid by every reader
who now has to reconstruct the same explanation.

For a whole migration, a temporary inventory of subjects can help
notice lost areas. It cannot establish that the reasoning survived.
Try an actual decision again using the revised account.
