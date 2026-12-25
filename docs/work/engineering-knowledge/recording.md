# What should survive a change of solution?

The owner remembers two recurring outcomes when asking agents to record
important information. Some sessions omitted consequential knowledge.
Others kept choices as minor as the name of a helper. Asking for every
decision, then excluding cases, left a rich history but made it difficult
to tell what a future reader would actually need. It could also invite
a plausible justification for a choice nobody had examined.

## Where to resume the migration

### The structural switch

All 25 design registers now use recursive areas. The conversion check
compared 670 subjects in their previous reading order, 445 reliance
statements and 23 embedded declarations before editing the explanations
of the change. The switch preserves subject identities. A former group
can become a child area or disappear into its parent when both would
serve the same readers. See [Investigation](investigation.md) Q966–1017.

The two relocation trials in [Foundations](recording-foundations.md)
and [Tools](recording-tools.md) describe the choices behind the 15
principles and eight assumptions. Read the live collections with
`cargo klarch show principles` and `cargo klarch show assumptions`.
Their generated copies replace the authored registers. Earlier counts
and references to former principles describe those trials.

### What remains

The structural conversion does not establish that the arguments hold.
Recover the reasons by subject, starting with Knowledge and its children.
Check the inherited introductions and the authority of each surviving
instruction. Treat old component lists as leads when assessing actual
dependencies. Keep the legacy exception for missing internal headings
until that work reaches the affected subjects.

The [intermediate conversion](recording-conversion.md) is historical.
Q1007–1014 favour manual migration with a worked example and diagnostics.
Selecting every warning by tag still needs separate work.

## Which questions bring readers to Knowledge?

Q1294–1296 settle the order and initial divisions. Try
them on the shared problems before moving subjects. An area earns a
place when several questions share a useful starting point. Keep a
distinction within a subject if readers need both sides to use the answer.

### Project knowledge

Establish these routes incrementally under project knowledge. The rows describe
questions to investigate, including possible gaps in the current record.

| Initial area | What brings a reader here? | Existing starting points |
| --- | --- | --- |
| Preserving understanding | What will the next contributor need, and how can we tell where it was lost? | `design@knowledge@preserving-understanding` and `design@knowledge@where-knowledge-was-lost` |
| Foundations | Which commitments, methods of reasoning and premises should someone discover before knowing which components matter? | `design@knowledge@goal-authority` and `design@knowledge@discovering-foundations` |
| Kinds of account | What would a reader expect to learn from an engineering explanation, evidence or a domain collection? | `design@knowledge@design-subjects`, `design@knowledge@grounding-subjects` and `design@knowledge@custom-registers` |
| Finding an explanation | How can a newcomer locate a subject and understand it when entering partway through? | `design@knowledge@project-map` and `design@knowledge@design-navigation` |
| Connections | What would change if we revised this premise? Which uses can we discover? | Bring `design@knowledge@shared-premises` alongside `design@knowledge@citation-purpose` and `design@knowledge@direct-reliance` |
| What tools can establish | What must authors declare, and what can selection, silence or a passing check tell us? | `design@knowledge@choosing-structure`, `design@knowledge@explicit-knowledge` and `design@check@meaning-of-a-pass` |

Try the distinction between finding and interpreting an answer on
`design@query@register-partitions`. Which context must follow a subject
into a worker's assignment? What would justify calling a selection
complete? Keep the context with navigation and the coverage question
with what tools can establish if readers can use each independently.
Leave the partition algorithm in Query where it preserves those answers.

### A first case for foundations

The scoped search discussion at 6c4ac13c5, in the first transcript
under docs/plans/specs/scoped-record-search, corrects its own account
of K16. Search for “No head was about frozen files” and then “quietly
promoting”. A proposed exemption for frozen files exposed a pattern
across thirteen accounts in three components. Discovering that pattern
helped challenge the change. It did not establish that the pattern
ought to govern future work.

The original objection to marking a principle in place was that
labelling those fragments would still leave readers to assemble the
rule. A subject explaining the shared problem gives an author somewhere
to argue the principle in full. A reader starting elsewhere still needs
to find it. Test this with a designer of a new component, for whom
neither an old component list nor existing applications can settle
whether the reasoning applies.

The example also tests recovery itself. A plan's supporting material
can preserve an obsolete definition without making it available for
current citations. Compare `design@model@a-harvested-slice-is-frozen`
with the tests for plan material in the testing component. Several
explanations in Model and Check still described the earlier behaviour
even after the cited subject changed. Searching for the old vocabulary
revealed the drift. Checking that each citation resolved could not.

### What must a reader know before choosing a component?

Q1297–1299 settled the first two subjects in
`design-area@knowledge@project-knowledge/foundations`. Keep the account
of authority separate from discovery. The initial sketch below explains
the relationship between them. Q782–794 and Q805–815 cover
independent reading and collection. Q826–837 qualify what deserves
a project principle here.

Suppose someone adds a component with a new configuration format.
Where would they learn to ask whether an adopter needs a converter?
The reasoning in `principle@migration-by-hand` arose in release design.
Someone who has yet to think about upgrades has little reason to look
there. A list of components affected when the principle was written
could never name the new one.

**Three decisions shape what the reader receives.**

| Decision | Consequence for a new contributor |
| --- | --- |
| What kind of claim is this? | A goal calls for an owner decision to change direction. Weigh a principle against the circumstances. Test a doubtful assumption and reconsider the arguments that need it. |
| Where do we maintain the explanation? | An owner can require an outcome whatever the current design. Keep goals together at the project root. Maintain transferable reasoning and shared premises within the subjects that explain why they matter. |
| How can someone discover it? | Give each declaration a project-wide identity. Collect declarations for readers who do not know their origins. Show the source and direct applications so they can pursue a question in context. |

A principle can arise in one component and guide a choice in another.
The origin tells the reader where to examine the reasoning. The
applications illustrate where contributors have used it. Neither
settles its applicability. Explain the occasion and limits in the
passage itself. A reader should be able to make an ordinary choice
from the collection and recognise when to follow the argument further.

An observation about the first adopter's upgrade belongs with that
evidence. The expectation that future adopters can carry out similar
repairs can be doubtful even if the observation holds. Keep a premise
needed only for this decision with it. Give one that several designs
depend on an identity a reader can follow back from each use.

The author edits one passage. Someone checking an unfinished change
needs the live collection because a new application can appear long
before regeneration. A person browsing a revision benefits from a
readable collection with applications even without a build. If the
generated copies become expensive to maintain, reconsider that reading
aid separately from the ability to discover the declarations together.

### What the discussion adds

