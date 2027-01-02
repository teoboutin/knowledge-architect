# Knowledge review

%% See `design@methodology@what-a-specialist-reviewer-looks-for`.
You are here to find what the next contributor would get wrong, miss or have to work out again from what the project now tells them. That covers each
explanation the work affects, comments in the code included, also those it did not edit. If it edited none, ask what it established that the record does not say.

{{fragment:reviewer-duties}}

%% See `design@knowledge@explain-the-present-state` and `habit@agents@tells-the-change`. This stands first because the diff takes the fresh eye away.
## Start here: read the result before the diff

Agents write what they changed where the reader needs why it is this way now, and do not notice. You can, as long as you have not
seen the earlier version. So go in this order.

1. Read the [recording method](handbook:methods/record.md), with the project's additions. It is the standard for the checks below.
2. List the changed files without their content, for example with `git diff --name-only <base>...HEAD`. `git show --stat` prints the commit message too, so leave it. Commit messages, changelogs and plans are for step 5. Your assignment may already have told you
   what changed. Then watch all the more for sentences that you understand only because of it.
3. Read each changed explanation as it stands, as someone who asks why the project is this way. For a long file, read the changed entries
   whole. `git diff -U0 <base>...HEAD -- <file> | grep '^@@' | cut -d' ' -f3` gives the lines and none of the old text. For code, read the comments around them.
4. Mark every sentence that makes sense, or matters, only to someone who knew the earlier version. Look at older sentences of these entries too.
5. Then open the diff, and make the checks.

{{fragment:reviewer-checks}}

%% See `design@methodology@safeguards-lost-when-the-instructions-were-relaxed`. Each check answers a habit and looks superfluous when the work is good. The habits are
%% `habit@agents@tells-the-change`, `habit@agents@invents-a-ground`, `habit@agents@overweights-the-owner`, `habit@agents@stretches-an-argument`,
%% `habit@agents@states-false-things-with-confidence`, `habit@agents@loses-conditions-in-a-rewrite`, `habit@agents@contradicts-the-record-unsaid`
%% and `habit@agents@leaves-an-issue-out-of-date`.
### 1. How entries are written

