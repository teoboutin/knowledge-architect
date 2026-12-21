# Independent review: exposition guidance in `methods/record.md`

Branch `engineering-knowledge`, uncommitted working tree compared with
`cc62c95df`. Reviewed as a contributor adopting the delivered handbook.

## Scope and coverage

- **What changed.** The section "Write for a question a reader will
  bring" became "Explain an engineering problem and its resolution",
  with:
  - a table of explanatory concepts;
  - a table of possible openings and a test for headings;
  - three worked examples (worktree cleanup, pre-commit index,
    aligning experiment runs);
  - "What should survive a replacement?".

  The old paragraph moved, shortened, into a new section "Organise
  subjects for readers".
- **Delivered copy and bundle source.** The delivered
  `.knowledge-architect/handbook/methods/record.md` and the bundle
  source `crates/methodology/src/handbook/bundle/record.md` differ only
  in three things: `%%` maintenance comments, `handbook:` links and
  `{{command}}`. I compared the two files by hand and did not run
  `cargo klarch generate`.
- **What I read.**
  - The whole of the new `record.md` and the delivered `methods/author.md`.
  - The governing records: `design@knowledge@design-subjects` (`crates/knowledge/docs/design/project-knowledge.md:129`), `design@git@index-file-variable-kept` and `design@git@repository-variables-dropped` (`crates/git/docs/design/general.md:63-148`), and the take and slot design (`crates/worktree-pool/docs/design/general.md:21-35, 295-335`).
  - The code behind the worktree example: `crates/worktree-pool/src/take.rs:590-610` and `crates/worktree-pool/src/unrecorded.rs:31-66`.
  - The checker finding for design subjects: `crates/check/src/check/registers/finding.rs:235-237` and `crates/check/docs/design/registers.md:88-95`.
- **What I reproduced.** I checked two Git claims with Git 2.53.0 in a
  scratch repository, which I then deleted:
  - **Failed checkout hook.** After `git worktree add --detach ../w1`
    with a `post-checkout` hook that exits 1, the command exits 1 and
    `git worktree list` still shows `w1`. Retrying gives
    `fatal: '../w1' already exists`.
  - **Index during `commit -a`.** In a pre-commit hook during
    `commit -a`, `git show :f` gives the new content. With
    `env -u GIT_INDEX_FILE` it gives the old content. The commit
    records the new content. `GIT_INDEX_FILE` was the absolute path of
    `.git/index.lock`.
- **What I did not do.**
  - I read no planning notes or other reviewers' reports.
  - I ran no `cargo klarch check` or other gates, so I have not
    established whether the checker validates citations in `%%`
    comments.
  - I had no record of the author's reasoning to consult (see finding 1).

## Overall judgement

The addition clearly improves on the old paragraph. It gives a technique
to start from: explain the design to someone about to change it and see
where they would have to guess. The questions it offers are
recognisably useful. It explicitly declines to prescribe fields or an
order. The examples come from real material in this repository, and
every technical claim I traced is accurate (see "Technical accuracy").

Some risk of an implied template remains, but it is small. The three
examples vary their opening (a concrete failure, a common question and
a desired capability), and the text says outright that the questions
"prescribe neither fields nor a reading order". Each example does share
one shape: a title, one or two internal headings and a commentary
paragraph. None shows a Limits or rival-alternative heading. I judge
that variation enough. The more consequential gaps follow.

## Findings, most consequential first

### 1. The maintenance comment cites a design subject that does not exist

The bundle source at line 66 says
`%% See design@knowledge@design-subjects and design@methodology@explaining-design.`
I found no `##explaining-design` anywhere under `crates/*/docs`. The
only occurrence of the string is this comment.

- **Consequence.** A future editor of the guidance cannot recover why
  it chose:
  - a menu of concepts rather than fields;
  - the six starting points;
  - these three examples.

  The project's own record method asks that such reasoning live in the
  maintained record. The design-subjects subject covers the unit and
  internal headings but not the exposition technique.
- **Uncertainty.** I did not run the checker. If it resolves `%%`
  citations, this is also a check failure. If it does not, the
  reference fails silently.
- **Suggested fix.** Add the subject in the methodology design register
  before integration, or drop the citation.

### 2. The checker requires an internal heading, but the guidance only offers one

`RegistersFinding::UnstructuredDesignSubject` reports "a design subject
has no internal heading" and advises "use a level-four to level-six
heading" (`finding.rs:235-237`). `design@knowledge@design-subjects`
says "Require an internal heading …".

