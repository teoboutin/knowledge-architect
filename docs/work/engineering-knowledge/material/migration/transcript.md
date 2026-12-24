# What the discussion settled that the Knowledge record does not yet say

This report compares the owner's discussion with the current design of
Knowledge and its children Methodology, Model, Check and Query. It covers
what would change a design account, where, and how sure I am. It proposes
no code change and I changed no tracked file.

## How to read the evidence

- **Compared state.** Commit 3fb3d016a on knowledge-migration. The
  unmerged implementation-gaps branch was read at c6fd598d4 and is named
  wherever it matters.
- **Locators.** Q numbers refer to numbered questions. L numbers are lines
  in the owner and assistant discussion kept under target/migration. That
  file is local, so the substance is restated here.
- **Coverage.** I read every owner message and question line from Q623
  (L44300) onwards. I read the assistant's surrounding argument in full
  only around the topics below. Before Q623 I read owner paragraphs
  selected by keywords about registers, citations and the checker, so an
  earlier rationale phrased otherwise could be missing. Within the five
  design homes I did not read every Model and Check area, notably prose,
  changelogs, extensions and git.
- **Absence.** Where I say something is absent, I searched the five design
  homes, the root design and open issues for its terms and likely
  paraphrases. An unusual phrasing could escape that.
- **Agreement.** A short "agreed" shows assent to the question as put. It
  does not show that the owner weighed every supporting argument.

## Summary by priority

| # | Finding | Kind | Main place to change |
| --- | --- | --- | --- |
| 1 | The root account of the Model crate argues against an agreed boundary | Contradiction | `design@knowledge-architect@model-crate` |
| 2 | Agreed design may precede code, yet some accounts would still forbid it after the gap branch merges | Contradiction | Methodology and Model design |
| 3 | The strongest argument for anchored paths exists only in plans | Lost reasoning | `design@model@every-path-names-its-anchor` |
| 4 | Link checking is justified by reasoning the owner rejected | Contradiction | `design@check@links-are-navigation-rows` |
| 5 | The settled direction for custom subject registers is only in an issue | Misplaced agreement | `design@knowledge@custom-registers` |
| 6 | Why maintained problems were preferred to frozen decisions | Lost reasoning | `design@knowledge@design-subjects` |
| 7 | When a derivable fact deserves to be committed | Lost principle | `design@model@a-file-register-index-is-rows` and Knowledge |
| 8 | Growth is bounded by the project's subjects | Partly lost | `design@knowledge@design-navigation` |
| 9 | Whether Check and Model should stay separate | Unrecorded open question | Root crate design or an issue |

Findings 1 to 5 could lead a contributor to the wrong action. Findings 6
to 8 would let someone reopen a settled choice without its grounds.

## 1. The account of the Model crate argues against the agreed boundary

**What was agreed.** Q1004 (L58764, accepted at L58809) made Model
responsible for validation that establishes invariants of its own
representation. At that time Q1003 and Q1005 also allowed exploring sound
parts of a broken record. The owner later withdrew that allowance. Their
reasons at L66455 and L66462 are that a failing check is never a lasting
state, and that someone repairing structure needs the checker's output and
the files rather than the meaning of relations. Q1322 to Q1325
(L66509 to L66515, all accepted at L66523 to L66526) then settled four things.
Validity is required across the whole project before exploration. Model
establishes relational validity as well as structural validity. Check keeps
policies over a record that is already intelligible. Partitions handed to
workers follow the same rule.

**What the record says.** `design@knowledge@validity-for-exploration`
states the new position well. Three neighbouring accounts do not.

- `design@knowledge-architect@model-crate` (docs/design/components.md:27)
  draws the line by how far a defect affects answers. It says a duplicate
  identifier belongs to Model, "where a reference to something missing"
  has little effect and so belongs to Check. This is the opposite of
  Q1323. It is also the premise of the Query and Check crate accounts
  through declared reliance, so the old line travels.
- `design@model@what-the-model-represents`
  (crates/knowledge/model/docs/design/the-crate.md:204) asks Model to keep
  observation apart from judging conformance. It never says that Model
  owes its callers an established representation.
- `design@query@query-depends-on-no-check` rests on both.

The responsibility itself appears only in the work section of
`issue@knowledge@validate-record-for-exploration`. The gap branch marks
Query's shortcomings but leaves both Model accounts unchanged.

**What to change.** In the root account, replace the test of "how far"
with the question of whether a caller can interpret the record without
the check. Give the missing target of a reliance as the example that
crossed the line. State Model's obligation in
`what-the-model-represents`, keep raw observations available for
diagnostics, and mark what the code does not yet do as a gap. Keep the
number of commits that crossed the old boundary as history only.

One point is not settled by the discussion. Q1323 speaks of declared
relationships, which certainly covers a reliance. Whether every ordinary
citation in prose must resolve before exploration deserves an explicit
answer in the revised account.

