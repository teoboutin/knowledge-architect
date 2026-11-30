# A slip caught before the merge is no finding of a retrospective, and a one-line answer naming its instruction replaces the standing question on the primer

## Status and audience

This spec plans the work of one branch, named after it. That branch changes:

- the installed retrospective skill, its source and its installed copy;
- the agent-skills design home, `register@agent-skills@design`, and its `rejected` home;
- this repository's own intake skill, `skill@klarch-retrospective-intake`;
- issue entries of agent-skills: one opened, one deleted, two rewritten, two given an instance, four
  re-pointed, and the generated index;
- the agent-skills changelog, and the root CHANGELOG.md generated from it.

Besides its steps, the branch carries two commits of their own on issue entries: a sentence of the
touched-head issue that was false on main, and an instance of
`issue@agent-skills@texts-send-the-owner-more-than-the-closed-list` on the owner's request.

It leaves when its work lands, in a commit of its own after the review before the merge. Where it
and a design home disagree on a point that "What is already decided" does not list as reversed or
rewritten, the design home wins. Every name it uses is defined in it or exists in the tree. Where
the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what waits.

It is written for a session that did not see the discussion. The discussion is one session, which
begins at the owner's message "I want to discuss something about the retrospective skill.". Its
rounds, each named by the opening words of the owner's message:

1. "I want to discuss something about the retrospective skill."
2. "primer-question-removed agreed, and I agree it is not enough by itself."
3. "claim-check-measure: I agree on dropping the after-count."
4. "For slip-is-no-finding, S2 is more in line with what I expected."
5. "agreed on the table and the plan, proceed with that.", the owner's word on the checkpoint
   table before the spec's first commit.
6. "Q1 shape B looks like the correct middle ground here.", after the plan review.
7. "For Q2 coming to you: having 2 separate rules there seems like an inconsistency of the
   workflow."
8. "D1 accepted, and agreed to add to the existing issue"

A task notification between rounds 3 and 4, the return of the record search, is no message of the
owner and no round. The session's checkpoint table in its reply to round 4 names round 5 for the
owner's pick of S2 and rounds 1 and 5 for
`thread@slips-are-no-findings@primer-question-removed`; the pick and the head split were given in
round 4, and the agreement to remove the question in round 2, as the items of this spec cite them.
Q1 and Q2 name the two questions of the session's messages after the plan review, which rounds 6
and 7 answer.

The threads and the arguments are in [deliberation](deliberation.md); the generated lines of the
discussion's two record searches in [the discussion's search](search/discussion-1.txt); the
transcript in [the transcript](transcripts/1.txt). The committed transcript ends at round 5: the
session extracts it again after the checkpoint that follows the reopening of
`thread@slips-are-no-findings@slip-is-no-finding`, and until then the items' attributions are the
record of rounds 6 to 8.

## How the work is done

Per `skill@knowledge-architect-planning@working-a-slice`, "The work of a spec". Every edit of
installed text follows `path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent", read
whole before the first edit. The edit of `skill@klarch-retrospective-intake` follows
`skill@knowledge-architect-agent-configuration`, read whole. No step changes Rust source.

## Names

Line numbers are those of the tree at main `38c93f34`; a step that edits a file moves them.

- **the retrospective skill**: `path@agent-skills@content/skills/retrospective/SKILL.md`, the
  source of `skill@knowledge-architect-retrospective`.
- **the primer question**: the standing question of the retrospective skill, lines 96-97: "Did this
  session, or one of its subagents, act as if a rule of the primer were absent? For each: the rule,
  who acted, and what they did."
- **the caught-slips question**: the standing question that replaces it, "Decided design",
  #slip-is-no-finding.
- **the read-back**: the retrospective skill's sentence at line 57, "Then read back over the
  session: the instructions that were followed, where they were followed with difficulty, where
  they were not followed, and what the owner corrected.", followed by the defect kinds of
  `path@agent-skills@fragments/retrospective-defect-kinds.md`, whose kind **wrong** reads "when
  following it produced a defect or a correction".
- **the transcript-reviewer paragraph**: the retrospective skill's paragraph from line 150, "A
  ruling of the owner recorded a little relaxed, or firmer than its hedges, …", which says such a
  ruling caught by the transcript reviewer before the merge is no finding, a goal that rules out
  what the owner has not ruled out knowingly is one, and "A misstated ruling that changed what was
  built, or reached the main branch, is one."
- **the backticks question**: the standing question of lines 99-104, which says "One written bare
  is also a finding on the project, in the project's file."
- **the mechanical-task question**: the standing question of lines 105-108, which says "Each is also
  a finding on the checker, in the workflow's file."
- **slip**: a failure to follow an instruction that exists and is clear, which the review of the
  session's own work, a check run on it, or the session itself caught before the merge. The word is
  that of `design@agent-skills@slip-is-no-firing`, which says it of a tripwire's clause.
- **the slip rule**: the paragraph `thread@slips-are-no-findings@slip-is-no-finding` adds to the
  retrospective skill, "Decided design" below.
- **the yielding clause**: the slip rule's sentences that leave a case to another text: the
  paragraph on a misstated ruling of the owner, and a standing question that names a case "also a
  finding".
- **the lapse rule**: the paragraph "A lapse is not repaired by adding text" of
  `path@agent-skills@fragments/admission-evidence.md`, which
  `skill@knowledge-architect-agent-configuration@admission-standard` delivers: "Where the lapse
  recurs at one point of delivery, because the instruction is read at one moment and needed at
  another, the fix moves where it is delivered, and the recurrence is its evidence."
- **the tripwire standard**: the four conditions, the paragraph "A slip is no firing" and the
  paragraph "A doubt keeps the cause, briefly" of
  `skill@knowledge-architect-decision-recording@ruled-tripwires`, which the planning skill also
  delivers.
- **S1, S2, shape A, shape B, shape C**: the shapes of
  `thread@slips-are-no-findings@slip-is-no-finding`. S1: a caught slip stays a finding where the
  session names its cause in the text. S2: a caught slip is no finding, with no cause exception.
  Shape A: S2 with a reading of `goal@the-workflow-improves-through-real-use` the owner would rule,
  under which a caught slip shows nothing wrong. Shape B: S2 for findings, and the caught-slips
  question in place of the primer question. Shape C: S2, with that goal amended.
- **the tally**: the decision of `thread@slips-are-no-findings@caught-slips-tally`; **the tally
  issue**: the issue of agent-skills step 3 opens, `caught-slips-are-tallied-by-instruction`.
- **the claim-check issue**:
  `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`.
- **the chained-command issue**:
  `issue@agent-skills@a-command-chained-after-a-failing-check-recurs`.
- **the attribution-slips issue**:
  `issue@agent-skills@attribution-slips-are-not-counted-against-the-regime-of-committed-transcripts`.
- **the touched-head issue**:
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`.
- **the touched-head definition issue**:
  `issue@agent-skills@a-touched-head-is-defined-by-the-harvest-and-not-by-the-plan-s-steps`.
- **an after-count**: a closing condition or a trigger that counts lapses, or slips, reported in
  the retrospective files of a later batch or release, to compare with an earlier count.
- **the watch head**: `design@agent-skills@premortem-as-watch-points`, in
  `path@agent-skills@docs/design/retrospective.md`, lines 35-91.
- **the lint clause**: the watch head's "a lint the setup ships counts as such a rule: the session
  chose that over leaving lints out of the question, which no goal ranks, and the owner approved
  it".
- **H0 to H10**: the pieces of the watch head's cut, "Decided design", #primer-question-removed;
  **H2'**: H2 as step 2 rewrites it, the head of the caught-slips question.
- **the auditor**: `agent@knowledge-architect-design-record-auditor`.

## What the work is

What exists today, each read at main `38c93f34`:

