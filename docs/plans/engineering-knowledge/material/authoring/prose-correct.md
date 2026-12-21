# Independent review: authoring, prose reference, review handoff

Subject: live working tree of `engineering-knowledge`, compared with `0ee70abf6`.
Reviewer stance: an ordinary recipient first. I read the published text before
any design notes. Afterwards I checked the bundle sources, including their `%%`
comments. I read those only to confirm what an adopting project receives. I did
not read the design account, draft discussion or the implementation rationale.

## Coverage

Read in full:

- `AGENTS.md` diff, including the matching `bundle/introduction.md` diff.
- `.knowledge-architect/handbook/methods/author.md`, all of it, against the
  old text.
- `.knowledge-architect/handbook/references/prose.md`, all of it.
- `.knowledge-architect/handbook/methods/review.md`: the whole of
  "Give readers a clear starting point", in the context of the full file.

Checked as recipient context:

- The bundle versions of `author.md`, `review.md`, `prose.md` and
  `presentation.md` against the published copies. Apart from link schemes,
  `{{command}}` and the fragment expansion, they match. The `%%` lines do not
  reach recipients. The only local addition that the adopting edition lacks is
  "Project addition · standards" in `review.md`. Nothing in the reviewed
  passages depends on it.
- `references/handbook.md`, because it is where an extension author arrives
  from, and `methodology.toml` for the catalogue descriptions.

Not done: I reran no gates. I ran no generation check. I did not use any
managed worker.

Two routes followed:

- **Extension author.** An adopting project wants a local addition to
  `review` that requires a domain specialist for certain calculations. The
  route is AGENTS.md → `author` (from its catalogue description), then
  `references/handbook.md` for mechanics.
- **Reviewer of instructions.** The reviewer is either a direct reader, or a
  managed worker that receives a role and an assignment. The route is AGENTS.md
  → `author` ("reviewing agent instructions") → `review` → "Reviewing
  instructions for agents".

## Findings

### 1. "Identify the occasion" has no way to succeed in author.md, and the relocation check is gone (substantive)

Location: `author.md`, "Essential responsibilities" first bullet. Related:
"Which instructions belong together?", second paragraph.

The new method states five responsibilities. Three of them have a technique
section: obligation → "What must the reader do?", way to succeed → "How can the
reader reach the result?", presentation → "Which instructions belong
together?". The responsibility "Identify the occasion" ("Tell the intended
reader how to recognise when the instruction applies, early enough to act on
it") has no technique section. Two pieces of the old text taught this, and
both are gone from `author.md`:

- "Start where the need arises. Can they discover the instruction before
  making the choice?"
- "When moving an instruction, compare the two routes. For example, a worker
  may receive a brief without the method that dispatched it. A responsibility
  moved from the brief into that method can disappear for the person who needs
  to fulfil it."