**A lesson worth keeping.** The old permission rested on each printed site
being real whatever else was missed. `show` could already print that
nothing referenced a subject, so the argument was insufficient when it was
written (L66471). `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`
now records this correctly and needs no repair.

`design@query@inventory-before-validation` still opens with the older
purpose of finding files to repair. The gap branch adds a marker inside
it. After merging, check whether its title "Find entries before their
references work" still describes an intended service.

## 2. An agreed design may precede its implementation

**What was agreed.** Q81 around L28908 to L28978 kept decided but
unimplemented behaviour out of the record. The owner's concern was
merging a claim before the code made it true. Q1335 to Q1338
(L66861 to L66988) replaced that rule. What was decided, what works now
and whether anyone has undertaken the work became separate questions, and
an internal heading marks the difference. This is a later correction, so
the older rule was once a faithful record.

**What survives the gap branch.** The branch adds
`design@knowledge@design-ahead-of-implementation` and corrects the
handbook. These statements remain untouched by it.

- `crates/knowledge/methodology/docs/design/project-knowledge/discovering-valuable-knowledge.md:176`
  tells contributors to keep intended behaviour in the plan until the tree
  supports the claim.
- `design@model@planned-path-form`
  (crates/knowledge/model/docs/design/paths-and-links.md:239) justifies a
  restriction by calling a plan the one place that describes unbuilt work.

The first is a plain contradiction and should become a pointer to the new
subject. The second raises a real question. A marked gap may need to name
a file that does not exist yet. The restriction may still be right, but
its reason no longer holds. I found no discussion of this case, so it
should be put to the owner or answered explicitly, not silently reworded.

**What to preserve from the old rule.** The evidence against recording
early came from entries scheduled in advance by a plan and then enforced
by a reviewer's list. The recovery note under
docs/plans/engineering-knowledge/material/recording/recovery/design-before-implementation.md
draws that distinction. It also says nobody was found acting on such an
entry after merge. The discussion likewise found no case of harm from an
agreed design being hard to discover (L66867 onwards), so that benefit is
an expectation. The branch text keeps the count of three branches, which
that note supports. It would be more useful with the cause and with this
limit on the evidence.

## 3. The best argument for anchored paths is only in plans

**What happened.** The owner first accepted ordinary Markdown links for
files, then objected at Q690 (L47697) that a relative link hides which
component owns its target. A split was agreed at Q699 (L48051). At Q721 to
Q723 (L48581 to L48648) a recovered argument reversed it.

Subjects moved between two identically named documents in Check and Model
at 569559de8. Both components have a library root at the same relative
path. A relative link to it would resolve before and after such a move and
silently change target. The move is a fact. The broken link is a
hypothetical example. An anchored path gives resolution, provenance and
stability, where a relative link in this case gives only resolution. The
owner added that maintaining and teaching two syntaxes has its own cost
(L48645).

**What the record says.** `design@model@every-path-names-its-anchor`
(paths-and-links.md:170) defeats only a bare root-relative path, using the
count of nine wrong references among twelve. It does not mention relative
Markdown links, which are the more attractive alternative and the one the
project actually adopted for a while. The full reasoning is in the plan at
docs/plans/engineering-knowledge/recording-navigation.md around line 303
and in model-recovery.md at line 155. It will disappear from view when the
plan retires. `design@knowledge@citation-purpose` covers provenance in
general without this comparison.

**What to change.** Add the relative link as a considered alternative in
the Model subject, with the move marked as fact and the retargeting as a
prediction. State why the exceptions hold.

- Links within one plan move and retire together (Q733).
- The handbook is generated and laid out by us, so nothing in it changes
  meaning through relocation (Q734, L48828).
- Supplementary material keeps typed paths when cited from design or
  grounding (Q975, L57709).

`design@model@plan-document-path-citation-refused` already explains the
first one. The check on links should point to this comparison.

## 4. Link checking still rests on reasoning the owner rejected

**What was agreed.** At L47503 the owner said the acceptance of many link
shapes was built from wrong premises. The project decides how its
documentation is written and may limit accepted shapes when authors can
still express their ideas. Q689 (L47561) drew the consequence. A false
dangling report proves that a diagnostic was wrong. It does not prove that
the syntax needed support. Q732 (L48773) limited the check to ordinary
inline relative links and images, leaving out external addresses, HTML,
reference-style definitions and fragments. The owner had already asked at
Q727 that the check avoid supporting arbitrary Markdown (L48719).

**What the record says.** `design@check@links-are-navigation-rows`
(check paths-and-links.md, from line 67) still gives the false report as
the reason for accepting angle brackets, titles and link definitions.
`design@check@heading-register-two-shapes` (check registers.md, from
line 72) extends that to reference-style definitions as map rows. The
scanner does recognise all of them, in
crates/knowledge/model/src/scan.rs through `MD_LINK` and `LINK_DEF`, and a
test protects link definitions.