The [independent transcript investigation](material/recording/recovery/foundations-transcript.md)
read selected exchanges around Q770–834 and Q1015–1017 and followed
leads into the wider conversation and the tree at the structural switch.
Use the report's line numbers with the original session. Its early
quotation about goals needs the later qualification from Q39. An owner
can have excellent reasons to require an outcome. What matters is
whether the owner would still require it if another approach served
every other purpose better.

Follow these consequences through the remaining migration.

- **Reach a subject before knowing its name.** A proposal can conflict
  with a general rule without touching any existing application or
  citing it. Following known dependencies alone cannot reveal that
  conflict. The collected declarations give the reader another way in.
  Their incoming lists show only explicit applications. At the structural
  switch only three declarations showed any. Investigate actual uses as
  we visit each area. An empty list says little about relevance.
- **Distinguish authority from an argument.** A contributor can question
  how well a principle serves the work. Treating every principle as an
  owner commitment could suppress the first sign that it leads us astray.
  Compare the example of a command supposedly owed to users in
  [Tools](recording-tools.md). A replacement citation can leave prose
  claiming authority the new target never had.
- **Revisit delivery alongside the methods.** Q784 and Q1299 establish the need for
  contributors and reviewers to reconsider the declarations as new
  choices arise. Check the actual route when the work changes direction,
  including what an independent reviewer receives. Q817 also raised a
  temporary home for declarations during adoption. Check upgrade guidance
  before concluding that either occasion is covered.

### What survives when the proposal goes away?

Q1300–1303 settled the comparison in `design@knowledge@kinds-of-account`
and the reasons for preserving understanding in
`design@knowledge@preserving-understanding`. The two areas now have
separate entries in the project knowledge overview. The existing subjects
on engineering explanations, grounding and custom registers moved with
the comparison. Q1304–1309 below revisit their arguments.

Compare the [history investigation](material/recording/recovery/accounts-history.md)
with the [transcript investigation](material/recording/recovery/accounts-transcript.md).
Both sampled evidence. Check their leads before promoting them to current
explanations. In particular, losing a route to evidence differs from
losing the evidence itself.

The old plan for path quick fixes was abandoned. Its deliberation
survives in the parent of 361ac17d8 under docs/plans/specs/path-quickfixes.
Look for “The tree cannot tell two meanings”. The same spelling with a
single matching directory referred sometimes to this project's directory
and sometimes to a convention in every adopting project. A resolver
could identify a candidate without establishing the author's intent.

Three different questions survive that plan.

- **What constrains a repair today?** Test the distinction between unique
  resolution and intended meaning against the current lints during the
  Check migration. The old finding alone cannot settle which repairs
  are safe now. See `design@check@id-lints-write-no-fix`.
- **What did the investigation establish?** The census concerns the
  then-current syntax and sample. Read the correction in argument 18
  before using any figures. Consider grounding if the sample still
  informs a live question. Its cost alone cannot settle that.
- **How did the team reach its view?** The initial classification and the
  owner's challenge both help explain how a misleading count arose.
  That use survives even if today's tools need a new measurement.

Q252 and Q659–666 suggest distinguishing three difficulties for a new
reader. They may never think to ask, reconstruct a plausible but different
reason, or pay repeatedly to establish something they could have checked.
Retain the contrary experience from the pruning passes. Incidental
explanations can hide important ones and drift. Ask what a reader would
use and how to reach it. A reviewer who knows to look for an answer can
succeed at reconstructing it in all three cases.

Keep the comparison of uses in Kinds of account. Q510 and
Q518–520 distinguish the question that brings someone to an account
from how much they can rely on a statement there. An issue may establish
a failure and merely suggest its cause. A plan may settle an interface
and still explore the implementation. A report may give excellent
evidence for an obsolete version. Keep tentative ideas distinguishable
wherever they occur. Try explaining that once across these uses before
adding another subject.

Two cases from this pass test whether an issue still earns a place.
The three readers of plan layout now share discovery. Keep the distinction
between identifying plans and excluding supporting material in
`design@model@plan-model-first-class`. The old repair example also
expired, while the difference behind it, that two paths to one current document
got different advice, was still there and has been repaired since.
Retiring an example, settling an issue and preserving an explanation are
independent choices. Apply the same reasoning when work stops without
landing, while its evidence is still easy to find.

### Which question does each explanation answer?

Q1304–1309. Compare the three existing subjects in
`design-area@knowledge@project-knowledge/kinds-of-account` with Q102,
Q879–882, Q980–998 and the two collections in
[the foundations trial](recording-foundations.md).

#### One practical departure from a numerical method

Suppose a solver substitutes another approximation near a boundary.
Who needs to learn that fact, and what would they do differently?

| Reader | What needs explaining | What could change independently? |
| --- | --- | --- |
| Scientist interpreting a result | What method this release actually uses, where it departs from the idealisation and how that affects interpretation | A correction to the user account can be needed even when the code stays the same. |
| Engineer replacing the solver | Which difficulty motivated the substitution and why the tradeoff was acceptable | A new implementation could remove the difficulty. |
| Investigator extending the validation | What the comparison measured, on which cases and with what limits | New evidence can narrow confidence in the approximation without changing the algorithm. |

The distinction is between uses of a fact. Assigning the whole topic
of approximations to engineering design could hide one from a scientist.
A game team can maintain the intended experience ahead of delivery.
A numerical reference used to interpret results must distinguish a
proposed method from what a particular version computes. A custom
register can support either purpose. Ask which claim its readers expect
and make the connection to the implementation explicit where it matters.
Compare `goal@publish-documentation`.

#### What a reader receives when an argument uses evidence

At “Explain what survives an undertaking and what each account establishes”,
a text search for grounding citations in tracked design Markdown under
docs/design found 60 matching lines and none with a reliance marker.
This counts lines, including illustrations. It cannot establish how
many declarations are missing. The survey conversion preceded the
delivery of grounding qualifications in queries.

Try `cargo klarch show grounding@transcript@codex-history-discovery`.
The four incoming passages include two very different uses of the same
finding. The choice of a local history source in
`design@transcript@codex-history-source` merits reconsideration if the
protocol now preserves those relationships. The argument for giving
evidence a discoverable home in `design@knowledge@grounding-subjects`
would still hold if we chose a different example.

In a temporary edit, declare direct reliance on that finding in the
Transcript subject and show the subject again. The lookup adds the
finding title, source and qualification “One installation with Codex
CLI 0.177.4”. The checker passed. We reverted the trial before discussing
whether to keep the declaration and where to teach its effect. The detailed grounding reference
already explains it to writers of evidence. A designer using an existing
finding may have no reason to consult that reference.

#### What the history and conversation add

Read the [Git investigation](material/recording/recovery/boundaries-history.md)
and [conversation investigation](material/recording/recovery/boundaries-transcript.md)
as leads. Both refer to the record before the following corrections.