The first now survives only in `review.md` ("Follow their route to the
instructions"), and is addressed to a reviewer. The second appears nowhere.
`review.md` keeps a narrower trace: "For a worker, check which instructions
actually reach its brief".

**Consequence when an author follows the method.** "Which instructions belong
together?" now tells the author to relocate: "Give each occasion a separate
place. Put the review directions in the review method and point to them from
here." The method that prescribes the move no longer warns about the failure
the move can cause. A pointer does nothing for a reader who never receives
the document that holds it.

The extension author on my route sees this. They are deciding whether the
specialist requirement goes in a `review` addition, in a role, or in the
assignment a coordinator writes. `author.md` gives them no way to check which
of these places the reviewing worker actually reads. The note in
`bundle/review.md` says "A worker may receive only the assignment and a role".
That fact matters here, but recipients never see it. The author has to
discover it independently or wait for a reviewer to catch it. The essential
responsibility then rests entirely on the review step.

A nearby legitimate reading: the author is expected to apply the
review-method questions to their own draft. Nothing says so, though.
`author.md` sends readers to `review.md` "to prepare or carry out a review",
not to check their own draft.

**Suggested direction.** This is not new material. It restores a technique
that was removed. Give "Identify the occasion" a short technique of its own in
`author.md`: name the reader's route, meaning catalogue description, index,
role, brief or addition. Ask whether that route reaches the text before the
decision is taken. Put the "compare the two routes when moving" warning next
to the advice to relocate.

### 2. The edge between prose.md and author.md routes instruction authors away from techniques their own responsibilities depend on (substantive)

Locations:

- The opening of `prose.md`: "For instructions that teach an agent how to
  work, see [authoring]".
- The close of `author.md`: "For ways to express conditions, arguments and
  uncertainty across project documents, see [working prose]".

Two techniques that `author.md`'s responsibilities need live only in
`prose.md`:

- **Scope of a condition.** "Keep the scope of a condition visible" covers the
  case where an "if" silently extends over a later obligation. `author.md`
  teaches placement ("Put a qualification beside the action it limits"). It
  never teaches scope, the question of how far a condition reaches. The
  example `prose.md` uses for scope is itself an agent instruction: "If a
  check fails, save the log and tell the owner what was verified." This is the
  core of the "Preserve the meaning in the presentation" responsibility.
- **Checking a shortened text.** "After shortening, try to recover the
  conditions, exceptions and reasons from the new text alone ... Keep a useful
  example even when the abstract rule takes fewer words." Rewriting
  instructions is exactly where examples, named distinctions and rationale get
  lost. Yet `author.md` has no such check, and its link to `prose.md` names
  only "conditions, arguments and uncertainty", not editing.

**Consequence.** An instruction author who reads `prose.md`'s first paragraph
learns that instructions belong to the other document. The reverse link in
`author.md` comes at the very end, after the form table, and it is framed as
being about "project documents". A reasonable author can conclude that
`prose.md` does not apply to them. They then miss both the condition-scope
check and the shortening check. Following the method could reproduce the very
defect it targets: a tightening pass that drops a governing condition or an
example.

**Uncertainty.** This is partly a matter of placement taste. One legitimate
design keeps general prose craft in one reference and links to it. In that
case, the defect is only the scope sentence in `prose.md` plus the narrow link
text in `author.md`. Making clear that instruction authors are also its
readers would be enough. The alternative is to move the condition-scope
example into `author.md`, where the responsibility lives. That is my
preference, not a requirement.

### 3. "What must the reader do?" no longer connects the test to the classification (moderate)

Location: `author.md`, first two paragraphs of "What must the reader do?" and
the table.

Old: "Keep a step essential when the action itself matters. If several
approaches work, teach how to choose among them." New: "If the action itself
matters, explain why. If several approaches work, describe how to choose among
them."

The new text no longer says what the test decides: whether to mark something
as an essential responsibility or to offer it as guidance. The table then
names the three kinds. A reader has to infer that the "would be lost" test
places an instruction in the first or second row.

The example paragraph has a similar gap. "For example, a second reader can
challenge an assumption ... Repeating the author's checks alone can miss the
same assumption." The old text ended with the conclusion that made this an
example: "Independent scrutiny matters. A particular dispatch command is one
way to obtain it." Now the paragraph gives a reason with no stated conclusion.
Only the next table shows what it was a reason for.

The extension author on my route therefore has to infer the decision rule
from the example. They probably will, because the specialist paragraph
helps. Still, this is the one place where the method teaches the central
distinction, and the old version was more explicit. Restoring one clause
would fix it, for example: "keep it as an essential responsibility and explain
why".

### 4. references/handbook.md still sends authors to author.md for reviewing (moderate, stale route)

Location: `references/handbook.md` (`bundle/authoring.md`), line 3. This file
is unchanged in the diff, but the change made it stale: "Use [authoring
guidance] when deciding what to teach, where readers need it and how to review
the result."

The review techniques now live in `review.md`. An extension author who
arrives from the handbook reference gets there in two hops, via the bullet in
`author.md`, so the route still works. The handbook reference is the most
likely entry point for addition authors, though, and its sentence now
misdescribes what they will find. Add `review` to that sentence, or drop
"how to review the result".

### 5. Two smaller ambiguities in review.md "Preparing the assignment" (minor)

- "For a worker, check which instructions actually reach its brief." The
  passage is about preparing a reviewer's assignment, so "a worker" can be
  read as the reviewer. It is meant as the intended reader of the instructions
  under review. Who performs the check is also left open: the preparer, or the
  reviewer as part of reading. Suggestion: "If the intended reader is a
  worker, include the brief it actually receives."
