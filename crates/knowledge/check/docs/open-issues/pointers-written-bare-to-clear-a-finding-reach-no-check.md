---
kind: question
---
# Should a check look for pointers written as plain text to clear a finding?

A writer meets a finding on a pointer, recognises no form that fits and removes the backticks. The finding goes away. The
pointer then dangles unseen when its target moves, against `goal@documentation-stays-consistent`. `design@knowledge@plain-text-is-no-repair` refuses
this as a repair. Record tells the author so, and the reviewer of the record looks for it. We know of ten instances up to December 2026, when every session read such a rule, so a rule alone does not prevent it.

`design@check@a-citation-without-backticks-is-reported` reports a complete citation without backticks. On 25 December 2026 these still passed.

- A bare path, such as docs/nowhere/file.md.
- A malformed citation. A goal written with an anchor is reported in backticks and passes without them.
- The bare name of something that does not exist yet, such as a skill still to be written.
- A plain `#<slug>`, which is `issue@check@a-hash-slug-for-a-work-heading-is-unchecked`.

## Where writers did it

A checked form or an admitted spelling existed, and the writer did not find it.

- A report turned its citations of removed designs into plain text. This one would be reported now.
- A commit message in Thaum named a directory that its plan would create. The finding offered `path@elsewhere@<path>` only for a path outside the
  tree. It now offers it for any other path the tree does not hold.
- A spec and several commit messages named a skill that the work would create.
- A plan showed a refused form of the goals citation at ten places, as an example of what it refused. Words would have done.
- A plan named design subjects that were still to be written by a plain `#<slug>`. The citation of the plan's own heading would have reached the decision.

No checked form existed.

- A path at the root of every adopting project, such as docs/retrospective-reports/, named from text that we ship. `path@*@<path>` names each
  component's own copy, and an anchored path names this repository's directory.
- A file whose deletion a condition waits for. In Thaum about 60 warnings held until such a file was gone, and named it by a bare path. An upgrade moved
  twelve of these files into directories. The condition then seemed to be met, `check` passed, and a reviewer found it.
- A goal that was drafted and not committed, named in a commit message. Each checked form failed in one of the two trees that a message was then judged against. Now
  `commits` over a branch accepts the citation if a later commit of the branch brings the goal. If none does, there is still no form.

## What to decide

Keep the rule as it is, or add a check. Candidates:

- Report a path or a name outside backticks. Count the false findings first, over this tree and Thaum's.
  `design@check@unanchored-path-first-segment-here` tells what such a count found for paths in backticks.
- Report a bare token of a known kind that the backticked form would refuse, with the same repair.
- Say in the repair of a citation that names nothing what to do inside somebody's exact words, which is to take only the backticks away. An author could otherwise change the quotation. No such case is known since the checks on identifiers skip quotations.
- Reserve an anchor for the root of every adopting project. That changes `design@model@reserved-anchors` and
  `design@model@nothing-of-a-project-is-compiled-in`. `design@model@root-register-reference-has-no-anchor` has the cost of reserving a word.
