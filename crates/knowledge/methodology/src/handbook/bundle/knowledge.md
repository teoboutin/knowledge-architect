# Knowledge review

%% See `design@methodology@review-axes`.
Examine each design subject the work affects, including those it did not
edit. If it edited none, ask what it established that the record does not
say. Use the
[recording method](handbook:methods/record.md) to judge the result.
Try making a plausible future change from what the project now tells
you. Where would you draw a wrong conclusion or have to reconstruct
something expensive that the project already established?

## Follow the consequences beyond the edits

Start with a change in what a contributor can rely on. Find who used
the old understanding, including in material the author left untouched.
Follow citations in both revisions. Search by behaviour and earlier
names to find dependencies nobody linked.

For example, if missing readings become valid inputs, an untouched
calibration method may still divide by the number of input rows.
Trace its justification. Does the new interpretation change which
rows should count? A valid link cannot answer that question.

Choose where deeper investigation could affect the judgement.

| Concern | A way to investigate |
| --- | --- |
| Accuracy | Follow a consequential claim to the observation, authority or behaviour that supports it. Check the account in a commit message if future readers will rely on it. |
| Sufficiency | Try a likely maintenance decision. Which reasons or operating conditions would you have to establish again? |
| Consequences | Take a changed premise to an untouched consumer. Does its conclusion still hold? |
| Preservation | Recover the problem behind a surprising removal. Does the replacement still address it? |
| Discoverability | Start with the reader's question. Could you find the explanation without already knowing its name? |
| Usefulness | Read a statement the work added or updated, comments in the code included. [What will a reader learn from it?](handbook:methods/record.md#what-will-a-reader-learn-from-this-statement) Look for old sentences whose facts were corrected and that still teach nothing. That you could work something out from the code does not make it useless. |
%% See `design@methodology@designs-rest-on-argument`.
| Grounds | Take the owner out of each sentence that says they agreed, decided, chose or preferred. Is a reason left? If not, is it [something only they could give](handbook:methods/record.md#what-did-the-owner-contribute-to-this-choice), such as a fact, a requirement or a pick between two ways that are both named? Otherwise the design rests on their agreement alone. |
| Uncertainty | Separate observations, inferences and decisions. Did an attractive explanation acquire authority nobody established? |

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

For a surprising removal, [recover the reasoning](handbook:references/knowledge/recovery.md)
from the introduction and subsequent corrections. The problem might
have disappeared with the old design. It might still matter but have
another solution, or the project might have good reason to accept the
cost. Show what remains at risk before recommending preservation.
Consider what a future reader could save by having the explanation,
even if you managed to reconstruct it yourself.

{{fragment:findings}}
