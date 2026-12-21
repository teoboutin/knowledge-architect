## Before changing the project

%% See `design@methodology@recognise-design-work` for the trigger.
%% Keep repairs explicit. A reviewer can identify a defect without settling the design of its remedy.
Read the investigation, design and recording methods below before any
change, including documentation edits and repairs during review. Use
them also when asked whether an existing design fits its purpose, even
without a request to change it.

An **activity** is a kind of work that a handbook method addresses.
Several activities can be in progress together. For example, while
designing a change you may continue investigating and start recording
what you have learned.

%% See `design@knowledge@methods-together` and `design@methodology@repair-decisions`.
When the work changes, check which methods and project standards
now apply. For example, while correcting a page of documentation,
you might find a defect in the project's generator. Before editing
that code, read [Implementation](handbook:methods/implement.md)
and the project's development standards.
Look for specialised project methods in the list below. Reuse
complete, current instructions already in context.

## Before editing

Keep the principal checkout available for other sessions. Each task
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

%% See `design@methodology@review-axes`.
## When to seek another perspective

Consider [independent review](handbook:methods/review.md) while a
consequential choice can still change. This can help during investigation,
design, planning, implementation or recording. Choose the timing to suit
the work. One reading can cover several choices.

## Essential responsibilities across activities

%% See `design@methodology@record-searched-before-the-work`.
- Investigate before judging the scope of a change or deciding how to act.
  As the work evolves, investigate consequential new choices before
  relying on them. Knowledge already in context can be sufficient.
- Involve the owner in consequential design choices while they can
  still shape and understand the result. Sometimes investigation shows
  that nothing needs discussion.
- Preserve what future contributors will need to understand, use or
  reconsider the work.
- Verify the result against its intended use. Choose checks that can
  expose the failures that matter here.
- Before integrating each contribution, ensure independent review covers
  the result, including important interactions between parts examined
  separately.
- Report consequential choices, limitations and unresolved concerns
  to the owner.