- **Design.** Try recovering the original motivation separately from
  explaining today's justification. Either can be unknown. Separating
  problem and solution into registers would often require the reader to
  reconstruct the argument from both. Compare the seven disputes in
  `grounding@methodology@workflow-probes` with the file walk split in
  4bf81694d. Callers used different parts of the old account. That is
  evidence for splitting even though the number of decisions alone
  tells us little. The measurements in the fewer-review-rounds plan
  at 28ca67dcc cannot establish what caused all the review effort.
- **Grounding.** Q956–959 include internal observations, testimony and
  clearly attributed interpretations. Ask what is supported, what
  remains a hypothesis and what the project chooses to rely on.
  Different parts of a survey can be checked on different dates. A
  common verification date could mislead. Compare
  `design@methodology@reuse-investigations`.
- **Where evidence survives.** The retirement of agent-skills left
  three passages pointing vaguely to a past investigation. The old
  worktree report at v0.12.0 distinguishes a documentation reading
  about naming from an observation about transcript fields. Restored
  routes via `design@transcript@branch-sessions-by-git-branch-or-worktree`
  and one on the location of feature worktrees, now `design@worktree-pool@pool-location`.
  Q1306 settled the recovery in Harnesses. No present-day
  behaviour was measured. The Git and History survey openings described
  the placement of their own measurements. Clarified those pointers
  without assuming they imposed a general rule.
- **Custom collections.** The finding recorded at b9f9d8e46 separated
  a rule about tracking a value from a project's inference about who
  can see it. Such readings can matter before the first code citation.
  The old search selected a whole register by component. Compare the
  optional discovery row and project investigation guidance today.
  Discovering a register and knowing when to consult it are different
  needs. Preserve the reason for the distinction without assuming
  current discovery works as well as the old selection.
- **Scope.** A parent component can maintain shared engineering design.
  An independently useful reference work may be maintained by one
  component. Subject registers give it navigation without requiring
  a new anchor per topic. Use the existing file shape for entries with
  regular fields. Defer extending semantic declarations to custom
  subjects until there is an operation that needs their meaning.

#### What should independent scrutiny catch?

Q1304–1309 settled the three register boundaries. The owner raised
two possible explanations for missing reliance. Earlier evidence may
itself need repair, and neither the recording method nor the reviewer
may have drawn enough attention to the consequences of using the model.
The absence of declarations alone cannot distinguish these explanations.
Check the finding, its qualifications and the argument itself during
migration before deciding how they should be connected.

At v0.12.0 the decision record reviewer explicitly examined placement,
absence and splitting. The issue about citing items “where they bear”
also describes things that reviewer could miss. Keep the specific duty
to examine the structure against the recording method. Apply it in both
directions. What information will a reader fail to discover? What will
a declaration cause the reader to believe without grounds? See
`design@methodology@review-axes`.

The earlier trial is now a standing use. Opening
`design@transcript@codex-history-source` delivers the single-installation
qualification. A partition of Transcript design with bodies also
distinguishes that premise from the historical Claude transcripts used
by `design@transcript@branch-sessions-by-git-branch-or-worktree`.
Opening `design@knowledge@grounding-subjects` brings neither condition
as a premise. The example there illustrates the benefit of independent
access to evidence. Keep that distinction when evaluating other uses.

We recovered the documentation reading, main-session directory trials
and branch observations in `grounding-area@harnesses@claude-worktrees`.
This recovery preserves the scope of the older investigation. It does
not measure today's harness. Follow the remaining leads on discovering
custom collections when examining how newcomers find an explanation.

#### Intermediate review of the first three areas

Three Claude readers examined knowledge, delivered instructions and
agreement with the owner through the initial register changes. The
knowledge reviewer distinguished the placement tests used during
pruning from the later admission rule. The transcript reviewer
recovered the correction to the quick-fix census. See
`grounding@methodology@record-pruning` and
`design@knowledge@preserving-understanding`.

Both the knowledge and instructions reviews questioned the evidence
for permission prompts. Following a new declaration exposed a gap
even though the citation resolved. Entering by a dedicated tool,
changing directory in a shell and accessing files outside the checkout
are different operations. We recovered the old entry and subagent
observations, kept permission concerns qualified and brought the
directory advice to the point of use. This experience cannot establish
that the revised brief caused the findings.

Keep the structural judgement available to a general reviewer examining
record changes too. Ask whether the evidence itself supports reuse,
including what a reader would learn from the titles alone. No count
of tags measures this. When examining Finding an explanation, try
reaching an uncited custom reading from an implementation task.

### Finding an explanation

Compare the [history investigation](material/recording/recovery/navigation-history.md)
and [conversation investigation](material/recording/recovery/navigation-transcript.md).
Both recovered the difference between knowing a collection exists and
knowing when to examine it. The history report also traces old misses
through titles and citations. Its shell preview is a new observation
about one reading route. Keep the older measurements dated.

| Reader's question | What can help | Where it falls short |
| --- | --- | --- |
| What does this project keep? | The project map and register names | The project's name for something may be unfamiliar. |
| When could it change my work? | A question the reader recognises, plus project guidance about the consequences of missing an answer | A component can contain work on both sides of that distinction. |
| How far should I look? | Follow citations and scan an outline for other answers. Widen the search when the consequences warrant it. | A title can name the right subject without revealing a relevant premise. No route recovers an interpretation nobody recorded. |
| What qualifies the answer? | Carry register and area openings with the selected text. | Reading a single file can lose conditions from its ancestors. |

The old scoped search discussion asked for whole-register consideration
for externally visible engine behaviour in Thaum. Work confined to
fixture machinery usually did not need that. The old selection by
component approximated the distinction. We have no evidence here
that Thaum used that setting. The reported life-total case illustrates
the earlier problem of noticing a reading worth recording. It cannot
test whether a reader would find a recorded one.

#### Trial before any incoming citations

In a documentation-only project with solver and output components,
a named science location appeared in the generated map. Adding a
component-wide conventions register without a discovery question
changed neither AGENTS.md nor the searcher brief. The anchors command
showed the homes throughout. Adding discovery rows delivered routes
in both documents. This tests availability, not reader behaviour.

The wildcard still counted zero subjects in Solver after adding a
register opening and a Mesh area containing only introductory text.
Opening the specific register showed Mesh. Opening Mesh delivered both
qualifications. Partitioning the register by subject gave no Solver
assignment. The old Query issue about missing empty areas is resolved
for the specific lookup that motivated it.

Both a direct subject lookup and two separate assignments with bodies
carried the science register opening and both enclosing introductions.
Moving a qualification after the first area row left it visible on the
map but absent from both routes. Corrected the description of those
routes and the advice on where to put shared qualifications.

#### Agreed direction, Q1310–1314

- Split the area by reader question. Keep project orientation and
  layout identities separately addressable. Give recognising relevance
  and delivering context their own explanations. Check and Model need
  identity rules where Query needs the delivery contract.