- The retrospective skill, section "What it examines", asks the primer question among its 12
  standing questions. Its answers are the main source of the lapses the intake reads. Over the
  workflow files of the owner's archived and pending retrospectives, 87 files answer it, 86 of them
  open their answer with at least one lapse, the other with "none found" before a near-miss and a
  slip, and none reports the primer missing from a context. The files are outside the tree. The
  count, taken on 2026-11-30 at 13:35 UTC over 92 workflow files, read-only, from the directory that
  holds `archives/` and `pending/`:

  ```sh
  python3 -I -c '
  import re,sys
  q=re.compile(r"^\s*([-*]|#+)\s.*(primer.*absent|absent.*primer)",re.I)
  a=n=m=0
  for f in sys.argv[1:]:
    L=open(f).read().split("\n")
    for i,l in enumerate(L):
      if q.search(l):
        b=[l]
        for x in L[i+1:]:
          if re.match(r"^([-*] |#)",x): break
          b.append(x)
        t=" ".join(" ".join(b).split()); a+=1
        h=re.split(r"absent\S*\s*(\?\*\*|\*\*:?|\?)",t,maxsplit=1,flags=re.I)[-1].lstrip(" :*")
        n+=bool(re.match(r"(none|no\b|nothing)",h,re.I))
        m+=bool(re.search(r"primer (was )?(not loaded|missing|absent from)|without the primer|not in (its|the) context",t,re.I))
        break
  print(a,n,m)' archives/*-workflow.md pending/*-workflow.md
  ```

  It prints the files that answer, those whose answer opens with "none", "no" or "nothing", and
  those whose answer reports the primer missing: `87 1 0`. An answer is a bullet or a heading that
  names the primer and "absent", in any wording the question took, read to the next bullet or
  heading.
- The watch head states, among the decisions the standing questions watch, "the primer's delivery by
  an import line in `design@check@primer-import-line`", and has three sentences on the primer
  question: it "asks about behaviour, on the owner's direction that it ask a session directly what
  it observed of the behaviour, with no edit of the subagent briefs", and four received
  retrospectives answered that it "could not be observed, or was assumed". The question took its
  present form in the commit "The primer bounds a word of the owner by its premise, and the
  retrospective asks what the primer's absence looked like". The head is one paragraph covering 10
  of the 12 standing questions; the review-cost question has
  `design@agent-skills@review-cost-counts` and the tool question
  `design@agent-skills@tool-report-moment`. It bundles one decision per watched decision, the lint
  clause, and statements shared by every question;
  `cargo klarch show design@agent-skills@premortem-as-watch-points` lists 13 citing sites.
- The read-back and the kind **wrong** let a session report a lapse as a finding with an id. The
  standing questions take no id: "they are answers, not findings" (line 82).
- The transcript-reviewer paragraph, the backticks question and the mechanical-task question each
  name a case that is a finding, though a review or a check of the session's own work may have
  caught it.
- The claim-check issue and the chained-command issue each end their "What would close it" with an
  after-count: "Then the retrospectives of a release show whether the count falls." and "Then the
  retrospectives that follow show whether the count falls.". The claim-check issue's evidence was
  counted from the answers to the primer question; the chained-command issue's also comes from
  project-file findings and from a session's transcript.
- The attribution-slips issue, kind `deferred`, has a baseline of at least 24 slips in 13 of 23
  workflow files, "each caught before the merge", and owes at its trigger the same kinds, counted
  per workflow file, compared with the baseline; its trigger reopens
  `design@agent-skills@attribution-replaces-quotation` if the misattribution kinds rose.
  `rejected@agent-skills@owner-words-verbatim-in-plan-items` keeps its doubt on that count: "this is
  the candidate if the count rises".
- `skill@klarch-retrospective-intake@received-analysis` gives every standing answer a section of
  its own with its `Default` and `Outcome` lines, and adds the review-cost counts of an answer to
  `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`, one line per branch with the
  file's stem, in the commit that writes the analysis.

Outside the work:

- the answers of the other standing questions: the slip rule reaches findings only, and the owner
  did not take up the session's question of round 1 on whether those answers also mostly return
  slips (`argument@slips-are-no-findings@arg-7`);
- the delivery decisions the claim-check issue and the chained-command issue wait for: their
  discussion, under `skill@knowledge-architect-design`, stays open;
- a change to the rule on touched heads: the touched-head issue stays open, its discussion not held
  here, on the owner's word of round 4; and a change to the definition of a touched head: the
  touched-head definition issue stays open, as at its third instance;
- the outcome table of the auditor dispatched by the planning skill:
  `issue@agent-skills@texts-send-the-owner-more-than-the-closed-list` holds it, on the owner's
  request of round 7, in a commit of its own on this branch.

## What is already decided

