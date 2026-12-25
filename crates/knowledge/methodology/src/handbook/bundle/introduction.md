## Before changing the project

%% See `design@methodology@recognise-design-work` for the trigger.
%% Keep repairs explicit. A reviewer can identify a defect without settling the design of its remedy.
Read the investigation, design and recording methods below before any
change, including documentation edits and repairs during review. Use
them also when asked whether an existing design fits its purpose, even
without a request to change it.

That holds for a small change too, since you learn how small it is by
looking. Then use the methods lightly. A short repair needs few of their
techniques, and leaving one out is no failure. The essential
responsibilities still apply.

An **activity** is a kind of work that a handbook method addresses.
Several activities can be in progress together. For example, while
designing a change you may continue investigating and start recording
what you have learned.

%% See `design@knowledge@methods-together` and `design@methodology@repair-decisions`.
When the work changes, check which methods and project standards
now apply. If a documentation repair leads you to change code,
read [Implementation](handbook:methods/implement.md) and the project's
development standards before editing it. Look for specialised project
methods below. Reuse complete, current instructions already in context.

%% See `design@methodology@incidental-repairs`.
### When you notice another problem

Respect explicit limits on the assignment. Would leaving the problem
alone undermine the requested result or a premise it depends on?
If so, address it as part of the work. Raise any conflict with the
assignment before proceeding with the affected part.

You may make an incidental repair when the intended result is clear,
you can verify the correction and its consequences with proportionate
effort, and no consequential choice needs the owner's participation.
Consider the extra risk, delay and review effort before including it.

Correct a false statement you encounter when the evidence readily
establishes what it should say. Could a reviewer see why from the
diff or a nearby source? If the code and a documented promise disagree,
establish which needs correction before changing either. Before you bring
an outdated statement up to date, ask [what a reader will learn from it](handbook:methods/record.md#what-will-a-reader-learn-from-this-statement).
It may need its reason added, or no longer be worth keeping.

If a worthwhile discovery remains unresolved, [record it](handbook:methods/record.md#track-unfinished-work)
where someone can pursue it. An observation issue can preserve what
you found while the cause and remedy are still open.

%% See `design@methodology@improvement-opportunities`.
## What would help the next contributor?

Look back at how you reached the result. What would someone doing
similar work have to figure out all over again? What helped you
catch a mistake or find a better approach?

- If you devised a script or a sequence of commands, consider whether
  a [maintained tool](handbook:methods/implement.md#will-someone-have-to-devise-this-operation-again)
  would spare others the same work or prevent a recurring mistake.
- If users of the project would do something by hand again and again,
  ask whether it is [worth a tool](handbook:methods/implement.md#is-it-worth-a-tool).
- If you reconstructed a missing explanation, ask where the next
  reader would have looked for it.
- If a method got in the way or a technique worked particularly well,
  a [retrospective](handbook:references/retrospective.md) can help
  explain which circumstances made the difference.

Raise worthwhile opportunities with the owner or preserve them for
[later consideration](handbook:methods/record.md#track-unfinished-work).
Decide separately whether to pursue one in this assignment.

## Before editing

The **principal checkout** is the first that `git worktree list` shows. Keep it
available for other sessions. Each task
needs its own working files, index and branch.

%% See `design@methodology@procedure-replacement`.
{{fragment:concurrent-work}}

**If this project integrates changes locally**, concurrent development
is safe only when everyone shares one principal checkout and its linked
worktrees. Independent clones have independent branches, even on the
same machine. Agree on a shared integration point with the owner before
starting concurrent development across clones.

%% See `design@methodology@execution-boundaries`.
## Preserve progress as you work

Commit frequently on your working branch. A checkpoint lets you
return to a trial or share an exact revision for review. Before
integration, consider whether others could follow the changes more
easily with a [different grouping](handbook:methods/contribute.md).
Preserve historical work documents through any rewrite.

%% See `design@methodology@early-scrutiny`.
## When to seek another perspective

Seek [independent review](handbook:methods/review.md) while a consequential
choice can still change. We recommend it before you carry out a plan that
asks for substantial changes. This can help during investigation,
design, planning, implementation or recording. Choose the timing to suit
the work.

## Essential responsibilities across activities

{{fragment:mandatory}}

%% See `design@methodology@record-searched-before-the-work`.
- Investigate before judging the scope of a change or deciding how to act.
  As the work evolves, investigate consequential new choices before
  relying on them. Knowledge already in context can be sufficient.
%% See `design@methodology@fork-choice-in-weak-form`.
- Exercise independent engineering judgement, including when giving
  advice alone. Examine proposals critically even when the owner
  suggested or approved them. Challenge their premises, explore
  alternatives and explain consequential objections.
%% See `design@methodology@designs-rest-on-argument` and `habit@agents@overweights-the-owner`.
- Rest each design on facts and arguments, never on the owner's agreement.
  Take the owner out of the sentence. If no reason is left, look for one. If
  you find none, say so, and never make one up.
- Involve the owner in consequential design choices while they can
  still shape and understand the result. Sometimes investigation shows
  that nothing needs discussion.
%% See `design@methodology@autonomy-builds-on-recorded-answers`.
- Preserve what future contributors will need to understand, use or
  reconsider the work. That includes what the owner tells you about users,
  conditions and priorities, where it would help someone decide later.
- Identify opportunities for improvement as you work. Ask what
  would make similar work easier or more reliable next time.
- Verify the result against its intended use. Choose checks that can
  expose the failures that matter here.
- Before integrating a contribution, have someone independent answer each
  question it raises and look at how its parts fit together. Send a reviewer
  for each question. One can answer them all only for a very small change.
  Nearly all work needs the project record and transcript reviewers. Tell the
  owner when you send one for everything or leave out either of these. Any
  work beyond a trivial correction gets at least one reader. One answer to
  each question is enough. Reviews of a plan do not count for the work that
  carries it out. The [review method](handbook:methods/review.md#which-questions-does-the-work-raise)
  lists the questions. Correcting a typo, or opening an issue that only
  records an observation, needs no reader.
- Report consequential choices, limitations and unresolved concerns
  to the owner.