- Try a compact fallback route for custom registers absent from the
  generated introduction. Keep discovery questions optional.
- Teach projects to pair a discovery row with an investigation
  addition when missing an entry could change the work. Include an
  occasion when the wider reading can be skipped. Keep the choice of
  coverage independent of the mechanism that delivers the clue.
- Teach the difference between surveying subjects and covering a whole
  collection. A zero count cannot establish absence of context.
- Test the discovery guidance on fresh readers using a relevant
  uncited interpretation and a fixture-only control before considering
  mechanical selection again.

The owner clarified that investigators should choose how far to
look. A reviewer can pursue overlooked connections independently.
Keep the reason for broader consultation available without teaching
a separate procedure for whole-register searches.

#### Trial with fresh readers

In two small auction projects the same introduction asked how to
resolve ambiguities in auction rules. Only one project added advice
to the investigation method about looking for interpretations when
the winner might change. The advice also explained why fixture
storage would usually be independent. No code cited the interpretation.

Four fresh Claude Opus 5.5 sessions received the generated investigator
brief, one per combination of project and question. Both investigators
asked about input ordering found the uncited time priority rule and
the implementation's dependence on input order. Both asked about
creating parent directories for test fixtures also encountered the
rule in broader reads. Both distinguished it from the file question
and reported the discrepancy separately. The extra advice reached
both intended readers. We saw no difference in the main conclusions.

One attempt per case in a project small enough to read almost in full
cannot measure the benefit of the advice. Some shell calls required
approval and the readers took other routes. There was no comparison
without an introduction. Retain the distinction between encountering
a document, judging it relevant and acting on it.

#### Custom register evolution

Q1315–1317 settled the direction in `issue@knowledge@custom-subject-registers`.
Take it up separately after this branch and before the next release.

Prefer subject registers for new explanations. Consider phasing out
older shapes for design-like collections. Keep the case for individual
files such as issues separate. No support removed here.

Thaum's interpretation register currently uses files with checked
sections and a status vocabulary. A trial with a custom subject found
that the checker refuses both a warning within it and a design reliance
on it. Consider both uses before recommending a move. Decide what
should happen to the information now carried by fields, and check
what readers and tools use it for. A change to this project need
not prescribe an upgrade for Thaum.

The intermediate general reviewer reproduced a mixed attachment
where the only entry belonged to a location and the fallback row
led to an empty component. Include all routes when giving any.
The reviewer also tried the same heading under three register kinds.
Only design exposed it in the inventory. Keep the question of
extending that capability separate from today's guidance.

In Thaum the interpretation recording skill says `ambiguous` means
that no reading was chosen and code must avoid depending on either.
The manifest checks vocabulary. That cannot establish which reading
a design actually uses. Preserve this distinction when discussing
warning tags and declared reliance.

### Connections

Read the [history investigation](material/recording/recovery/connections-history.md)
and [conversation investigation](material/recording/recovery/connections-transcript.md)
against the record before this pass. Q666 and Q880–886 explain why
a useful local explanation may repeat a premise. The danger is that
nobody thinks to correct it when the premise changes. Try finding
what would lead the editor back to the application. Keep separate
accounts when they explain genuinely independent consequences.

We brought the shared premise, ordinary citation and direct reliance
subjects together. Their questions are distinct. A comment can make
an implementation discoverable from the promise it honours. A pair
of implementations can use the same evidence without relying on one
another. A design explicitly depending on a premise gives us a reason
to reconsider its argument even when the solution still works.

#### Correct one premise, follow it in both directions

In a temporary project, two design subjects relied on a finding about
the lifetime of unpinned snapshots. Both explained their use in an
indented continuation. A third pointed to the finding as an example.
A fourth relied on a policy in the first. Change only the reported
lifetime from one week to three. Both versions passed the checker.

| Application | What changes for a reader? |
| --- | --- |
| Pin a snapshot to guarantee a month of recovery | Three weeks still falls short. The argument holds. |
| Export results to get through a two-week trial | The shortfall no longer justifies exporting. Other reasons might remain. |
| Illustrate an account-specific limit | The example still works. A copy of the old number would need correction. |
| Honour the recovery promise during cleanup | The promise still stands. Cleanup has no direct need for the measurement. |

The two direct users received the applicability heading for the trial
account. Cleanup received no inferred qualification. Starting instead
at the finding gave three undifferentiated file locations. Compare
the declared applications in the lookup of a principle or assumption.

Try the same distinction in this project. The route from
`grounding@methodology@handbook-file-reads` to
`design@methodology@guidance-selection` now explains which observation
supports investigating a split around 30 KB. Follow the subject's
incoming references into the authoring method and the shared project
introduction. Only the former gives that number. The separate pointer
in `design@methodology@recognise-design-work` gives a reader access to
the cost measurement. The owner accepted some reading cost because
a reader cannot reliably predict the extent of the work in advance.

#### Recovery and questions for discussion, Q1318–1321

The history investigator found stale markers in comments in excluded
test files. Ten still pointed to four former principles now explained
as design subjects. A separate path in the release workflow showed
the distinction between finding a file and using the checked anchor.
Repaired these comments without changing execution. A literal search
of tracked TOML and YAML lines starting with a comment found 95
occurrences of 46 distinct goal, principle, assumption, issue, design
or grounding citations. Each lookup succeeded. That test omitted
path citations and says nothing about whether the text still applies.

The release numbering argument had lost the link to the exact
dependency requirement. The generated xtask manifest uses an exact
Cargo requirement. The manifest version check separately limits
which binary can run. Recover each route where its protection matters.

Consider distinguishing declared reliance in reverse lookup before
designing a broader selection algorithm. Should a reader receive the
source identity and optional explanation alongside the site? How
should guidance distinguish changing evidence from changing the
conclusion another argument uses? Try the case of retiring the
destination while the premise survives. Keep additional relationship
kinds and wider scan coverage separate.

#### Settled in Q1318–1321

Identify premises while forming the argument. Follow the conclusion
each subsequent argument uses, including separate routes to the same
source. Preserve a surviving premise when retiring its destination.
Recording now teaches these together with reading incoming uses.

The pure query in `design@query@reverse-lookup` returns a typed
answer for the terminal renderer. A future graphical reader could
let contributors follow the same identities interactively.
Keeping presentation separate also makes it cheap to test the
answer independently of terminal wording.

### What tools can establish

#### How far does an answer reach? Q1322–1325

The old rationale for allowing exploration over an incomplete model
says the things printed still exist. At b939f50f4 the same command
already printed “referenced by nothing”. The argument works for an
observed site. It misses the stronger claim a reader can take from
the whole list, even when the list contains some correct sites.
Lookups refuse such a record since 25 December 2026. See `design@query@reverse-lookup`.