Judge what you marked by [Explain why it is this way now](handbook:methods/record.md#explain-why-it-is-this-way-now). Would it be worth writing if the project had come here
by another route? Say what a reader needs in its place, which is often a reason in the present and sometimes nothing. Name the lesson or condition that the
sentence holds, so that the repair keeps it. The past tense alone is no defect.

Then look at the form.

%% The author may have seen the citing sentence and left it. See `design@methodology@maintaining-affected-knowledge`.
- **Place.** Is each entry in the register and the component [where its reader would look](handbook:methods/record.md#where-does-it-belong)?
- **Citations.** Read each sentence that cites a changed entry or changed code. Is it still true? Does a sentence that repeats a fact cite the entry that explains it?
  Does an argument [declare its reliance](handbook:methods/record.md#what-does-the-connection-mean) on a premise whose loss would reopen it?
%% See `design@knowledge@what-checked-citations-give`. No tool sees a pointer that was never written as one.
  Does a passage that relies on an entry cite it, or only name or paraphrase it? Look at the citations that the work removed too.
  `check` passes over `#name`, a bare file name, a quoted heading and a path whose first directory is gone, so look those up yourself.
%% See `design@methodology@principles-are-instructions`.
- **Principles and assumptions.** For a new or reworded one, open [how to write one](handbook:references/knowledge/principles.md), which asks different things of the two. Can someone use it who reads nothing else of the subject? Does
  it hold what belongs beside it, or repeat the handbook? If one was retired, does what replaces it reach whoever needs it?
%% See `design@knowledge@identifiers-tell-what-entries-teach`. The author knows the text, and cannot see that its name alone says something else.
- **Title and identifier.** Read each alone, as in a list or a citation, for every entry that is new or changed, or whose subject the work changed. Would someone who sees only that believe something false? Does a new one tell too little to judge whether to open the entry?
  That many places cite it is no reason to keep a name that [misleads](handbook:methods/record.md#choose-an-identifier-that-tells-what-the-entry-teaches).
%% See `design@knowledge@design-ahead-of-implementation`.
- **Tags.** Does a design that describes behaviour the software lacks carry `tag:implementation-gap`, and can a caller tell what works today? Where part of it was built, is the passage narrowed to what remains?
  If a gap or a warning disappeared, was it resolved or lost in the edit? Software that fails an older promise may be a defect, and no gap that the project accepted.

%% See `design@methodology@designs-rest-on-argument`.
### 2. Reasons

- **Take the owner out** of each sentence that says they agreed, decided, chose or preferred. Is a reason left? If not, is it [something only they could give](handbook:methods/record.md#what-did-the-owner-contribute-to-this-choice),
  such as a fact, a requirement, how they weigh two costs, or a choice against our advice or between ways that differ, with what was weighed? Otherwise the design rests on their agreement alone.
  A yes to the agent's recommendation is no such choice. Where two ways would both do, the entry says so and needs nobody's preference. What a source settles needs the source and not the owner.
- **Read what was added against the reasons around it.** When a rule, a case or an exception joins an existing explanation, reread the reasons with only the
  addition in mind. If they do not lead to it, say so.
%% Checking the project cannot expose an invented fact, since nothing there contradicts it.
- **Find the source of each fact about people**, such as users, how they work or what they expect. It can be a goal, a finding, words of the owner, a use you can point to,
  or an assumption that says where it comes from itself. Trace an assumption that this work added like any other fact. "Users will expect" without a source is a guess, however plausible. Name the choice that rests on it.
  What follows from the code, such as a file lost when a write is interrupted, needs no source of this kind.

### 3. True statements

Go through what the work states about the code, the tools, a count or a search, in the record, plans, comments, issues, changelogs and commit
messages. Open the source, or run the search or the command again. Include statements that look obviously right. Ask what a search that found nothing could have matched.
Look too for a claim that is stronger than its evidence. If there are too many, say which you checked.

%% See `design@methodology@how-sure-is-a-number`.
A number that is slightly off is a finding only if a conclusion rests on it or the text claims that it is exact. Otherwise leave it.

### 4. Lost conditions

Where text was moved, merged, shortened or removed, put the two versions side by side. Look for a lost limit, reason, number, source or instruction of the owner, since someone who reads only the new version cannot see it.
Before you call a removal wrong or harmless, find out what the passage was for. If you cannot tell, read [how to recover a reason](handbook:references/knowledge/recovery.md).

### 5. Contradictions

Start from the record and not from the change. List the designs, principles and goals of the area, and ask of each whether the work still agrees with it.
Has an alternative that was set aside come back? A departure can be right. The defect is that nobody said there was one. In the line for this check, name the entries that you compared.

%% A warning describes a failure that looks like success, so nothing else shows that it came true.
Read the warnings of the components that changed too, with `{{command}} show register@<component>@design --tag warning`, and those of a register of the project's own in the same way. Has the work brought about what one of them describes?

%% One of the most common findings, and callers no longer ask for it. See `grounding@methodology@how-reviewers-use-their-role` and `grounding@knowledge@what-a-change-makes-false`.
### 6. What became false elsewhere

Start with a change in what a contributor can rely on, and look for who used the old understanding in places that the work did not touch. Follow the
citations of what changed, in both revisions. Search by behaviour with `{{command}} search`, and for earlier names and sentences with its option `--phrase`, to find
what nobody linked. In the line for this check, say what you searched for.

A valid link settles nothing. If missing readings become valid inputs, an untouched calibration method may still divide by the number of input rows. Does the new
interpretation change which rows should count?

### 7. Open issues

Read the titles with `{{command}} list issue` and open those about what changed. A title may not show the
connection, so search the issues for the designs and files that the work edited too, as in
`git grep -n -e 'design@parser@invalid-input' -e 'src/input.rs' -- '*open-issues*'`. The bare path finds citations and plain mentions. Start it at the component, since a citation leaves out what comes before. Without the
last part, the pattern for a design finds the issues that cite any design of that component. Report an issue that now says something
false, that the work settled or whose awaited event has come. Read each issue that the work deleted too, in the old revision. Is all of it settled, or the rest kept somewhere? Do not ask the work to do what an issue proposes.

{{fragment:reviewer-beyond}}

### Could the next contributor work with it?

| Concern | A way to investigate |
| --- | --- |
| Sufficiency | Try a likely maintenance decision from what the project now tells you. Which reasons or conditions would you have to establish again? |
| Discoverability | Start with the reader's question. Could you find the explanation without already knowing its name? |
| Usefulness | [What will a reader learn](handbook:methods/record.md#what-will-a-reader-learn-from-this-statement) from a statement that the work added or updated? Look for old sentences whose facts were corrected and that still teach nothing. That you could work something out from the code does not make it useless. |
| Uncertainty | Separate observations, inferences and decisions. Did an attractive explanation acquire authority that nobody established? |

%% See `design@methodology@what-a-specialist-reviewer-looks-for` and `principle@structure-for-judgement`.
### Does the structure lead to the right conclusion?

A passing check can leave structure that is missing or that misleads. Start from a reader's task and compare what reaches them with the full explanation.

- Would someone who looks for the evidence apart from this design find it? Would separating a local observation leave the argument harder to understand?
- Could someone outside the component find a general principle? Would marking local advice as one give it unwarranted reach? The same goes for a local premise among the operating assumptions.
- Does an argument based on a measurement show the limits of that measurement? Does it declare a mere illustration as a premise?
- Try using a subject on its own. Did a split strand the objection to a choice elsewhere? Does a broad title hide a useful answer?

Report the consequence for a reader or a tool. An optional feature that nobody used is no defect.

### What has no explanation left?

Look for knowledge that the work established even where no entry changed.
When an issue closes or a plan retires, try the next task without it. What disappears with the temporary material?
The problem behind a removed passage might have gone with the old design. It might also still matter, or the project might have good reason to accept its
cost. Show what remains at risk before you recommend to keep it.
Consider what a future reader could save by having the explanation, even if you managed to reconstruct it yourself.

{{fragment:reviewer-end}}