- The materials list gives the reviewer the authoring method and the reader's
  text. It does not give the "Examining a passage" questions. For a managed
  reviewer, those questions reach it only if it follows the link from
  `author.md` to `review.md` and finds the subsection. That subsection sits
  under a heading addressed to the person preparing the review. This is
  probably acceptable, since reviewers are meant to choose their own
  techniques. I mention it only because the bundle note itself warns that a
  worker may receive only an assignment and a role.

Not a defect: the general paragraph says to withhold the argument "from cold
readers". The subsection says to withhold the defence from every reviewer of
instructions until an initial assessment. I read that as a legitimate
specialisation. "Keep any rationale addressed to the recipient in the material
under review" is a good distinction and worth keeping.

### 6. Conflict responsibility bypasses the worker escalation path (minor)

Location: `author.md`, "Resolve conflicts with existing responsibilities. Surface
the conflict with the owner."

AGENTS.md says "Workers raise it with the main session." Suppose a worker
drafts a brief or an addition and reads only `author.md`. It could contact the
owner directly, or stop because it has no channel to the owner. A legitimate
reading is that "surface with the owner" includes going through the main
session. Adding "(workers through the main session)" would remove the doubt.

### 7. prose.md: two examples leave the reader to supply the connection (minor)

- "Introduce a term when it lets you distinguish cases that would otherwise
  sound alike. For instance, a checkout is ... A lease ... Releasing a lease
  can leave the checkout ... available". The example never names the two
  cases that sound alike: releasing a lease versus removing a checkout. It
  also does not connect to the failed-checkout table just above, even though
  that table's implementer row ("registered with Git" versus "left on disk")
  would serve. One clause naming the confusion would make the example work.
- "Each explanation suggests a different investigation." The list above it
  holds two observations and an open question, not "explanations". The
  explanations meant are ignored, not received, and done but unreported. A
  reader can work this out, but the referent is loose.

### 8. Presentation nits (minor)

- AGENTS.md line 43 (and `bundle/introduction.md` line 47) is not rewrapped:
  "Paid worker launches and irreversible actions need appropriate authority.
  Permission to run tools alone grants no authority". It is the only overlong
  line in the file. Agents read the raw markdown.
- The "Match the help to the task" example in `author.md` says "check which
  source the catalogue names". No handbook text defines "catalogue". The
  handbook reference calls it `methodology.toml`. An adopting project's author
  will guess, probably correctly.
- The two bullets in AGENTS.md ("Obtain independent review ...", "Report
  consequential choices ...") now look like a list, but no lead-in says what
  kind of instruction they are, even though the table just above defines the
  kinds. The ambiguity predates this change, and the bullets are an
  improvement. I mention it only because `author.md` now asks methods to group
  essential responsibilities under a heading.

## What works well (keep)

- The five essential responsibilities in `author.md` match the stated criteria.
  Each one is short and can be checked.
- The table contrasting essential responsibility, guidance and capability,
  together with the specialist paragraph ("A recommendation to find a
  specialist leaves the choice open"), is the clearest version of this
  distinction so far.
- In "How can the reader reach the result?", the line "The criterion can help
  someone reject a design while still leaving them unable to construct a better
  one" gives the rationale the reader needs. The "Match the help to the task"
  table gives concrete examples for each kind of work.
- `review.md`: "Independence comes from forming a judgement before hearing the
  author's case" states the reason. The "Examining a passage" questions apply
  well. I used them for this review.
- `prose.md`'s reader-question table and its observed-versus-concluded example
  are useful outside instruction writing too, which suits a general
  contributor reference.
- The AGENTS.md paragraph splits separate independent concerns without
  changing their meaning.

## Distinguishing preference from gap

Real gaps:

- Finding 1 (lost technique and lost warning).
- Finding 2, at least the scope sentence and the link text.
- Finding 4 (stale route).

Probably worth fixing: 3, 5 (first point) and 6. My preference only: moving
the condition-scope example into `author.md` (in finding 2), finding 7 and
finding 8.