In a temporary copy of the retention trial, put the only citation
to the export removal subject in a root Markdown file. Keep the
subject unchanged. Compare `show` on the subject and `check`.

| Variation | Lookup | Check |
| --- | --- | --- |
| Ordinary checked citation | Lists the source | Passes |
| Exclude the file with the manifest | Referenced by nothing | Passes |
| Include it but append an invalid UTF-8 byte | Referenced by nothing | Reports the unreadable file |
| Restore the text and omit the citation backticks | Referenced by nothing | Reports a likely attempt and suggests the spelling |

With the unreadable file, `id` refused to answer. Adding a readable
second citation made the lookup plausible again without restoring
coverage. Asking for the unreadable file by path gave an empty body.

#### Should exploration require a sound record?

The owner expects the checker to pass on each commit. Broken states
during editing should be short. Q1002 already favoured limited support
for imperfect records. See the [transcript investigation](material/recording/recovery/answers-transcript.md)
and [exchanges](material/recording/recovery/answers-exchanges.md).
The proposal to support partial exploration wherever an observation
survives now looks expensive for its likely use. A caller could have
to interpret several independent qualifications to one lookup.

Q1322–1325 settled the direction in
`design@knowledge@validity-for-exploration`. Keep the distinction
between structural, relational and semantic validity from Q1003–1005.
Replace the earlier allowance for exploration of independent registers.
The owner expects contributors to use checker diagnostics and ordinary
shell tools for repairs. Require project-wide structural and relational
validity for exploration and worker selections. Model owns both
guarantees. Check retains policy over the resulting representation.

In the trial, remove the subject identifier and `id` refuses at phase 3.
Restore it and change a reliance to a nonexistent subject. The identifier
query can answer again while the checker reports a dangling citation.
Reusing today's structural gate alone would miss this difference.

A later branch carried out the implementation. On 25 December 2026 the owner gave a use
that decided against refusing over a citation that names nothing, and lookups warn of it. See
`design@knowledge@validity-for-exploration`. A separate trial
on a passing tree confirmed the generic path problem, which
`design@query@show-a-path-of-every-component` now explains.
A valid input can still be interpreted inconsistently. Assess that
loss independently of the move into Model.

#### Validity during design

Q1375–1378 distinguish structural validity, relational validity,
compliance with project rules and semantic validity. The first two
govern exploration. Include checked citations in prose and comments
and checked path references. The scope follows what the model represents,
even where no current reader uses the connection.

The owner raised the case of a living plan. Mechanical exploration is
especially useful while investigating and designing. A plan is edited
at precisely that time. During implementation contributors often know
enough of the layout to keep working through files and scripts.

Q1379–1382 kept incomplete plans within the same validity boundary.
Keep drafting free by asking for little structure. A proposed name can
be mentioned without asserting that it already identifies a subject.
Mechanical exploration is especially useful before editing, while
contributors are still learning where to look. Arbitrary searches and
scripts remain useful even with a powerful reader.

In a fresh docs-only project named probe I changed one plan README at
a time and ran the checker. A plan directory called reader failed the
two-word anchor rule. The following trials used reader-work.

| What I wrote | What the checker did |
| --- | --- |
| An unanswered question, a proposed identifier `measurement-format` or two ordinary headings called Options | Accepted each draft. |
| A full design citation to that proposed subject | Reported a missing target. Removing the backticks triggered the bare reference lint. |
| Two headings declaring the same item | Reported both locations. |
| A relative link to a missing document, then a link to a missing fragment of the current file | Reported the missing document. Accepted the fragment. |
| A planned path before and after creating the file | Accepted it before creation and requested an ordinary path citation afterwards. |
| A citation to an item of a second plan, followed by removal of that plan | Accepted the citation initially and reported the missing anchor after removal. |

These observations concern checker behaviour. The common exploration
verdict is still pending. See `design@model@planned-path-form`.

The owner questioned the value of citations between plans. Neither
current plan used an item citation outside material at this checkpoint.
The [earlier investigation](material/migration/plans.md) found the
foundations plan using four stages of agent operations to order its
work. The two plans retired together. That example shows a need to
describe dependencies precisely. It leaves open how much checked
identities added over ordinary prose and links, particularly where
the plans retire separately. Reconsider during planning work if the
maintenance cost becomes material. Q1386 retains item citations for now.

Q1383–1385 settled the boundary by what someone relies on. Both `id`
and `anchors` answer questions about the record. The common verdict
applies even when a caller wants help during repair. Diagnostics still
need to explain the defect. Repairs require evidence adequate for
their particular writes. Apply the exploration verdict to generated
interpretations of the record, including the collections. This was not done for broken citations, see
`design@check@a-writer-refuses-over-an-incomplete-model`. Examine
handbook assembly by its actual inputs and outputs. No change to
software behaviour in this pass.

#### Leads from recovery

The [historical investigation](material/recording/recovery/answers-history.md)
and the transcript investigation examined the revision introducing
the shared reverse index before the owner's clarification about repair.

Q1326–1328 restored two parts of `principle@structure-for-judgement`.
Try making the first citation from outside the component before
leaving identities optional. Distinguish recognising a connection
authors already intend from introducing a new distinction that must
earn its place. In `principle@conventions-for-modelled-knowledge`,
compare what each spelling preserves once the author has chosen
the meaning. A file and an explanation in it can each be the right
destination for a different purpose.