The new text makes internal headings central ("Read the title and
internal headings alone"), and every example has them. It never says
that one is required, or at which level. In the examples, the title and
the internal headings are all set in bold inside block quotes. That
style hides both the distinction between title and headings and the
heading levels.

- **Reader consequence.** An adopter writing a short subject in one
  paragraph learns the rule only from a check failure. An adopter
  copying an example has to guess which line becomes the `###` entry
  with its slug and which lines become `####` headings.
- **Suggested fix.** Add one sentence beside the heading test, for
  example: "Each subject needs at least one internal heading at level
  four or deeper; choose it to expose a distinction." Also show the
  levels once, for example by rendering one example as Markdown in a
  fenced block with a `##slug`.
- **Origin.** This gap predates the change, since the old text also
  omitted the rule. The new section is now the natural place to close it.

### 3. Transferable lessons have no route to principles or grounding

Two parts of the addition point toward knowledge that outlives a
design subject:

- the opening "Principle or observation | The reasoning transfers to
  several situations";
- the advice under "What should survive a replacement?" to preserve
  lessons from a retired report form "where that person will look".

The same method earlier distinguishes principles ("transferable
reasoning") and grounding ("what was observed") as separate kinds of
record, and points to foundations.

- **Reader consequence.** A contributor following the openings table
  may embed a transferable principle inside a single design subject.
  When the solution is retired, the "Remove obsolete material" advice
  in "Connect and maintain the account" removes the subject. The lesson
  then leaves with the subject, which is the loss the section is trying
  to prevent. The text "where that person will look" names the
  difficulty without helping to resolve it.
- **Suggested fix.** Add one sentence connecting the two parts, for
  example: "If the reasoning or observation would still guide choices
  after this solution is gone, consider recording it as a principle or
  as grounding and citing it from the subject." "Find a home for a
  shared concern" is a second candidate to link to.

### 4. An example heading misleads when scanned alone

In the run-comparison example, the main decision under **Keep the
original clock** is "The comparison view takes the recorded load event
in each run as time zero". Keeping the original timestamps is
secondary. Read alone, the heading suggests the opposite of re-zeroing.
This contradicts the heading test given two subsections earlier.
Readers learn from the examples as much as from the instructions.

- **Suggested fix.** Use a heading such as "Align on the load, keep the
  original timestamps".

### 5. The guidance and the design record disagree on what a subject includes

`design@knowledge@design-subjects` says: "Include the opportunity or
difficulty, the response, why it fits and what could change the
judgement." The delivered text makes all eight concepts optional ("Use
whichever questions help fill those gaps").

"Organise subjects for readers" keeps "which properties matter to
preserve and why", which partly restores the expectation. A
contributor could still write a subject that never states what would
change the judgement, and nothing in the text would show them a gap.

- **Owner decision.** This may be the intended way to avoid a template.
  If the four elements are still expected, the text could state them as
  outcomes without imposing fields. Otherwise, the record should be
  updated to match.

### 6. The pre-commit commentary refers to a request the reader never saw

The commentary says: "If you have only an earlier request for the
capability, preserve its scope and leave the missing reason open." The
excerpt mentions no request, and "its scope" has no clear referent for
an adopter. The lesson underneath is valuable and mirrors
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook`:
a mechanism that explains a choice does not justify the capability that
requires the choice.

- **Suggested wording.** "If all you know is that someone asked for
  hook support, say who asked and for what, and state that no argument
  for keeping it has been recorded."

### 7. Smaller clarity points

- **Unclear "it".** In "Someone replacing the solution may have never
  heard of it", "it" can mean the solution, the subject or the problem.
  "Of the problem" seems intended.
- **Undefined jargon in the worktree excerpt.**
  - **"slot" and "releasing".** These are not defined. The lesson still
    comes through: a released checkout grants permission to discard its
    contents, and a checkout that failed during creation never did.
  - **"Hidden index entries".** These are unexplained. A short gloss
    would help: entries marked skip-worktree or assume-unchanged, which
    `git status` does not show.
- **Example headings in the method's outline.** "A failure that
  survives a change of solution", "Several choices that answer one
  question" and "An opportunity to do something new" read like topics
  of guidance rather than examples. Optionally prefix them, for example
  "Example: …".
- **Dropped title advice.** "A useful title lets readers anticipate the
  answer" was removed. The examples now mix question titles ("What can
  we discard after a checkout fails?") with answer titles ("Compare runs
  from the moment a load is applied"). The heading test covers the
  purpose. The owner may still want to confirm that titles which do not
  reveal the answer are endorsed, because the project's own records use
  long claim titles.

## Technical accuracy

- **Worktree example.**
  - **Failed hook.** "Git can register a worktree before its checkout
    hook fails", the retry message and the hidden first error are
    correct. The reproduction above confirms them, and they match
    `design@worktree-pool@slot-persistence`.
  - **Removal.** "We check for hidden index entries and an unexpected
    HEAD before asking Git for ordinary removal" matches
    `rollback_worktree`: `visible_index`, then `expected_head`, then
    `remove_worktree` without `--force`.
  - **Release.** The release premise matches
    `design@worktree-pool@release-relinquishes-the-slot`.
  - **Report.** The report when removal fails matches
    `made_then_failed` in `take.rs`.
- **Pre-commit example.**
  - **The trial.** The reproduction above confirms the trial.
  - **The variables.** "Clears inherited settings such as `GIT_DIR`"
    and "We keep it [`GIT_INDEX_FILE`]" match
    `design@git@repository-variables-dropped` and
    `design@git@index-file-variable-kept`.
  - **The reset.** The reset that refuses an explicit index matches the
    refusal in `path@git@src/worktree/slot.rs` and `update_worktree`.
    The record's reason is that "the index it names is another's", which
    is consistent with the paraphrase.
- **Run-comparison example.** This example is hypothetical. It is
  internally consistent: with a variable delay before loading, aligning
  the first readings would offset identical responses.
- **Claims about effectiveness.** I found none that the evidence does
  not warrant. The text does not claim that this approach improves
  outcomes.