The plan says this scope should be explained when revising the Check
subject. That revision has not happened.

**What to change.** Replace the justification and state the agreed scope,
with the extra accepted forms marked as a gap once the marker is
available. Removing `LINK_DEF` support is a separate supported-behaviour
change that deserves its own work.

One detail needs a decision. Q732 names link definitions explicitly but
says nothing on angle brackets or titles. A current test and diagnosis use
angle brackets for paths with spaces or unbalanced parentheses, so do not
infer that the owner asked for their removal.

`principle@conventions-for-modelled-knowledge` allows one spelling where
alternatives say the same thing. It lacks the premise that gives us that
liberty, namely that adopting projects write their record for this tool.
One sentence would supply it.

## 5. Custom subject registers have a settled direction

**What was agreed.** Q988 made the subject shape the general answer for
explanatory custom knowledge. Q1018 (L59284, accepted at L59330) retired the declared directory
shape after finding no use of it in four local projects. Q1315 to Q1317
(L66256 to L66267) agreed to gradually retire the heading shape for
explanations, to offer warnings and declared reliance on custom subjects,
and to show internal headings in their inventories. The owner placed this
outside the branch and before the next release. Project-specific statuses
stay separate until their mechanical use is understood.

**What the record says.** `design@knowledge@custom-registers`
(kinds-of-account.md:245) reports only that custom subjects currently
support neither capability. Near line 318 it advises extending such
declarations "only when a reader has a use for that meaning there". A
contributor could take that as an unresolved case against work already
agreed. The direction is recorded only in
`issue@knowledge@custom-subject-registers`. The discussion used this very
case as an example of an agreement hidden in an issue (L66872).

**What to change.** State the direction and its reason in the subject. A
citation to an interpretation cannot say whether a design depends on it,
and that matters most when the interpretation changes. Mark the present
limit as a gap. Keep the caution about schemas, which concerns required
fields and statuses, and stop applying it to warnings and reliance. Say
why the directory shape went, including that recursive areas serve its
original use better and that independent namespaces would need a concrete
application.

**Leftover wording.** Directory entries are still described as a live form
in `design@query@inventory-before-validation`, in
`design@model@a-file-register-index-is-rows` and in the table at
check reference-lints.md:243. Confirm each against the code before editing,
since I checked the wording only.

## 6. Why maintain problems instead of keeping frozen decisions

**What was said.** At L45460 the owner explained the earlier strictness.
Agents recorded little or trivial things, so the project required every
decision and accumulated exceptions that fitted badly. At L45466 and
L45467 they explained the damage. When a record is organised around a
solution, replacing the solution makes deleting its record tempting, and
what the problem taught goes with it. They considered the practice of
Architecture Decision Records, which keeps superseded decisions forever,
and judged it unsuitable here because agents write too much and frozen
history floods current knowledge. The assistant's reply at L45554 onwards
defended the original motivation of that practice and located the
difference in what survives a change. Git and transcripts hold earlier
resolutions, so the current account can stay compact.

**What the record says.** `design@knowledge@design-subjects` and
`design@knowledge@preserving-understanding` recover the resulting design
and the danger of deleting problems. No design account mentions frozen
decision records or compares with them.

**What to change.** Add a short alternative to `design-subjects`. A reader
from outside will probably propose exactly this practice. Say what it gets
right, why accumulation costs more when agents write, and where history
remains available. Treat the claim about flooding as the owner's judgement
from experience. I found no measurement of it. The adoption study
mentioned in the discussion was not checked here and should not be used as
evidence of effectiveness.

## 7. When should derivable information be committed

**What was agreed.** Before retiring the generated listings, the
discussion compared two generated artefacts (L48667 to L48687). The
listings offered browsing without the tool and caused conflicts. The
generated root instructions earn their place because harnesses deliver
them to every session. The general question is where and when delivery
gives value before choosing to persist something derivable. Q724 accepted
the retirement on that ground (L48716).

The later choice to generate the collections of principles and assumptions
is a useful third case. At L51100 the owner leaned only slightly in favour.
Human reading in an editor was the benefit. Two routes that are not
equivalent were the cost, and agents should prefer the command.

**What the record says.** `design@model@a-file-register-index-is-rows`
keeps the maintenance cost and the replacement. It does not give the test,
so nothing explains why other generated files survive it. The foundations
area covers part of the third case.

**What to change.** Put the comparison in Knowledge, near how explanations
are delivered, and have the Model subject apply it. Three cases with
different outcomes are enough to teach the judgement. I would write it as
reasoning in a subject. Whether it deserves to be a declared principle was
not discussed.