Q1329–1331 preserved the use of a controlled vocabulary in
`design@knowledge@explicit-knowledge`. Applicability headings already
travel with direct grounding premises. A [comparison of warnings](recording-navigation.md#a-warning-outline-for-review)
is future work under `issue@query@warning-outline-for-review`.

#### What a passing check establishes

The [history of the consistency goal](material/recording/recovery/consistency-goal-and-opt-out.md)
corrects the chronology in the earlier report. Several arguments still
drew on retired wording even though the same citation resolved. In
particular, a working branch citation can pass a reader’s spot check
until integration changes its target’s identity. That is a reason for
a mechanical check independent of who the old goal assigned it to.

The opt-out issue compared readings that no longer appear in the goal
or the two subjects it named. Preserve the recurring risk of suppressing
future findings to silence one today. Distinguish that from choosing
a supported format, including an explicit migration window. The
current inventory exposes missing headings separately from check.
Whether a pass should signal that limitation directly remains open.

The three reports in this section examined the reviewed PR head.
Its tree matches the merged revision “Prepare a single contribution
and retain the integration findings”. Their transcript line numbers
refer to the original session.

#### Can an agreed design precede implementation? Settled after Q1331

The owner suggested marking a subject or an internal section whose
content the code does not yet implement. A contributor could preserve
a settled answer while the reasoning is fresh. Someone working on
an unrelated part could discover the intended direction before the
work lands. This might absorb some reasons to open an issue and
change when design, recording and implementation hand work over.

Try a subject where current behaviour remains important alongside
an agreed replacement. Can a reader tell what to rely on today when
entering via a citation, generated principle, premise or assignment?
What happens when only part ships or the direction is abandoned?
Distinguish a proposal still under discussion from an agreed direction.
See [implementation gaps](implementation-gaps.md) for the agreement and delivery.

The [transcript investigation](material/recording/recovery/current-vs-agreed-design.md)
and [historical cases](material/recording/recovery/design-before-implementation.md)
recover the earlier distinction between a proposal, a decision awaiting
implementation and a discrepancy that calls for investigation. The Ventus
cases involved unmarked claims. They tell us little about explicit status.
The path repair work also shows that leaving a decision in a plan does
not by itself tell another contributor when that decision stopped guiding work.

The exploration principle guides new work today. Some existing operations
do not yet meet it. The parent subject explained this in a sibling section,
which neither the isolated principle nor the generated collection included.
Moving the qualification inside the principle made it visible in all three readings.
A reviewer then found that a passing check could still leave a user
confident in an empty answer. In the trial, a test outside the walk
cited a subject reported as having no references. The extracted text
now also explains the limits of coverage. This trial preceded the choice of a dedicated heading mark.

#### Trial after integration · questions for discussion

On the migration branch I temporarily added a design subject requiring
a new query to reject invalid records. It declared reliance on
`principle@validate-before-exploration`. I changed the heading inside
the principle to “Some lookups still accept incomplete inputs”, regenerated
the collections and checked the trial tree. The check passed. I then
compared these readings and removed the trial edits.

| Reading | What reached this reader |
| --- | --- |
| Principle alone, generated collection or whole subject | The current limit and what to do about it |
| Design register outline | The heading, so its wording determines whether the limitation is apparent |
| Investigation partition without bodies | Subject titles and identifiers, neither the heading nor the qualification |
| Partition with bodies for the knowledge component | The qualification in the principle’s host subject |
| The new subject alone | A citation to the principle, with no text from it |

The new subject could legitimately require validation of a new query
even if other queries still accept broken records. A subject claiming
that a shared reader *already guarantees* validation would need evidence
of behaviour. The same reliance link could accompany either sentence.
Automatically treating every user of the principle as unfinished
would misdescribe the first case.

Try distinguishing what a new contribution should respect, what a caller
can use and whether anyone has committed to delivering the rest. The
path quick fixes were put on hold after another change had been ordered
behind them. The eventual deletion described eight defaults as unruled.
This is evidence that readiness and scheduling can be confused. It does
not establish that eight agreed decisions were reversed.

Candidate test for a new marker: which selection must find these passages
without anyone first knowing what to open? An inventory of promises
awaiting implementation would need a way to identify them. A reader
opening one principle can already receive a precise local qualification.
Neither use establishes that every subject needs one state.

#### Agreed direction · Q1335–1337

A project may merge an established design before implementing it.
The agreement can already govern other work without anyone undertaking
to complete the implementation. No accompanying issue or plan is required
solely because the design runs ahead of the software.

| Independent question | What readers need |
| --- | --- |
| Design commitment | Which choices should new work respect, and why? |
| Implementation state | Which parts can a caller use today, and under which conditions? |
| Work commitment | Has anyone undertaken to deliver the rest? Is any other work waiting for it? |

Preserve present behaviour alongside the agreed change wherever someone
could mistake one for the other. Keep proposals distinguishable from
settled direction. An inventory would help discover agreed changes that
existing implementations have yet to adopt.

#### Marking a known difference · Q1338–1341

When an agreed design change knowingly leaves implementation behind,
mark the difference on an internal heading with `tag:implementation-gap`.
This is an essential recording responsibility even if the entire solution
remains unbuilt. State what a caller can rely on today and what the project
has decided to change. The tag conveys no deadline, priority or undertaking
to deliver. Absence of the tag cannot establish completeness.

Ask what the implementation was expected to do when the difference arose.
If it was already supposed to meet that expectation and someone later
discovers it does not, investigate a possible defect. Agreeing on a fix
does not turn that defect into a deliberate gap. A rule for future work
alone creates no gap in earlier work that remains acceptable as it is.

Provide selection by design heading tag for warnings and implementation gaps.
The tag and the selection now exist. See `design@query@selection-by-tag`.

#### Finding and reviewing gaps · Q1342–1345

Selections offered by `cargo klarch show`

| Reference | Options |
| --- | --- |
| `register@*@design` | `--tag implementation-gap` |
| `register@methodology@design` | `--tag warning` |
| `design-area@knowledge@project-knowledge` | `--tag implementation-gap --bodies` |

Search the selected register or area, including nested areas. Give the
complete subject citation and matching headings in a compact outline.
With `--bodies`, deliver each matching subject once with its usual
introductory context. A heading can identify a useful lead even when
the argument needed to judge it spans several sections.

Teach investigators to look across gaps when considering a roadmap,
planning work, auditing the record or preparing a release. For ordinary
changes, start with the relevant subjects. Reading every gap at session
start would routinely deliver unrelated work.

When reviewing an addition, establish whether the project knowingly
accepted the difference and whether a caller can tell what works today.
After partial adoption, check that the explanation still describes what
remains. On removal, distinguish fulfilment from a change of direction
or accidental loss. Leave mechanical comparison across revisions with
`issue@query@warning-outline-for-review`.

#### When a premise runs ahead of implementation · Q1346–1348

A reader applying `principle@validate-before-exploration` to a new
query needs the agreed standard. A reader building on an existing
lookup also needs to know whether it meets that standard today.
Either argument could declare the same reliance. A contributor might
never think to open the premise to check for a difference.

When delivering complete readings through `show` or investigation
partitions, give the citation and marked gap headings of each direct
premise. Follow explicit reliance only. Use the whole target subject
when it is the premise. For a principle or assumption, use only its
own heading and subsections. A sibling section could describe a
different part of the solution.

These headings invite investigation. Only the reader can judge whether
the particular argument depends on the missing behaviour. Keep the
compact inventory limited to subjects carrying the mark themselves.
Ordinary mentions and indirect dependencies would bring in limitations
with progressively less evidence that they concern the reader.

#### One meaning per heading · Q1353–1355

Give each internal design heading at most one classification, including
principle and assumption declarations. Keep ordinary headings available.
A rule for future work, a warning sign and a limit on current behaviour
answer different questions. Separate descriptive headings let a reader
distinguish them even in an outline.

Keep declarations at level three. Within the existing heading depth,
allow differently classified sections to nest. A gap within a principle
can then explain exactly where implementation falls short. The current
reading copies and individual lookup reconstruct a declaration title
without tags but preserve the headings in its body. Separate headings
also keep the qualification visible through these routes.

Represent the alternatives directly in the validated Rust model.
Preserve enough of malformed input to diagnose competing declarations,
repeated tags and unknown spellings. A reader should never have to
guess which classification won.

Share the selection of direct premise qualifications between lookups
and investigation partitions. Keep warnings available for explicit
selection. A warning about a future edit may be irrelevant to the use
of a premise today.

#### Does an alternative need independent selection?

The earlier proposal in [recording navigation](recording-navigation.md)
imagined someone reopening a choice. Such a reader already has a reason
to open the subject. What would bring someone to the alternative first?
No live design heading in this project uses the tag. The historical
search figures in `design@methodology@rejected-citation-direction`
concern routinely grading nearby alternatives. They cannot establish
the value of a deliberate lookup. Keep useful comparisons with the
argument. At Q1356–1357 we settled on removing the alternative tag.
Require independent discovery or another concrete mechanical use
before adding a classification. See [the assignment](implementation-gaps.md).

#### Trying the inventory

Try this reading against two live cases. The exploration principle
already governs new readers while some existing readers still answer
from incomplete inputs. Custom subjects already exist, but cannot yet
carry warnings or be named as reliance targets. The latter direction
is recorded in an issue. The choice of project-specific metadata remains
open. Do not let a single label turn all of these into settled changes.

Start with an outline grouped by component and subject. Show the complete
subject citation and the matching headings in context. Try composing each
heading so it names the missing behaviour even when read in the outline.
Open the subject to evaluate the consequences. When only part lands,
narrow the explanation to what remains. When the direction changes,
revisit the argument and any dependent work before retiring the mark.
Removing a mark alone cannot tell a reviewer what happened.

### Later divisions to try

For methodological knowledge, try following a lesson from experience
to a decision to teach it, then ask how a contributor recognises and
applies it. Compare separate areas for learning from experience,
designing guidance and reaching readers with the present single file.
Keep a common example together when splitting it would hide a tradeoff.

In the children, compare the nearly parallel Model and Check maps
against actual reader questions. Trace one declaration through recognition,
resolution, diagnostics and presentation. A common subject can explain
what must survive that journey while each implementation explains its
own difficulties. Test whether the general area in Query contributes
context beyond its children. Revisit Methodology's existing divisions
as we recover the reasoning behind particular activities.

## Agreed direction

Keep the design register. Call the unit of explanation a **design subject**.
An engineering problem may be a need, opportunity, difficulty or tension.
A subject can explain several interdependent problems and choices. Give
the reader a way to recognise the problem from the title and opening,
including when they have never heard of the solution.

| Aspect | Question that helps recover the reasoning |
| --- | --- |
| Problem | What would become difficult, unsafe or impossible if we removed the solution? |
| Context | Whose work is affected, under what conditions? |
| Resolution | How do the parts of the present design address it? |
| Reasoning | What matters when comparing solutions here? What made an attractive alternative unsuitable? |
| Limits | What remains uncertain, which compromises did we accept, and what could change the answer? |

Use these questions to investigate and explain. They impose no fields,
order or quota. Sometimes several options were adequate and an owner
preferred one. Say so. A convincing explanation invented afterwards can
misdirect a later designer. Distinguish a present justification from an
unknown original motivation.

For example, independent reviewers need isolation without paying for
cold builds on every review. Persistent slots address that difficulty.
If a future build cache serves disposable checkouts equally well, the
difficulty still matters even if retaining a slot ceases to be useful.
See `design@worktree-pool@slot-persistence`.

A principle needs enough explanation to recognise the problem and apply
the reasoning independently. Deeper experience can live in a design
subject where useful. An assumption can rule out a difficulty or state
a premise of the solution. Explain what degrades when it fails.

## Discover useful knowledge before classifying it

Begin with the problem and what we learned. What might a competent
contributor reasonably fail to anticipate? What consequence would that
have for their next change? This is a strong signal. Even a familiar
problem may have a hard-won resolution whose parts are difficult to
understand together. Decide what understanding should survive before
choosing its kind, home and form.

Resolving a problem and discovering knowledge about it are separate.
Investigate the symptom, how it arose, why that mechanism could cause
harm, where else the same reasoning might fail and whether a different
approach removes the difficulty. Follow productive questions as far as
they matter. Judge separately how far to investigate, what to repair now
and what to preserve. A narrow repair can leave a wider discovery.

The person who established a fact may now find it obvious. Independent
review should be particularly thorough about what another contributor
could miss. Include omissions that leave no edited design entry to inspect.

### Who recognises knowledge and who maintains the record?

Fold the judgement about what to preserve into design. Investigation
can establish and preserve a finding directly, even when the owner
only wanted an explanation. Consult design when a discovery exposes a
new engineering problem or changes our understanding of the resolution.
A repair during review can be such an occasion.

Q1035–1043 refine the earlier proposal to replace recording with
a maintenance reference. Keep the recording method alongside design
and investigation. It teaches ordinary cases and points to specialised
references for harder ones. See [the split and delivery trials](recording-tools.md).

### What should a future contributor have to reconstruct?

A successful reconstruction shows what one reviewer could establish
with the leads, time and attention available on this occasion. Even
reliably repeatable work can be worth saving every later contributor.
For example, we recovered the reason to explain citations before their
first use by comparing obsolete instructions and migration inventories.
A maintainer changing the introduction should be able to start with
that reasoning and examine whether it still holds.

Where practical, approach the resulting project before reading the
author's account. Notice which connections you had to make, where you
had to search and which clues made you suspect a constraint. Then look
for important discoveries in the work evidence that you never thought
to seek. A reader who already knows the answer can still identify which
steps another contributor would have to repeat.

Ground a request for documentation in a plausible future task. Explain
what someone could miss, misinterpret, struggle to piece together or
needlessly investigate again. Ask what would let them build on the
established result while checking that it still applies. A successful
cold reading alone cannot settle whether the record is adequate.

## Investigate before retiring

Find the difficulty the earlier choice addressed. Does it still arise?
Some difficulties came from procedures since removed. Others remain but
are minor, or another mechanism now handles them. Where a problem still
matters, compare the old response, alternatives and the consequences of
accepting the difficulty. Reconsider the premises and costs, including
what the old response itself made harder. Follow the reader or operation
through the replacement to check what actually survives.

For the primer example, compare the checker-model-in-primer subject in
crates/agent-skills/docs/design/project-configuration.md at v0.12.0 with
the session and setup inventories under crates/methodology/tests/baseline
in the parent of 25ec38900. The inventory test in tests/port.rs checked
that each decision identifier appeared. The reason for delivery before
first use was lost. Repeating that inventory alone would miss this failure.

An issue identifies something unresolved. A design subject can explain a
difficulty long after the issue closes. Investigate how the symptom arose,
including mismatched abstractions, conflicting priorities or an impractical
requirement. Separate how far to investigate, what to fix now and what
knowledge or outstanding work to preserve. A specific repair can be
appropriate while a broader explanation remains tentative.

## Evidence and questions for the first application

- A historical exercise with four readers and 178 entries gave widely
  different interpretations of a test about future work. See the writing
  decisions in `path@methodology@docs/grounding/workflow-experience.md`.
  Can we help readers notice valuable knowledge without a new eligibility test?
- Two thaum retrospectives reported repeated passes to uncover choices
  bundled together (one-decision-per-head in design-skill-and-heads.md
  at v0.12.0). Four audits found that independent reversal could split a
  rule from its own exception (head-split-by-independent-reversal in
  crates/agent-skills/docs/rejected.md). Could someone seeking either
  concern discover it and still recover the complete tradeoff?
- A comparison of old and new issues must distinguish planning a task
  from actually fixing a defect. Examine real closures. Where should a
  reader learn why a fix worked, and when is its commit enough?
- Test the method on its own rationale in the methodology component.
  Compare a problem that recurs under different solutions, one caused
  by a retired process and an ordinary local choice. Check what a reader
  could rediscover without us. The earlier observations identify risks,
  not a measured improvement from the proposed method.

Keep the general questions in `design@knowledge@preserving-understanding`
and `design@methodology@partition-by-argument` in view. Revisit the
recording method, principles, maintained rationale and issue guidance
together. Apply to touched subjects as we go.

## Compare two real closures

Both concern a failed attempt to add a worker checkout.

- In the parent of 1a88eac7c the defect report describes a failing
  post-checkout hook. Git could fail after registering a worktree. A
  retry could obscure the diagnostic, and a later take could treat a
  partial checkout as usable. That fix removed the worktree in the
  observed case. Today `design@worktree-pool@take-resets-slot` explains
  when to preserve and report it instead. A failed operation may have
  made changes, and a hook may have left work outside our disposal
  authority. Preserve the distinction even as cleanup changes.
- The task closed by 7361a1fa7 concerned a refusal before Git wrote into
  the reserved directory. Cleanup existed but a reviewer could remove
  it without failing the suite. A test and its commit can explain why
  we exercise the refusal. Does a separate subject add anything a reader
  changing slot reservation would otherwise miss?

These are candidate examples for discussion. The difference to examine
is what a later contributor needs to recognise about the next change.
Either issue could have exposed a wider design problem.

## Recognise areas independently of the current components

What must remain intelligible together if we replace the current solution?
Try that question during design. Then choose a home from the problem
a future contributor will bring. Our own shared design now starts at
`design-area@knowledge@project-knowledge`. For how to
teach this distinction see `design@methodology@recognising-design-areas`.

Apply the test in both directions. Design and the architecture reference
now compare a shared change and a local one. See
`design@methodology@component-cut-grounds`. The shared design includes
what a reader can recover through mechanical exploration. Query owns
how the answer is built. Keep the requirement and reason visible to
any future implementation.

The four crates now sit under Knowledge. Reconsidering the boundary between
Model and Check would need to account for Query's current ability to
depend on Model without also depending on Check and its handbook
dependency. Preserve the distinction between trusting a representation
and judging the content even if the code moves. See
`design@knowledge-architect@model-crate`.

### Recover shared reasons across the implementation

Read existing subjects from the perspectives of semantics, organisation,
exploration and integrity in `design-area@knowledge@project-knowledge`.
Keep these as questions to ask of the material. One explanation can
cover all four. Keep an algorithm's selection meaning and the reasons
for mechanical enforcement with the shared problem. Keep representations,
diagnostics and optimisations local when they preserve that meaning.

The first application, `design@knowledge@explicit-knowledge`,
distinguishes finding every subject from finding every declared warning.
Check what an outline includes before treating it as an inventory of warnings.

## Reports from this work

Early comparisons covered [what earned a record](material/recording/early-selection.md),
[splitting and grouping](material/recording/early-boundaries.md) and [closing issues and transferring knowledge](material/recording/early-closure.md).
The later reports challenge successive drafts from different perspectives.

| Question | Earlier practice | Reader experience | Record review |
| --- | --- | --- | --- |
| What should survive? | [Discovery](material/recording/discovery-history.md) | [Newcomer](material/recording/discovery-reader.md) | [Preservation](material/recording/discovery-record.md) |
| How should we explain it? | [Exposition](material/recording/exposition-history.md) | [Reading the method](material/recording/exposition-reader.md) | [Reasons](material/recording/exposition-record.md) |
| What belongs together? | [Boundaries](material/recording/exposition-boundary-history.md) | [Shared premises](material/recording/exposition-boundary-cold.md) | [Reasons](material/recording/exposition-boundary-record.md) |
| What should a citation convey? | [Routes](material/recording/exposition-routes-history.md) | [Following citations](material/recording/exposition-routes-cold.md) | [Reasons](material/recording/exposition-routes-record.md) |

### Reviewing the switch

The [independent comparison](material/recording/switch/knowledge.md)
found the subject identities, reading order, inherited introductions and
reliance endpoints intact. The original probes compare
[subjects](material/recording/switch/cmp.py),
[context](material/recording/switch/context.py) and
[remaining differences](material/recording/switch/residual.py).
They refer to the two revisions reviewed before any history rewrite.

The reviewer also followed the CLI README in a new project and lost
a handwritten assumption on regeneration. The notice on the file
could not compensate for instructions sending an author there.
We corrected the destination in the README and the heading level in
the recording method. Old directory entries now lead to declarations
in design. Inspect introductions separately when migrating. Ordinary
prose can carry important context without a recognisable marker.

The [correctness review](material/recording/switch/correctness.md)
also compared all reliance pairs. It reproduced three test failures
on the first conversion commit. We kept the typed misplaced-slug
diagnostic and gave it a design-specific repair. The full suite then
passed. The reviewer's mutation showed why generation must distinguish
an unreadable original from a missing file. Exercise that case directly.

The migration inventory describes work allowed to wait. It can miss
a blocking repair such as relocating an authored reading copy. Direct
the reader to check the selected tree for those repairs. Keep review
of legacy introductions with the contributor doing the migration.

### Follow up when we revisit the checker

A recognisable attempt at a declaration can still read as ordinary
prose. The review gives examples involving ordered lists, capitalisation
and indentation. Consider which near misses are unambiguous enough
to diagnose without treating ordinary examples as instructions. Keep
the accepted forms narrow. Check the effect of a second generator
claiming the same destination when revisiting extensions.

The new commits pass their individual checks. The current reader
rejects the earlier layouts throughout the branch. Revisit how to
judge the history before integration as agreed with the owner.
