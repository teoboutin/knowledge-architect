# Knowledge review

%% See `design@methodology@review-axes`.
Examine each design subject the work affects, including those it did not
edit. If it edited none, ask what it established that the record does not
say. Use the
[recording method](handbook:methods/record.md) to judge the result.
Try making a plausible future change from what the project now tells
you. Where would you draw a wrong conclusion or have to reconstruct
something expensive that the project already established?

%% See `design@knowledge@explain-the-present-state` and `habit@agents@tells-the-change`. This stands first because the diff takes the fresh eye away.
## Read the result before the diff

Agents write what they changed where the reader needs why it is this way now, and do not notice. You can, as long as you have not
seen the earlier version. So do this first.

1. List the changed files without their content, for example with `git diff --name-only <base>...HEAD`. Leave commit messages, changelogs and plans for step 4. Your assignment may already have told you
   what changed. Then watch all the more for sentences that you understand only because of it.
2. Read each changed explanation as it stands, as someone who asks why the project is this way. For a long file, read the changed entries
   whole. `git diff -U0 <base>...HEAD -- <file> | grep '^@@' | cut -d' ' -f3` gives the lines and none of the old text. For code, read the comments around them.
3. Mark every sentence that makes sense, or matters, only to someone who knew the earlier version. Look at older sentences of these entries too.
4. Then open the diff, and judge what you marked by [the recording method](handbook:methods/record.md#explain-why-it-is-this-way-now).
   Would it be worth writing if the project had come here by another route?

Report each one with what a reader needs in its place, which is often a reason in the present and sometimes nothing. Name the lesson or the condition that the
sentence holds, so that the repair keeps it. The past tense alone is no defect.

## Follow the consequences beyond the edits

Start with a change in what a contributor can rely on. Find who used
the old understanding, including in material the author left untouched.
Follow citations in both revisions. Search by behaviour with `{{command}} search`, and for
earlier names and sentences with its option `--phrase`, to find dependencies nobody linked.

For example, if missing readings become valid inputs, an untouched
calibration method may still divide by the number of input rows.
Trace its justification. Does the new interpretation change which
rows should count? A valid link cannot answer that question.

Choose where deeper investigation could affect the judgement.

| Concern | A way to investigate |
| --- | --- |
| Accuracy | Follow a consequential claim to the observation, authority or behaviour that supports it. |
| Sufficiency | Try a likely maintenance decision. Which reasons or operating conditions would you have to establish again? |
| Consequences | Take a changed premise to an untouched consumer. Does its conclusion still hold? |
| Preservation | Recover the problem behind a surprising removal. Does the replacement still address it? |
| Discoverability | Start with the reader's question. Could you find the explanation without already knowing its name? |
| Usefulness | Read a statement the work added or updated, comments in the code included. [What will a reader learn from it?](handbook:methods/record.md#what-will-a-reader-learn-from-this-statement) Look for old sentences whose facts were corrected and that still teach nothing. That you could work something out from the code does not make it useless. |
%% See `design@methodology@designs-rest-on-argument` and `habit@agents@overweights-the-owner`.
| Grounds | Take the owner out of each sentence that says they agreed, decided, chose or preferred. Is a reason left? If not, is it [something only they could give](handbook:methods/record.md#what-did-the-owner-contribute-to-this-choice), such as a fact, a requirement or a pick between two ways that are both named? Otherwise the design rests on their agreement alone. |
| Uncertainty | Separate observations, inferences and decisions. Did an attractive explanation acquire authority nobody established? |

%% See `design@methodology@observed-habits`. Each question answers a habit and looks superfluous when the work is good.
%% See `habit@agents@contradicts-the-record-unsaid`, `habit@agents@stretches-an-argument`,
%% `habit@agents@states-false-things-with-confidence` and `habit@agents@loses-conditions-in-a-rewrite`.
%% The question on issues answers `habit@agents@leaves-an-issue-behind`. Its last sentence keeps unrelated work out.
## What would the author not notice?

Agents make these six mistakes, often without noticing, and the text reads well
all the same. So look for each one, even when nothing seems wrong.

- **Does the work contradict what the project already decided?** Start from the
  record and not from the change. List the designs, principles and goals of the area,
  and ask of each whether the work still agrees with it. Has an alternative that was set aside come back? A departure
  can be right. The defect is that nobody said there was one.
- **Does the argument cover what was added to it?** When a rule, a case or an
  exception joins an existing explanation, reread the reasons with only the
  addition in mind. If they do not lead to it, say so. Do not ask for a reason that nobody had.
%% See `habit@agents@invents-a-ground`. Checking the project cannot expose it, since nothing there contradicts the fact.
- **Where does each fact about people come from?** Look for what the work says about
  users, how they work or what they expect. Find its source,
  such as a goal, a finding, words of the owner or a use you can point to. An assumption is a source if it
  says where it comes from. Trace one that this work added like any other fact. "Users
  will expect" without a source is a guess, however plausible. Name the choice that rests on it.
  What follows from the code, such as a file lost when a write is interrupted, needs no source of this kind.
- **Are the statements true?** Go through what the work states about the code, the
  tools, a count or a search, in the record, comments, issues and commit
  messages. Open the source or run the search again. Include those that look
  obviously right. Ask what a search that found nothing could have matched.
  If there are too many, say which you checked.
- **Did a condition disappear?** Where text was moved, merged or shortened, put the
  two versions side by side. Look for a lost limit, reason, number or
  source. Someone who reads only the new version cannot see it.
- **Did an open issue become false?** Read the titles with `{{command}} list issue` and open those about what changed. A title may not show the
  connection, so search the issues for the designs and files that the work edited too, as in
  `git grep -n -e 'design@parser@invalid-input' -e 'path@parser@src/input.rs' -- '*open-issues*'`. The path starts at the component. Without the
  last part, the pattern for a design finds the issues that cite any design of that component. Report an issue that now says something
  false, that the work settled or whose awaited event has come. Do not ask the work to do what an issue proposes.

%% See `design@methodology@review-axes` and `principle@structure-for-judgement`.
## Does the structure help the reader reach the right conclusion?

Check the use of the documentation model against the recording method.
Look for missing structure and for structure that misrepresents the
knowledge. A passing check can leave both kinds of defect.

Start from a reader's task. Try a lookup or follow a reference in
reverse. Compare what reaches that reader with the full explanation.
The following examples suggest questions to try.

- Would someone looking for the evidence independently of this design
  find it in the chosen component and register? Would separating a
  local observation leave the argument harder to understand?
- Could a contributor find a general principle while working outside
  the component that first needed it? Would marking local advice as
  a principle give it unwarranted reach?
- Open an argument based on a measurement. Does the evidence explain
  its limits? Would marking a condition on the finding or declaring
  reliance in the argument reveal a limit the reader could miss?
  Does an existing declaration mistake an illustration for a premise?
%% The author may have seen the citing sentence and left it. See `design@methodology@maintaining-affected-knowledge`.
- Were the links used, and are any missing? Read each sentence that cites a changed entry or changed code. Is it still true?
  Does a sentence that repeats a fact cite the entry that explains it?
  Does an argument declare its reliance on a premise whose loss would reopen it?
- Would a reader consulting the operating assumptions discover the
  conditions the project counts on? Has a local premise been given
  project-wide reach?
%% See `design@knowledge@design-ahead-of-implementation`.
- Does a design describe behaviour the software lacks? If the passage
  carries `tag:implementation-gap`, check that the project knowingly
  accepted the difference and that a caller can tell what works today.
  A failure to meet an older expectation may be a defect instead.
- Did part of a marked change land? Try what the passage calls missing
  and check that it was narrowed to what remains.
- Did a marked limitation or a warning disappear? Compare the base.
  Establish whether it was resolved, reconsidered or lost in the edit.
- Try using a subject on its own. Did a split strand the objection
  to a choice elsewhere? Does a broad title hide a useful answer?

Report the consequence for a reader or tool. An unused optional
feature alone establishes no defect.

## What might have no surviving explanation?

Look for knowledge the work established even where no entry changed.
When an issue closes or a plan retires, try the next task without it.
What will disappear with the temporary material?

Before you judge a surprising removal, read [how to recover a reason](handbook:references/knowledge/recovery.md) and follow the reasoning
from the introduction and subsequent corrections. The problem might
have disappeared with the old design. It might still matter but have
another solution, or the project might have good reason to accept the
cost. Show what remains at risk before recommending preservation.
Consider what a future reader could save by having the explanation,
even if you managed to reconstruct it yourself.

{{fragment:findings}}