A related distinction from Q729 (L48778) explains why design must start as
a directory while other registers may be absent until used. Creating an
empty directory costs nothing and moves nothing. Splitting an existing
document does. `design@knowledge@design-navigation` has the second half
only.

## 8. What limits the growth of the record

At L46515 the owner accepted that a problem-centred record tends to grow
and gave the reason not to fear it. Growth is bounded by the subjects the
project handles, and its cost is navigation and discovery, which the
documentation model exists to address. They added a condition. Finer
entries may later be assembled into a wider narrative, but each must stay
readable and complete by itself.

`design@knowledge@preserving-understanding` advises examining organisation
before discarding, and `issue@knowledge-architect@which-relations-should-guide-knowledge-selection`
retains the idea of assembly. The bound and the condition on individual
entries are missing as reasons. Two sentences in `design-navigation` would
do. They matter because this project has already lost reasons during
pruning passes that treated size itself as the defect.

## 9. Should Check and Model stay separate

The owner has raised this more than once without deciding. At L49786 they
said that fusing the two starts to look more natural once Model is seen as
the implementation of a separately designed specification. They added that
a reorganisation might not be warranted then. At L66520 they were
increasingly inclined to move structural checks into Model, possibly in a
later branch.

`design@knowledge-architect@check-crate` presents one crate as a rival that
lost, because every check would then enter the build of Query. That
argument still stands and the assistant repeated it at L49794. The record
does not say that the owner considers the matter open or that finding 1
moves the boundary underneath it.

Preserve this as a question. Finding 1 can proceed without answering it,
as the discussion itself noted before Q1004. A useful trial would list
which checks remain in Check after Model establishes both kinds of
validity, then ask whether the rest still justifies a crate.

## Reasoning that may sit in the wrong home

Q766, Q773 and Q774 (L49686 to L49864) and the owner's reply at L49786
placed the design of exploration and of mechanical enforcement in Knowledge, with
the crates implementing it. Some Check and Model subjects still hold
general arguments about readers under titles that announce a rule. These
are the cases I would examine first. This is my reading, not a decision
from the discussion.

| Subject | Argument a Knowledge reader might need |
| --- | --- |
| `design@check@heading-register-two-shapes` | Two homes let a reader act on half of the design |
| `design@check@backticked-bare-id` | A use written without a citation is invisible to someone looking for uses |
| `design@query@inventory-before-validation` | What a contributor needs from an inventory and what belongs to diagnostics |

Move the shared reason and leave the local mechanism where someone
changing it will look. The migration plan already asks for this method.

## Suspected gaps that turned out to be covered

These need no recovery. I list them to spare another search.

- **Listing and showing as separate intentions** (Q813 and L67540) is in
  `issue@cli@discover-and-read-project-knowledge`. The owner's later point
  that listing would avoid truncated reads, and that a tool server might
  help, is in docs/plans/engineering-knowledge/investigation.md near line
  1215 as an untested trial. Move it to that issue before the plan retires.
- **What a managed investigator received** (L49453) is in
  `former issue visibility-of-investigator-context (orchestration)`.
- **Owner approval for new recommended gates** was withdrawn at Q1031
  (L59669). The gates design now says ordinary discussion applies.
- **Automation can remove an occasion for judgement** (Q1029) is
  `principle@preserve-opportunities-for-judgement`.
- **Being able to reconstruct a reason is a poor test for omitting it**
  (L46385) is well explained in `preserving-understanding`.
- **Knowledge misplaced in the root design home** (L67994) is now in
  the migration method under related work.
- **The alternative tag** still appears on this branch and is removed by
  the gap branch, following Q1356.
- The history of declared reliance, embedded principles, required
  identities, warnings, applicability of findings, the project map and the
  division between local and shipped guidance agreed with the discussion
  where I compared them.

## Suggested order

1. Review and integrate the gap branch, since findings 1, 4 and 5 need its
   marker. In the same pass repair the residual statements in finding 2.
2. Correct the Model boundary in the root and Model accounts together,
   because other crate accounts rely on them.
3. Move the path argument out of the plan and revise the link check beside
   it. The two share their readers.
4. Add the direction for custom subjects.
5. Add the short comparisons in findings 6, 7 and 8 while rewriting the
   subjects that hold them.

## Questions that need the owner

- May a design passage marked as a gap name a file that does not exist, or
  does that stay reserved to plans (finding 2)?
- Should angle-bracketed targets and link titles stay supported (finding 4)?
- Should the crate question be recorded as open (finding 9)?

## What remains uncertain

- Owner paragraphs before Q623 were filtered, so earlier foundations are
  the least certain part of this report. The ones I read mostly match
  recorded goals and principles.
- I ran no tests and did not run the checker. Claims about code concern
  only the scanner patterns named in finding 4.
- The gap branch was compared through its diff and selected files. This is
  not a review of it.
- A message proves what was written. It cannot prove that the owner read
  every argument placed before a question.