Rests on, not argued again: `goal@the-workflow-improves-through-real-use`,
`goal@only-needed-instructions`, `goal@agents-work-without-drift`,
`design@agent-skills@slip-is-no-firing` (the model of the slip rule),
`design@agent-skills@admission-rules-home` (the home of the lapse rule's fragment),
`design@agent-skills@ruling-read-by-its-direction` and
`design@agent-skills@misstated-ruling-rated-by-what-it-changes` (respected by the yielding clause),
`design@agent-skills@review-cost-counts` (the model of the tally's rows),
`design@check@primer-import-line` (unchanged; no question watches it any longer),
`rejected@agent-skills@head-rules-in-decision-recording` and
`rejected@check@session-start-hook-primer` (each records the doubt that another provider or harness
may not load the primer), `design@agent-skills@existing-heads-on-touch`,
`design@agent-skills@one-decision-per-head`, `design@agent-skills@pre-harvest-conformance`,
`design@agent-skills@shipped-text-line-comments`, `design@agent-skills@shared-text-fragment`,
`design@knowledge-architect@workflow-findings-stay-here`,
`design@knowledge-architect@changelog-entries`, `design@knowledge-architect@versioning-policy`,
`design@knowledge-architect@entry-owning-component`.

Reversed or rewritten by the steps, with every text the change repairs and the step that judges or
updates it. The texts are those `cargo klarch show` lists for each entry, and those a grep returns
of "rule of the primer were absent", "primer question", "count falls" and
"attribution-slips-are-not" over the docs directory of every crate, docs/ at the root and the
source of the installed text, run at `38c93f34`:

| entry | texts it repairs | step |
| --- | --- | --- |
| the watch head: split by the cut of "Decided design", one decision per head, a relocation that adds and removes no decision, with the repairs of its ground the cut names | the 13 citing sites `cargo klarch show` lists, each re-pointed to the head that carries what it cites, as the cut says: the retrospective skill's `%%` comments at lines 109, 119 and 130; `path@agent-skills@docs/design/components.md` line 53, `path@agent-skills@docs/design/development.md` line 45, `path@agent-skills@docs/design/dispatching.md` lines 80 and 163, `path@agent-skills@docs/design/retrospective.md` lines 157 and 234; the issues `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` line 46, `issue@agent-skills@a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see` line 34, `issue@agent-skills@audit-axes-beyond-the-design-record` line 93 and `issue@agent-skills@patching-an-installed-skill` line 65. None of them names the primer question; each was read at `38c93f34`. Two cite the set of questions or a sentence the cut keeps whole: the audit-axes issue line 93 keeps H0, and retrospective.md line 234 takes H4 | 1 |
| the same: the decision to ask the primer question leaves | H2, which step 1 writes, rewritten into H2'; the primer question, lines 96-97 of the retrospective skill, replaced by the caught-slips question; the grep's other hits, retrospective.md lines 38 and 85, are the watch head itself | 2 |
| the claim-check issue: its after-count dropped | its "What would close it", last sentence. Its six citing sites cite it for its mechanism, not its count, and need no change: the development skill's `%%` comment at line 46, `path@agent-skills@docs/design/project-configuration.md` line 427, the chained-command issue lines 91 and 95, `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment` line 48, `register@agent-skills@rejected` line 198 | 4 |
| the chained-command issue: its after-count dropped | its "What would close it", last sentence. Its one citing site, the claim-check issue line 122, cites it for its mechanism | 4 |
| the attribution-slips issue: closed | the entry deleted; its citing sites: `rejected@agent-skills@owner-words-verbatim-in-plan-items`, rewritten in the same step, and this spec's four, README.md "Names" and "What is already decided" and deliberation.md's arguments 13 and 18, written as the bare slug in the same step; the generated index of the issue register. Its trigger's watch of `design@agent-skills@attribution-replaces-quotation` leaves with it, as "Decided design", #claim-check-measure, says | 4 |
| `rejected@agent-skills@owner-words-verbatim-in-plan-items`: the condition its doubt is reopened on | its last sentence, which cites the attribution-slips issue and "this is the candidate if the count rises". Its other citing sites, `path@agent-skills@docs/design/owner-and-intent.md` line 306 and `path@agent-skills@docs/design/plan-documents.md` lines 334 and 553, cite it as the rival that lost, and need no change; its fourth, the attribution-slips issue line 54, leaves with that issue | 4 |

Touched by the harvest without reversing or rewriting their decisions, from the same search and from
a grep of "filter lapses" over every design home:
`design@agent-skills@intake-takes-the-project-file`, whose sentence on its nearest rival, a triage
that "would filter lapses", the harvest rewrites, as "Decided design", #slip-is-no-finding, says.
The design audit dispatches the auditor over it, per
`skill@knowledge-architect-planning@cutting-steps-and-slices`, and a draft that finds it
non-conformant gets a conforming step before the harvest. The watch head is no touched head: steps 1
and 2 rewrite it, and the heads they create are each judged alone by the auditor briefed to check,
before each step's commit. The drafter's verdict on the watch head was taken at the plan review, on
the spec's first commit: it fails one decision per head, a misleading title, an approval and a pick
of the owner named as ground, two goals cited with no constraint, and a count with no pointer to
where it is taken; the cut of "Decided design" answers each.

Entries of the record searches whose outcome changed something, as the session's replies to the
searches and to the plan review state them:

- `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`,
  `trigger-met`: removing the primer question's member touches the watch head, which bundles
  decisions older than the branch. Step 1 splits it, and the issue stays open with this branch
  added as an instance, on the owner's word of round 4
  (`thread@slips-are-no-findings@primer-question-removed`).
- `issue@agent-skills@a-touched-head-is-defined-by-the-harvest-and-not-by-the-plan-s-steps`,
  `touches`: its re-entry point, "the planning of the next plan document whose steps write into
  existing heads", is met, since steps 1 and 2 write into the watch head. The entry stays open, its
  discussion not held here, as at its third instance; step 1 adds this branch as an instance.
- `design@agent-skills@premortem-as-watch-points`, `conflicts`, in both searches: rewritten, as the
  table above says (`thread@slips-are-no-findings@primer-question-removed`), and its H2 rewritten
  into H2', the watch on the delivery of installed instructions
  (`thread@slips-are-no-findings@slip-is-no-finding`).
- `design@agent-skills@ruling-read-by-its-direction` and
  `design@agent-skills@misstated-ruling-rated-by-what-it-changes`, `conflicts`: the slip rule as
  first drafted would refuse findings the heads keep, a goal worded stricter than the ruling, a
  misstated ruling that changed what was built, and a major one caught before the merge. The
  yielding clause leaves every misstated ruling of the owner to the transcript-reviewer paragraph,
  which exempts only a minor one caught before the merge
  (`thread@slips-are-no-findings@slip-is-no-finding`).
- `design@agent-skills@intake-takes-the-project-file`, met at the plan review, which the first
  search did not return and the second graded `constrains`: its rival "would filter lapses", which
  S2 did. Shape B keeps the recurrence of caught slips reaching this repository, and the harvest
  rewrites the sentence (`thread@slips-are-no-findings@slip-is-no-finding`).
- `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`, `touches`: the
  backticks question says a pointer written bare is also a finding on the project, which the slip
  rule as first drafted would contradict for a pointer caught before the merge; the yielding clause
  keeps it, and the mechanical-task question's "Each is also a finding on the checker" with it. In
  the second search, `touches`: a tally row names a section of an older version that may be renamed
  since; the tally names it by its reference where this tree holds the section, and in words
  otherwise (`thread@slips-are-no-findings@caught-slips-tally`).
- `issue@agent-skills@attribution-slips-are-not-counted-against-the-regime-of-committed-transcripts`,
  `worsens` in both searches, and `rejected@agent-skills@owner-words-verbatim-in-plan-items`,
  `constrains` with a question for the owner: the issue is a live case of an after-count, which
  defeats the owner's premise of round 3, and the slip rule stops the slips it counts from being
  reported as findings; the tally's rows carry the instruction alone, not the kinds the count
  compares. The issue closes and the rejected entry's doubt gets a new condition
  (`thread@slips-are-no-findings@claim-check-measure`).
- `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
  and `issue@agent-skills@a-command-chained-after-a-failing-check-recurs`, `touches`: their
  after-counts are dropped (`thread@slips-are-no-findings@claim-check-measure`); in the second
  search, `touches`: each records the delivery of an instruction, so the tally's rows on that
  instruction are added to it as instances (`thread@slips-are-no-findings@caught-slips-tally`).
- Five issues collect instances of an act that reviews catch before the merge, `touches` in the
  first search, and in the second for the first two below:
  `issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`,
  `issue@agent-skills@a-member-recorded-directly-lies-beyond-its-head-s-argument`,
  `issue@agent-skills@the-closing-audit-of-a-move-reaches-no-planning-text`,
  `issue@agent-skills@a-light-verdict-s-demand-can-be-left-unanswered` and
  `issue@agent-skills@patching-an-installed-skill`. Under shape B a caught instance reaches the
  intake as a line of the caught-slips answer, and the tally adds the rows of an instruction such an
  issue collects to it as instances, as the intake's paragraph of "Decided design" says; the
  closing-audit issue's closure reads the caught-slips answer of the session that lands the move's
  work, or its tally row. No text of the five changes
  (`thread@slips-are-no-findings@caught-slips-tally`). The same holds for
  `issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes`, `touches` in the
  second search, which records the delivery of the instructions on a discussion's course.
- `issue@agent-skills@the-repairs-the-re-review-rule-exempts-held-every-record-defect-of-one-review`,
  `worsens`: answered with no change. The defect it waits for, a record defect carried by a repair
  the re-review rule exempts, comes from following that rule, the kind **wrong**: no instruction was
  left unfollowed, so it is no slip, and it stays a finding whether it is found after the merge or
  by a later round before it.
- `design@agent-skills@record-searched-before-the-work`: a searcher of the first search wrote that
  it holds a before-and-after comparison of thaum's reviews, against the owner's premise of round 3.
  The session dropped the claim as unsupported; the code-claims reviewer quoted the head's text,
  "the reviews of the two slices audited after it found no entry missed", and the session told the
  owner after the plan review: a second, qualitative, case against that premise
  (`thread@slips-are-no-findings@claim-check-measure`).
- `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment`,
  `touches` in the second search: a `design` issue the tally opens needs a re-entry point whose
  occasion includes the delivery decision. The intake opens it under
  `skill@knowledge-architect-issue-tracking`, whose trigger test it applies; no text is added.
- `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`, `touches` in the second search:
  the tally is a second series kept the same way, and leaves this one as it is.
- The changelog heads, `design@knowledge-architect@changelog-entries`,
  `design@knowledge-architect@versioning-policy` and
  `design@knowledge-architect@entry-owning-component`, `constrains`: one entry in the agent-skills
  crate's `Next release`, category Workflow, class patch; the issue rewrites and the intake skill of
  this repository need none (step 5).

The other verdicts: [the discussion's search](search/discussion-1.txt).

## Criteria

### What real use shows unclear, missing or wrong still reaches this repository `##real-use-findings-reach-upstream`

Binding, from `goal@the-workflow-improves-through-real-use`. Met by
`thread@slips-are-no-findings@slip-is-no-finding` in shape B and by
`thread@slips-are-no-findings@caught-slips-tally`: every finding of those kinds stays one, a slip
that reached the main branch stays one, and a caught slip that recurs at one instruction, the
evidence the lapse rule reads, reaches an issue of this repository through the tally.

### No standing question that no decision needs `##no-unneeded-standing-question`

Binding, from `goal@only-needed-instructions`. Met by
`thread@slips-are-no-findings@primer-question-removed`: the primer question, whose watched decision
needs no watch, is replaced by the caught-slips question, which the tally needs. Net count of
instructions: installed text +1, the slip rule, the question replaced; this repository's intake
skill +1, the tally.

### The volume each intake reads goes down `##intake-volume-falls`

Weighed, the owner's aim of round 1. Met by `thread@slips-are-no-findings@slip-is-no-finding` in
shape B: a caught slip is no finding, and its one line takes no analysis, subject to premortem
cause 1.

### The claim-check issue and the chained-command issue keep a closing condition they can reach `##issues-keep-a-reachable-closure`

Binding, from the two open issues, whose after-counts the removal of the primer question and the
slip rule take away. Met by `thread@slips-are-no-findings@claim-check-measure`.

### A text that names a case as a finding keeps it one `##named-findings-stay-findings`

Binding, from `design@agent-skills@ruling-read-by-its-direction`,
`design@agent-skills@misstated-ruling-rated-by-what-it-changes`, the backticks question and the
mechanical-task question. Met by the yielding clause of
`thread@slips-are-no-findings@slip-is-no-finding`.

## New names, in one place

No name in code. The text names, each slug free by `cargo klarch id` when this spec was repaired
after its plan review:

```
the slip rule                    crates/agent-skills/content/skills/retrospective/SKILL.md, "What it examines", step 2
the caught-slips question        the same file, its standing questions, step 2
H1 to H10 but H3, H5, H7         crates/agent-skills/docs/design/retrospective.md, step 1, slugs in the cut
H2', slug caught-slips-named-by-instruction
                                 crates/agent-skills/docs/design/retrospective.md, step 2, in place of H2
the tally issue, id caught-slips-are-tallied-by-instruction
                                 crates/agent-skills/docs/open-issues/, step 3
the tally's paragraph            .claude/skills/klarch-retrospective-intake/SKILL.md, "The analysis of a received file", step 3
the slip rule's head, slug caught-slip-is-no-finding
                                 crates/agent-skills/docs/design/retrospective.md, harvest
the head of absence, slug no-lapse-count-awaited
                                 crates/agent-skills/docs/design/retrospective.md, harvest
rejected entries, slugs caught-slip-kept-as-finding-by-its-cause (S1), caught-slips-left-uncounted
  (shape A), primer-delivery-watched-by-a-question (the primer question)
                                 crates/agent-skills/docs/rejected.md, harvest, where the tests admit each
```

A slug the harvest writes is a default the entry tests and
`skill@knowledge-architect-decision-recording@head-shape` may change; the harvest's commit names
the change.

## Decided design

### #primer-question-removed

The primer question is deleted from the retrospective skill, and the caught-slips question of
`thread@slips-are-no-findings@slip-is-no-finding` takes its place among the standing questions. In
the watch head, as step 1 leaves it split, the decision to ask the primer question leaves with H2,
which step 2 rewrites into H2'.

The watch head is split in a step of its own before the harvest, under
`design@agent-skills@existing-heads-on-touch`, by the cut below, every citing site re-pointed. The
cut is the auditor's draft at the plan review, on the spec's first commit, with its default for
H3, H5 and H7, which the owner took in round 6. Every sentence of the watch head is in exactly one
piece, H0 to H10, but for the changes each piece owes by the rules on heads: H0's title narrowed;
the constraint each cited goal gives, stated beside it; the weak form of the two choices the head
attributed to the owner, H2's and the lint clause's, with no invented cost; the count of "half the
searchers of one search" replaced by the issue that records it,
`issue@query@a-searcher-fills-its-report-by-a-script-of-its-own`; and one citation of H0 in each
question's piece, which carries H0's shared argument. H0 keeps the
slug and the statements every question shares, so a site that cites the set keeps citing H0. H3, H5
and H7 pass no entry test, since the retrospective skill alone states each, so each becomes a `%%`
comment beside its question, where `primer@design-heads` puts the reason of a decision stated by
one text: such an edit writes no new argument and changes no word of the owner, which
`skill@knowledge-architect-planning@cutting-steps-and-slices` makes the step's work. H2 is written
at step 1 as drafted, and step 2 rewrites it: it is judged alone by the auditor at each step.

Each piece, in the order it takes in `path@agent-skills@docs/design/retrospective.md`, in place of
the watch head:

H0, the slug kept and the title narrowed, so that a session acting on the title adds no question
without an argument of its own; the drafted title and body said "a head of its own", which the
`%%` comments of H3 and H5 would make false, so they name the comment beside the head:

```markdown
### A retrospective watches, by a standing question argued on its own, a decision or a goal whose failure only real use shows `##premortem-as-watch-points`

Real use is the test of the workflow, per `goal@the-workflow-improves-through-real-use`, which asks
that what real use shows unclear, missing or wrong in the workflow reach knowledge-architect and
change it. Each standing question of the retrospective watches a decision or a goal whose failure
would be seen in real sessions before any check could see it, and the argument of the question,
in a head of its own or in a comment beside the question in the skill's source, names what it
watches. Each is answered from the session's side: its own transcript, the
briefs it sent and the reports it received, and a subagent's transcript where an answer needs it.
The skill never states how many questions there are, so adding one changes no count.
```

H1; re-pointed to it: `issue@agent-skills@patching-an-installed-skill` line 65:

```markdown
### A retrospective asks whether the session needed to change an installed skill or agent `##retrospective-asks-about-installed-edits`

Every retrospective asks whether the session needed to change an installed skill or agent. The
question watches `design@agent-skills@overlay-by-separate-skills`, whose failure would be seen in
real sessions before any check could see it, per `design@agent-skills@premortem-as-watch-points`.
```

H2, written at step 1 and rewritten at step 2; no citing site:

```markdown
### A retrospective asks whether the session or one of its subagents acted as if a rule of the primer were absent, as the session observed it `##retrospective-asks-about-primer-lapses`

Every retrospective asks whether the session or one of its subagents acted as if a rule of the
primer were absent. The question watches the primer's delivery by an import line in
`design@check@primer-import-line`, whose failure would be seen in real sessions before any check
could see it, per `design@agent-skills@premortem-as-watch-points`. Asking what the session observed
of the behaviour, over making the delivery observable by naming the primer's path in the review
skill's brief, which changes every brief, which no goal ranks: the owner's ranking. A session sees
a subagent's brief and its report, not its context, unless it reads the subagent's transcript, which
`klarch transcript show --subagents` prints: asked whether the primer reached the subagents, four
received retrospectives answered that it could not be observed, or was assumed, as the issue closed
in commit 0a3c1a6 lists, read with
`git show 0a3c1a6^:crates/agent-skills/docs/open-issues/the-primer-question-cannot-be-answered-for-subagents.md`.
```

H4; re-pointed to it: retrospective.md line 234, in
`design@agent-skills@installed-fix-goes-upstream`, and
`issue@agent-skills@a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see` line 34:

```markdown
### A retrospective asks whether the session wrote a reference or a path without backticks because no checked form expresses it `##retrospective-asks-about-pointers-without-backticks`

Every retrospective asks whether the session needed to write a reference or a path without
backticks because no checked form expresses it. The question watches
`design@agent-skills@plain-text-is-no-repair`, whose failure would be seen in real sessions before
any check could see it, per `design@agent-skills@premortem-as-watch-points`. It is the one channel
by which a checked form missing from the checker, met in a consumer project, reaches this
repository, since the consumer's own entry for it is not citable here.
```

H6; re-pointed to it: the retrospective skill's `%%` comment at line 109, components.md line 53,
development.md line 45 and retrospective.md line 157:

```markdown
### A retrospective asks whether an installed rule about code or about a split proved too hard or too strict, or was followed against the work's interest `##retrospective-asks-about-rules-on-code-and-splits`

Every retrospective asks whether an installed rule or guideline about code or tests, or about
splitting the project into Components, its code into modules or a design home into subjects, proved
too hard or too strict, or was followed against the work's interest. The question watches
`goal@the-workflow-leads-to-better-code`, which aims what the workflow says about code and tests at
code of better quality, and `goal@projects-are-split-into-modular-units`, which makes one purpose
per unit a direction and fixes no rule of splitting, per
`design@agent-skills@premortem-as-watch-points`: the default shape, the default criteria, the module
guidelines and the subject standard that serve them are learned from use, per
`design@agent-skills@default-code-shape`, `design@agent-skills@component-criteria-are-guidelines`,
`design@agent-skills@module-split-guidelines` and `design@agent-skills@subject-split-standard`.
```

H8, one decision, since both questions watch one head, one from each direction of its failure, and
leave together if it is reversed; re-pointed to it: dispatching.md line 80, and the first two
questions of the retrospective skill's `%%` comment at line 119:

```markdown
### A retrospective watches the division of work with agents from both sides: work the session carried that an agent could have, and an agent that came back unfinished or with a report the session could not act on `##retrospective-watches-the-division-of-work`

Every retrospective asks whether the session carried work an agent could have carried, and whether
a dispatched agent came back unfinished or with a report the session could not act on without
redoing the work. The two questions watch `design@agent-skills@work-divided-by-judgement`, whose
failure would be seen in real sessions before any check could see it, per
`design@agent-skills@premortem-as-watch-points`; the second also brings the evidence
`issue@agent-skills@dispatched-agents-write-their-report-as-they-work` waits for.
```

H9; re-pointed to it: dispatching.md line 163, and the third question of the `%%` comment at line
119:

```markdown
### A retrospective asks whether a returned conclusion proved wrong after its independent verification, or was verified again where no skill asked `##retrospective-asks-about-verified-conclusions`

Every retrospective asks whether a returned conclusion proved wrong after its independent
verification, or was verified again where no skill asked. The question watches
`design@agent-skills@at-least-one-independent-verification`, whose failure would be seen in real
sessions before any check could see it, per `design@agent-skills@premortem-as-watch-points`.
```

H10; re-pointed to it: the retrospective skill's `%%` comment at line 130, and
`issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` line 46:

```markdown
### A retrospective asks whether a review, the owner or a later step found an entry bearing on the work that the record search had not returned, and why the search missed it `##retrospective-asks-about-missed-entries`

Every retrospective asks whether a review, the owner or a later step found a register entry bearing
on the work that the record search had not returned. The question watches the record search,
`design@agent-skills@record-searched-before-the-work` with the bound of
`design@query@worklist-bound-is-40000-words`, whose recall no measurement stands behind, under
`goal@records-reach-their-reader`, which asks that a recorded item reach the work it bears on, per
`design@agent-skills@premortem-as-watch-points`. In a consuming project a missed entry is caught by
that project's review and stays there, so the question is the one channel by which a miss reaches
this repository; its three causes tell a searcher's judgement from an entry or a part of the work
that came after the search, the last of which
`issue@agent-skills@a-record-search-misses-what-is-added-after-it` records instances of.
```

The `%%` comments of the retrospective skill, each a `%%` line above its question:

- H3, beside "Did this session miss something a project skill adds to an installed skill?", line
  98, which has no comment now:

  ```text
  %% The question watches `design@agent-skills@no-routing-table`, whose failure only real use shows, per
  %% `design@agent-skills@premortem-as-watch-points`.
  ```

- H5, beside the mechanical-task question, line 105, which has no comment now:

  ```text
  %% The question watches `goal@tasks-a-tool-does-better-are-the-tool-s`, per
  %% `design@agent-skills@premortem-as-watch-points`. It is asked of every session, since every
  %% session follows the workflow's procedures, where the question that lost in
  %% `rejected@agent-skills@retrospective-asks-for-unrecognised-lines` met a command most sessions never
  %% run; its evidence is the owner's report that each design session wrote a loop to check a slug free
  %% before `klarch id` existed, and `issue@query@a-searcher-fills-its-report-by-a-script-of-its-own`.
  ```

- H7, in place of the comment at lines 109-112, which it re-points to H6 and whose lint clause it
  gives the session's ranking, as the commit that gave the head that clause recorded the session's
  choice; `<H6>` stands for H6's slug:

  ```text
  %% The question is `design@agent-skills@<H6>`. A lint
  %% the setup ships counts as an installed rule about code: counting it over leaving lints out of the
  %% question, which no goal ranks, is the session's ranking.
  ```

- the comment at lines 119-122 names H8 for the first two questions and H9 for the third, and
  keeps its sentence on a subagent's transcript.

A `%%` line must not be indented in the source: the indentation above is this list's.

This branch is added as an instance to the touched-head issue, which stays open, and to the
touched-head definition issue, which stays open.

Argument: the decision the question watched no longer needs watching. Since the question took its
present form, its answers name the rules of the primer they report, which shows the primer was
delivered, and none reports a primer missing from a context: 87 files answer it, and none does, by
the count of "What the work is"; a session without the primer would fail where the owner sees it,
with no references and no registers (`argument@slips-are-no-findings@arg-2`,
`argument@slips-are-no-findings@arg-4`). Its answers return lapses: 86 of the 87 open with one.

Nearest rival: keeping the question. Defeated by the count of its answers: none reports a missing
primer. The other rival, the question rewritten back to "Was the primer present?", is defeated by
the issue closed earlier, which found that form could not be answered for subagents, as the watch
head records.

The rival for the split, opening the touched-head issue's discussion first, would widen this
work's scope: the owner took the split, the session's default, in round 4. The rival for H3, H5 and
H7, keeping each as a head, costs three heads that fail every entry test; the owner took the
default in round 6, a choice the session found was the step's own to make
(`argument@slips-are-no-findings@arg-23`).

### #slip-is-no-finding

Shape B. The retrospective skill's section "What it examines" gains this paragraph, after the
paragraph on a needless item, which ends "not as a needless item.", and before the paragraph "**Each
finding is named by a letter and a number**", outside the defect-kinds fragment:

> **A slip is no finding.** A slip is a failure to follow an instruction that exists and is clear,
> which the review of the session's own work, a check run on it, or the session itself caught
> before the merge; it is named under the standing question on caught slips below, and nowhere
> else. A slip that reached the main branch is a finding. A ruling of the owner recorded misstated
> is judged by the paragraph on such a ruling below, not by this rule, and a case that a standing
> question below names also a finding stays one.

Its `%%` comment, above it, `<H2'>` standing for H2''s slug:

```text
%% The model is `design@agent-skills@slip-is-no-firing`: a caught slip is the review or the check
%% working, so a finding on it costs each intake a reading and changes no text. The one evidence a
%% caught slip brings, its recurrence at one point of delivery, reaches this repository through the
%% standing question on caught slips, per `design@agent-skills@<H2'>`.
```

The primer question, lines 96-97, is replaced in place by the caught-slips question, with a `%%`
line above it, "%% The question is `design@agent-skills@<H2'>`.":

> - Which installed instructions did a review, a check or the session itself catch this session not
>   following? One line each: the skill and section, or the primer section. Nothing else.

H2 is rewritten at step 2 into H2', in its place, with this text:

```markdown
### A retrospective names, one line each, the installed instructions a review, a check or the session itself caught it not following `##caught-slips-named-by-instruction`

Every retrospective asks which installed instructions a review, a check or the session itself
caught the session not following, one line each naming the skill and its section, or the primer's
section, and nothing else. The question watches the delivery of the installed instructions, per
`design@agent-skills@premortem-as-watch-points`. `goal@the-workflow-improves-through-real-use` asks
that what real use shows wrong in the workflow reach knowledge-architect and change it, and the
lapse rule of `skill@knowledge-architect-agent-configuration@admission-standard` makes the
recurrence of a lapse at one point of delivery the evidence that an instruction is delivered at the
wrong moment. A caught slip is no finding, per the slip rule of
`skill@knowledge-architect-retrospective@what-it-examines`, so this answer is the channel by which
its recurrence reaches this repository, whose intake counts the lines per instruction. It carries
the instruction alone, which is what the lapse rule reads, so an intake gives its lines no analysis.
The nearest rival, the slip rule with no such answer, would filter the recurrence out in the
consuming project, against that goal.
```

Conditions:

- the slip rule reaches findings only: the answers of the standing questions stay as they are, and
  the standing question on a missed entry keeps its channel, per the watch head's H10;
- a slip includes one the session itself caught before the merge;
- no cause exception: a slip caught before the merge is no finding, whatever cause in the text the
  session names;
- the yielding clause: every misstated ruling of the owner is judged by the transcript-reviewer
  paragraph, which exempts a minor one caught before the merge and keeps as findings a goal that
  rules out what the owner did not and a misstated ruling that changed what was built or reached the
  main branch; a major misstatement caught before the merge, which that paragraph does not exempt,
  stays a finding, per `design@agent-skills@misstated-ruling-rated-by-what-it-changes`; the cases
  the backticks question and the mechanical-task question name "also a finding" stay findings;
- the transcript-reviewer paragraph stays as it is, not absorbed into the slip rule;
- the caught-slips answer is an answer, not a finding, and takes no id;
- the rule is in the retrospective skill, not in
  `path@agent-skills@fragments/retrospective-defect-kinds.md`, which the intake also hosts;
- at the harvest, the sentence of `design@agent-skills@intake-takes-the-project-file` on its rival,
  "The nearest rival, a triage of the workflow file in the project before it is sent, would filter
  lapses and could check none of that history.", is rewritten so that its cost no longer reads as a
  property the retrospective lacks: the rival would judge in the consuming project findings whose
  checks need this repository's history; the retrospective's own filter, a slip caught before the
  merge named in one line, needs no history, and keeps the recurrence reaching this repository.

The net count of instructions with `thread@slips-are-no-findings@primer-question-removed`: in the
installed text, one added, the slip rule, and one question replaced by another; in this repository's
intake skill, one added, the tally of `thread@slips-are-no-findings@caught-slips-tally`.

Argument: watching lapses through findings reports only those a review caught, at a volume each
intake pays for (`argument@slips-are-no-findings@arg-1`). The intake already rules a lapse "no
change", and the one lapse that justifies a change of text is a recurrence at one point of delivery
(`argument@slips-are-no-findings@arg-6`). Removing the primer question alone would probably let the
lapses move into the read-back's findings, a prediction the session did not measure
(`argument@slips-are-no-findings@arg-5`), and the owner agreed in round 2 that removal alone is not
enough. A caught slip brings one thing the record uses, its recurrence at one instruction, which
`goal@the-workflow-improves-through-real-use` and the lapse rule need to reach this repository
(`argument@slips-are-no-findings@arg-20`); the caught-slips answer carries exactly that, one line
per slip and no analysis. In round 6 the owner ruled shape B, the correct middle ground in the
owner's words, which still collects some data on the subject without creating excessive follow-up
work (`argument@slips-are-no-findings@arg-22`).

No reading of the goal is taken: shape B meets it as worded, every caught slip reaching this
repository as a line. The reading the spec first took, that a slip of a clear instruction caught
before the merge shows nothing unclear, missing or wrong, was defeated at the plan review by the
lapse rule's "the recurrence is its evidence" and by the argument of
`design@agent-skills@intake-takes-the-project-file`, "would filter lapses".

Nearest rival: shape A, S2 with no answer and a reading of the goal the owner would rule. Defeated:
without a ruled reading it fails `goal@the-workflow-improves-through-real-use` as worded, since a
recurring caught slip would no longer reach this repository; and the owner ruled B in round 6. Shape
C, S2 with the goal amended, needs the owner's amendment of a goal, and the owner ruled B.

S1, the shape the session drafted in round 1, which kept a caught slip as a finding where the
session names its cause in the text, "an instruction read at one moment and needed at another":
defeated by the fact that the cause exception admits nearly every lapse of a rule of the primer,
since the primer is always read at the start; the largest family, the claim check, is reported in
21 of the 23 workflow files of one intake, as the claim-check issue counts
(`argument@slips-are-no-findings@arg-14`). B over S1: the owner ranked the volume each intake reads
above the cause a finding would name for each caught slip, which no goal ranks, in round 4 against
S1 and in round 6 for B (`argument@slips-are-no-findings@arg-17`,
`argument@slips-are-no-findings@arg-22`).

### #claim-check-measure

Three after-counts are dropped:

- the claim-check issue's "What would close it" ends with the delivery decision: the discussion
  picks a delivery at the commit, or rules that none is worth its cost, with no later count;
- the chained-command issue's the same: the discussion picks a delivery at the commit and at the
  push, or rules that none is worth its cost, with no later count;
- the attribution-slips issue closes, since its count can no longer be taken: a caught slip is no
  finding, and its line carries the instruction, not the kinds the count compares;
- `rejected@agent-skills@owner-words-verbatim-in-plan-items` keeps its doubt, and its last sentence
  reopens it on a misstated ruling of the owner that reaches the main branch or changes what was
  built, the cases the transcript-reviewer paragraph keeps as findings.

After the closure, the evidence of a failed delivery arrives as the slip rule and the tally admit
it: a slip that reached the main branch, as a finding; a caught slip, as a line the tally counts.

What the closure takes from `design@agent-skills@attribution-replaces-quotation`: the trigger of
the attribution-slips issue reopened that head if the misattribution kinds rose against the
baseline, and that comparison is lost. What still watches the head: the transcript reviewer reads
every attribution against the owner's words before the merge; a misstated ruling that reaches the
main branch or changes what was built is a finding, which reaches the intake; and lines that name
the attribution rules of `primer@design-heads`, where they recur, move from the tally to an issue
on that section's delivery.

Argument: the after-counts counted lapses in the answers to the primer question, and the slip rule
stops a caught lapse from being reported as a finding, so none of them can be taken
(`argument@slips-are-no-findings@arg-9`). The owner argued in round 3 that such counts are too hard
to put in place and that, in the owner's opinion, the volume of consumers would never give
statistically meaningful data (`argument@slips-are-no-findings@arg-11`). The owner's other premise,
that the project never worked by such methods, is false twice: the attribution-slips issue is a
live case, as the record search found (`argument@slips-are-no-findings@arg-13`), and
`design@agent-skills@record-searched-before-the-work` holds a qualitative before-and-after
comparison of thaum's reviews, as the plan review found (`argument@slips-are-no-findings@arg-21`).
The session told the owner both. The ruling stands on the volume argument, which neither fact
touches. The extension to the attribution-slips issue rests on the session's reading of the owner's
argument of round 4, that slips caught before the merge are not worth watching, which is what that
issue's baseline counts (`argument@slips-are-no-findings@arg-18`); the owner approved the
checkpoint table that stated that reading in round 5. The tally is no after-count: it reads whether
an instruction's slips recur, never whether a count falls.

Nearest rival: (b), an after-count from the repair commits of
`design@agent-skills@review-cost-counts`. Defeated by the fact that it counts every kind of repair,
not false claims, so a fall in it could not be attributed to a new delivery
(`argument@slips-are-no-findings@arg-10`).

### #caught-slips-tally

`skill@klarch-retrospective-intake@received-analysis` gains this paragraph, after its paragraph on
a standing answer and the review-cost counts:

> **The answer on caught slips keeps its section, with one `Default` and one `Outcome` line for all
> its lines, and no analysis per line.** Each line, verified against its file, is added as a row of
> the tally issue, with the file's stem, in the commit that writes the analysis; it names the
> instruction by its reference where this tree holds that section, and in words otherwise. Where an
> issue already records the delivery of that instruction, or collects instances of the act it
> governs, the row goes to that issue as an instance instead. An instruction whose rows in the tally
> come from sessions of two branches or more recurs, per the lapse rule of
> `skill@knowledge-architect-agent-configuration@admission-standard`: the intake opens an issue of
> kind `design` on its delivery, and moves its rows there as instances, in the same commit.

The tally issue, `caught-slips-are-tallied-by-instruction` in agent-skills, kind `deferred`, its
title "The slips that reviews, checks and sessions catch before the merge are tallied by
instruction until one recurs":

- What: the rows, one per line of a caught-slips answer, each with the instruction and the file's
  stem, grouped by instruction; how a row arrives and leaves, as the intake's paragraph says; no row
  at its opening.
- Why it matters: until an instruction recurs, its rows are the only record of its caught slips,
  the evidence `goal@the-workflow-improves-through-real-use` and the lapse rule need, watched by
  H2'.
- Trigger: the decision on a proposal to remove or reword the caught-slips question, or to change
  when an instruction counts as recurring; the discussion that decides it reads the rows, and the
  entry closes with the question, or is rewritten with the rule.

Argument for the tally: shape B keeps a caught slip's one evidence, its recurrence, only if
something counts the lines per instruction. The intake already keeps such a series, the review-cost
counts, one line per branch with the file's stem in the commit that writes the analysis, so the
tally adds a second series by the same move. "Recurs" takes its plainest reading in the lapse rule,
sessions of two branches or more, so no threshold is invented. An issue that already records the
instruction's delivery, or collects instances of the act it governs, is the one home of that
evidence, per `primer@where-knowledge-goes`, so a row goes there rather than opening a second issue
on the same act. The rows are verified against their files before the intake acts on them, per
`design@agent-skills@at-least-one-independent-verification`.

Argument for the tally issue's kind: `deferred`, like
`issue@agent-skills@the-review-cost-counts-are-not-compared-yet`, the series it is modelled on: it
holds evidence until a named occasion. Its trigger names the change whose own work decides what the
series is for, which passes `skill@knowledge-architect-issue-tracking@trigger-test`. A `design`
entry needs a suspected mechanism, which an instruction has only once it recurs, when the intake
opens one for it; a `todo` names missing work, which the tally is not.

Nearest rival: a design issue opened on the first caught slip of each instruction. Defeated by the
lapse rule, under which one lapse is no evidence: the intake would open entries that only a
recurrence can justify.

## Mapping tables

None: the work maps no existing thing onto a new one.

## Losing alternatives

- **Keeping the primer question**, under `thread@slips-are-no-findings@primer-question-removed`:
  lost on the count of its answers, none of 87 reporting a missing primer.
- **The primer question rewritten back to "Was the primer present?"**, under
  `thread@slips-are-no-findings@primer-question-removed`: lost on the closed issue that found it
  could not be answered for subagents.
- **Opening the touched-head issue's discussion before this work**, under
  `thread@slips-are-no-findings@primer-question-removed`: lost on the owner's word of round 4, the
  split taken as a step of this work.
- **H3, H5 and H7 kept as heads**, under `thread@slips-are-no-findings@primer-question-removed`:
  lost on the entry tests, which none passes, and the owner took the `%%` comments in round 6.
- **Removing the primer question alone, with no slip rule**, under
  `thread@slips-are-no-findings@slip-is-no-finding`: lost on the read-back and the kind **wrong**,
  through which the same lapses would probably reach the intake as findings; the owner agreed in
  round 2 that removal alone is not enough.
- **S1, a caught slip kept as a finding where the session names its cause in the text**, under
  `thread@slips-are-no-findings@slip-is-no-finding`: lost on the fact that the cause admits nearly
  every lapse of a rule of the primer, and on the owner's rulings of rounds 4 and 6.
- **S2 alone, and shape A**, under `thread@slips-are-no-findings@slip-is-no-finding`: lost on
  `goal@the-workflow-improves-through-real-use` and the lapse rule, and on the owner's ruling of B
  in round 6.
- **Shape C, the goal amended**, under `thread@slips-are-no-findings@slip-is-no-finding`: lost on
  the owner's ruling of B in round 6.
- **The slip rule absorbing the transcript-reviewer paragraph**, under
  `thread@slips-are-no-findings@slip-is-no-finding`: lost on the fact that the paragraph admits
  findings a caught slip would not be, a goal that rules out what the owner did not and a misstated
  ruling that changed what was built, so the merge would drop or restate them
  (`argument@slips-are-no-findings@arg-12`).
- **The slip rule applied to the standing answers**, under
  `thread@slips-are-no-findings@slip-is-no-finding`: lost on the missed entry question, the one
  channel by which a consumer's missed entry reaches this repository, which such a rule would cut
  (`argument@slips-are-no-findings@arg-26`).
- **(b), an after-count from the repair commits**, under
  `thread@slips-are-no-findings@claim-check-measure`: lost on its counting every kind of repair.
- **Keeping the claim-check issue's evidence channel through the cause exception**, the session's
  candidate 2 of round 1, under `thread@slips-are-no-findings@claim-check-measure`: lost with S1;
  the tally keeps that channel.
- **Keeping the attribution-slips count, by exempting slips against the attribution rules from the
  slip rule**, a reading a searcher put to the session, under
  `thread@slips-are-no-findings@claim-check-measure`: lost on the owner's argument of round 4 that
  caught slips are not worth watching, and on the volume argument of round 3.
- **A design issue opened on the first caught slip of an instruction**, under
  `thread@slips-are-no-findings@caught-slips-tally`: lost on the lapse rule, under which one lapse
  is no evidence.

## Readings

None: the work reads no external specification.

## Premortem

From the session's reply to round 4, its causes 1 to 4, and from this repair, cause 5; the design
assumed shipped and failed:

| cause | thread | verdict |
| --- | --- | --- |
| 1. Sessions keep reporting caught slips as W findings through the read-back or the kind **wrong**, so the volume does not fall | `thread@slips-are-no-findings@slip-is-no-finding` | named as a cause for the harvest to judge by the tripwire standard: it may meet all four conditions, since the intake rules such a finding "no change" and no procedure of the reporting session reads its retrospective |
| 2. A new instruction delivered at the wrong moment no longer reaches this repository, since its slips are caught and not reported | `thread@slips-are-no-findings@slip-is-no-finding` | fired at the plan review (`argument@slips-are-no-findings@arg-20`), and the thread reopened: shape B, with `thread@slips-are-no-findings@caught-slips-tally`, keeps the recurrence reaching this repository |
| 3. Another harness does not load the primer, and with the question gone nobody notices | `thread@slips-are-no-findings@primer-question-removed` | named as a cause for the harvest to judge; `rejected@agent-skills@head-rules-in-decision-recording` and `rejected@check@session-start-hook-primer` already record the doubt about other providers and harnesses |
| 4. Removing the question leaves the heads disagreeing with the skill on the standing questions | `thread@slips-are-no-findings@primer-question-removed` | a claim of step 2 |
| 5. Sessions name one instruction in different words, so its rows never meet and no recurrence shows | `thread@slips-are-no-findings@caught-slips-tally` | named as a cause for the harvest to judge |

## Acceptance criteria

None: no check of this work meets conditions 1, 3 and 4 of the tripwire standard; each failure
above is a cause for the harvest or a claim of a step.

## Implementation sequence

Each step that creates, renames or deletes an entry this spec names converts the spec's own spans
in the same commit: a reference to an entry it deletes becomes the bare slug, and the bare slug of
an entry it creates becomes the reference, per `primer@where-knowledge-goes`.

1. **The watch head split.** Builds: the watch head replaced by H0, H1, H2, H4, H6, H8, H9 and H10,
   as the cut of "Decided design", #primer-question-removed, writes them, under
   `design@agent-skills@existing-heads-on-touch`, read with
   `skill@knowledge-architect-decision-recording@head-shape` whole; the `%%` comments of H3, H5 and
   H7, and the comment at lines 119-122 re-pointed, in the retrospective skill; every other citing
   site of the table of "What is already decided", row 1, re-pointed as the cut says; then
   `cargo klarch install-agent-skills`; a paragraph added to the instances of the touched-head
   issue and one to those of the touched-head definition issue, each naming this branch in words,
   the head it split, the decisions the head bundled and the sites re-pointed. Claims: every
   sentence of the watch head as it stands at `38c93f34` is in exactly one piece or comment, and
   the pieces add only the three additions "Decided design" names, checked by reading the old text
   against the new, sentence by sentence; every site `cargo klarch show` listed names a head that
   carries what the site cites, each read; each head the step creates or retitles, H0 to H10 but H3,
   H5 and H7, passes the rules on heads, judged alone by the auditor briefed to check, its brief
   naming the text of each head as the step writes it, before the step's commit; `cargo klarch
   check` passes, the installed copies equal to the shipped text. Fails alone on: a citing site
   that names a head not carrying what it cites.
2. **The retrospective skill.** Builds: the primer question replaced by the caught-slips question,
   with its `%%` line; the slip rule, with its `%%` comment, where "Decided design",
   #slip-is-no-finding, places it; H2 rewritten into H2', its slug renamed, as that section gives
   it, `<H2'>` in the two `%%` lines written as its reference; `cargo klarch install-agent-skills`.
   Claims: no text of `path@agent-skills@content/`, of `path@agent-skills@fragments/` or of the
   installed copies under `.claude`, the worktrees excluded, still holds "rule of the primer were
   absent", a search matched across a line break; each of the skill's 12 standing questions is
   argued by one head or one `%%` comment, read in both: the installed-file question by H1, the
   caught-slips question by H2', the project-skill question by H3's comment, the backticks question
   by H4, the mechanical-task question by H5's comment, the question on rules about code and splits
   by H6, the two questions on dispatch by H8, the question on a returned conclusion by H9, the
   question on a missed entry by H10, the review-cost question by
   `design@agent-skills@review-cost-counts` and the tool question by
   `design@agent-skills@tool-report-moment` (premortem cause 4); the slip rule's text and the
   question's are the text of "Decided design"; H2' passes the rules on heads, judged alone by the
   auditor briefed to check before the step's commit; `cargo klarch check` passes, the installed
   copies equal to the shipped text. Fails alone on: a head that still names the primer question,
   or a standing question that no head and no comment argues.
3. **This repository's intake.** Builds: the tally issue opened, with the shape "Decided design",
   #caught-slips-tally, gives it, under `skill@knowledge-architect-issue-tracking`; the paragraph of
   that section added to `skill@klarch-retrospective-intake@received-analysis`, under
   `skill@knowledge-architect-agent-configuration`, "the tally issue" written as its reference;
   `cargo klarch check --fix`, which writes the issue index. Claims: the paragraph's text is the
   text of "Decided design"; the tally issue passes `cargo klarch check` and names the trigger
   "Decided design" gives. Fails alone on: an answer line of a received file the intake cannot
   place, by reading the paragraph against one received workflow file's answers.
4. **The record.** Builds: the two issues' "What would close it" rewritten without the after-count,
   as "Decided design", #claim-check-measure, gives them; the attribution-slips issue deleted, its
   reason in the commit message, as `skill@knowledge-architect-issue-tracking` says of a closing;
   the last sentence of `rejected@agent-skills@owner-words-verbatim-in-plan-items` rewritten to its
   new condition; this spec's four references to the attribution-slips issue written as its bare
   slug; `cargo klarch check --fix`, which writes the issue index. Claims: no text of the tree
   cites the attribution-slips issue, and this spec names it by its bare slug, `cargo klarch check`
   reporting none dangling; a search for "count falls" over the issue registers returns nothing.
   Fails alone on: a closing condition that still counts lapses.
5. **The changelog and the harvest.** Builds: one entry in the `Next release` section of
   `path@agent-skills@CHANGELOG.md`, category Workflow, class patch, written after reading
   `design@knowledge-architect@changelog-entries`,
   `design@knowledge-architect@entry-owning-component` and
   `design@knowledge-architect@versioning-policy` whole: the primer question replaced by the
   caught-slips question, and a slip caught before the merge no finding of a retrospective; then
   `cargo klarch index`; the harvest of the table "Harvest". Claims: `cargo klarch check` passes;
   each harvest row is done or named in the commit with the test it fails. Fails alone on: the
   review before the merge, on its decision-record axis.

Then the review before the merge, and the deletion of this spec in a commit of its own, which
repairs every citation of the spec outside it.

## Order rationale

- 1 before 2: the step that rewrites a head writes into heads that already conform, per
  `design@agent-skills@pre-harvest-conformance`.
- 2 before 3: the intake's paragraph reads the answer step 2 ships, and the tally issue cites H2'.
- 3 before 4: the attribution-slips count can no longer be taken once the slip rule and the tally
  stand, which is the reason step 4 closes the issue.
- 4 before 5: the changelog entry and the harvest record what steps 2 to 4 built.

## Defaults awaiting the owner

- **D1**, on `thread@slips-are-no-findings@caught-slips-tally`: the tally, as "Decided design",
  #caught-slips-tally, gives it. Ruled: the owner accepted it in round 8.

Each default the discussion put to the owner before the plan review was ruled in it:

- the split of the watch head in a step before the harvest, the touched-head issue kept open, ruled
  by the owner in round 4;
- the closure of the attribution-slips issue and the new condition of
  `rejected@agent-skills@owner-words-verbatim-in-plan-items`, put to the owner in the reply to the
  search, then held in the checkpoint table on the session's reading of the owner's argument of
  round 4, which the owner approved in round 5;
- the session's default S1, against which the owner picked S2 in round 4, on a premise the plan
  review defeated; the owner then ruled shape B in round 6, Q1 of the session's message after the
  plan review;
- H3, H5 and H7 as `%%` comments, Q2 of that message, whose default the owner took in round 6.

## Harvest

| thread | home |
| --- | --- |
| `thread@slips-are-no-findings@primer-question-removed` | the retrospective skill, at steps 1 and 2; in `register@agent-skills@design`, the heads step 1 writes and H2' at step 2; in `register@agent-skills@rejected`, the primer question as `primer-delivery-watched-by-a-question`, by test 3 of a losing alternative, refuted by a measurement, the count of "What the work is", cited by H2'; the rival "Was the primer present?" judged by the tests for a losing alternative, its evidence the closed issue's four received retrospectives |
| `thread@slips-are-no-findings@slip-is-no-finding` | the slip rule, its `%%` comment and the caught-slips question, at step 2; a head in `path@agent-skills@docs/design/retrospective.md`, `caught-slip-is-no-finding`, by entry test 2, since `design@agent-skills@misstated-ruling-rated-by-what-it-changes` and the transcript-reviewer paragraph state a case of its reason and H2' restates it; the head cites `rejected` entries for S1, `caught-slip-kept-as-finding-by-its-cause`, carrying B over S1 in the weak form, and for shape A, `caught-slips-left-uncounted`, each by the tests for a losing alternative; the absorption of the transcript-reviewer paragraph judged by the same tests; the slip rule's `%%` comment re-pointed to the head; the sentence of `design@agent-skills@intake-takes-the-project-file` on its rival rewritten, as "Decided design" says |
| `thread@slips-are-no-findings@claim-check-measure` | the two issues, the closed issue and the `rejected` entry, at step 4; a head of absence in `path@agent-skills@docs/design/retrospective.md`, `no-lapse-count-awaited`, "no issue and no `rejected` entry waits on a later count of lapses reported in retrospectives", by entry test 2 at none, a policy no text states once the after-counts leave, with the owner's argument of round 3 attributed as the owner's report and (b) judged by the tests for a losing alternative |
| `thread@slips-are-no-findings@caught-slips-tally` | the paragraph of `skill@klarch-retrospective-intake` and the tally issue, at step 3; whether the decision earns a head in `register@knowledge-architect@design`, by the entry tests, H2' and the intake's paragraph each stating that the intake counts the lines per instruction |
| the premortem | causes 1, 3 and 5 judged by the tripwire standard, each written as a tripwire or named in the harvest's commit with the condition it fails; causes 2 and 4 as their verdicts say |

## Later consequences

- The discussion of the claim-check issue and of the chained-command issue, when its re-entry point
  is met, closes them on a delivery decision alone; a delivery that fails shows as a slip that
  reached the main branch, reported as a finding, or as rows of the tally on that instruction.
- An instruction whose caught slips recur across two branches gets an issue of kind `design` on its
  delivery, which the intake opens from the tally.
- The touched-head issue and the touched-head definition issue keep their open discussions, with
  one more instance each.
- `issue@agent-skills@texts-send-the-owner-more-than-the-closed-list` holds the auditor's outcome
  table when the planning skill dispatches it, for the work that brings those texts into line.
