# What future contributors need to understand

Goals tell contributors which outcomes matter. Design subjects explain
the difficulties they face in pursuing those outcomes. A reader changing
a solution needs to recognize the difficulty, find the relevant reasoning
and judge which parts still apply. The way the record is organized can
help or hinder each of those steps.

## Setting and reviewing goals `group:setting-and-reviewing-goals`

### Keep goals open to better ways of reaching them `##goal-one-meaning-any-breadth`

A goal tells the project what to preserve even if a better implementation
becomes available. The reason for caring can be as important as the
commitment itself. A rigid sentence limit encouraged long sentences.
Use headings and lists to make the owner's meaning explicit. Keep an
example in the goal when it prevents a material misreading. Otherwise a
reader may mistake an illustration for a required solution.
Component boundaries can change without changing the project's purposes.

### Separate the commitment from its test `##what-shows-a-goal-met-is-design`

An observable test often settles how the project currently judges
progress. Making that test part of the goal can exclude a better
solution that meets the same need differently. Ask whether the owner
would still require the property in that case. For the evidence behind
the distinction see `grounding@methodology@goal-evaluation`.

### Review purposes as a set `##review-goals-as-a-set`

Read the complete proposal against the owner's account and the work
it would guide. Earlier rounds kept finding defects in the previous
round's edits. Counting findings on old wording gave a useful diagnostic
but also encouraged rewriting goals as progressively more precise
specifications. Reopen a material ambiguity or missing purpose. Let
the owner judge the whole set without requiring a quota of clean rounds.

## Discovering valuable knowledge `group:discovering-valuable-knowledge`

### Recognize what another contributor could miss or have to rediscover `##recognise-valuable-knowledge`

#### Why discoveries seem obvious afterwards

A contributor who has just solved a problem can read the solution with
the benefit of everything learned along the way. A newcomer sees only
the result. The owner observed sessions overlooking consequential
discoveries while preserving choices as minor as the name of a helper.
Asking for an inventory of decisions makes those small choices easy to
find and can miss discoveries that led to no change at all.

#### When can a contributor recognise a discovery?

A correction during discussion makes the gap visible. What did the
owner know that made the earlier reading untenable? A contributor
can also learn something casually, without any disagreement. Which
machines operators share might seem obvious to the owner while
remaining invisible to everyone reading the repository.

A surprise in an investigation offers a similar opening. Capture the difference between
what we noticed and what we could establish while it is still possible
to test competing explanations. A reader who learns only that an import
failed and files were found afterwards might infer that the importer
left them there. An earlier run could explain them too.

What another contributor should inherit is a further judgement. The
questions can arise together and more than once. In particular a designer
can discover a missing premise by trying to explain the choice to the
next contributor. Waiting for a separate recording activity would lose
the opportunity to ask about it while alternatives are still open.

Investigation teaches how to notice these occasions and assess what
the evidence supports. Design draws on the same example to ask what
could change a future choice. A contributor using both chapters can
follow one discovery without reading the same table twice. Investigation
alone must still help someone preserve useful findings when there is
no change to design.

#### What a future task can reveal

Start with a future task. What would someone need to notice, understand
or establish to carry it out? Look back at surprises, assumptions the
owner supplied and explanations that took work to assemble. Decide what
understanding to carry forward before choosing its kind and home.
A helper's name is usually plain in the code. What a caller must know
to use it safely may be apparent only to the person who wrote it.

Consider a contributor changing cleanup after Git fails to add a worker
checkout. Discovering that a failing hook can leave a registered worktree
changes how they interpret the failure. Preserve that possibility and
its consequences where they will look for the cleanup contract. They can
then check how it applies to their revision. A test exercising cleanup
when Git created nothing may itself explain the separate behaviour it
protects. Both cases warrant attention even though only one may need
additional prose. See `design@worktree-pool@take-resets-slot` for the
distinction between a failed creation and a released slot.

#### Why give examples of value without an admission test?

A future task gives the writer a way to look for missing understanding.
It discriminates poorly as an admission rule. In a historical exercise,
almost any decision could govern future work under a broad reading.
The narrow reading left almost nothing to admit because designs awaiting
implementation already belonged in plans. See the writing decisions
in `grounding@methodology@workflow-probes`.

Recognition and orientation can matter even before a reader knows
which choice to question. Understanding and judgement can help them
interpret an unfamiliar tradeoff. Reuse saves repeated investigation.
Challenge lets them revisit the grounds when circumstances change.
One well placed explanation may do all six. Use the distinctions to
improve what a reader can recover. Requiring one example per benefit
would invite writers to invent applications or duplicate the account.

#### A discovery beyond the immediate question

Bound the investigation by the question that justified it. When the
work also establishes something useful for another purpose, judge the
discovery on its own merits. A survey of an external tool can uncover
a costly detail about another operation. Someone working on that
operation later could use the observation and its limits even if no
change to it is planned today. See `design@knowledge@preserving-understanding`
for the cost of making every reader establish the same fact again.

#### What independent review adds

A reviewer who reconstructs the explanation has evidence about the work
it took. Ask which clues made the problem visible and which steps a later
reader could avoid. Even a correct implementation can benefit from an
explanation established during review.

### What else needs attention when a passage changes? `##maintaining-affected-knowledge`

#### A reference can survive the loss of its premise

Changing a commitment into advice can leave the original identifier
and every incoming reference intact. Even a reader who checks that
the two passages concern the same task may miss the lost commitment.
In this project a principle about dividing work between tools and
agents was used to justify an obligation to ship a command. The
obligation came from an earlier goal. See the change “Adopt the revised
foundations and reconnect dependent decisions” and its parent.

A tool can help a contributor find the passages to read. A rewrite
can also eliminate the occasion to see those passages at all. Make
checking the consequences a responsibility from the start of the
recording method, before an author may have discarded the original
passage or its identity. Teach the technique beside citation maintenance.

#### Follow the inference

Compare the conclusions warranted by the two accounts. If the change
affects what a caller can assume, follow that assumption into the code,
tests and other arguments, even outside the component. A correction
of spelling may leave the meaning clear without further investigation.
A change of authority may require finding uses that never cited the
source. A requirement to edit every citing passage would obscure this
distinction. See `design@knowledge@citation-purpose` for other reasons
to keep a link.

### Preserve the reasoning that actually informed a choice `##grounds-for-a-choice`

#### How a plausible reason can mislead

The owner reports a particular risk when implementation settles a choice
left open in discussion. Asked afterwards for an argument, a contributor
can supply the first plausible one. The next reader may infer that someone
examined competing options and ruled them out. They may keep a weak
solution or reverse a sound one when that invented premise changes.

For example, knowing that callers can bypass command-line parsing explains
why invalid inputs need attention beyond the parser. It leaves open
whether the domain should make invalid combinations unrepresentable or
reject them at run time. Evidence for the first conclusion cannot settle
the second. See `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`.

#### What an approval establishes

An owner may agree to try an approach while remaining unconvinced by
the proposed explanation. Recording that explanation as the owner's
preference can discourage reconsideration. Compare an attribution
with the question as well as the reply. A short answer can depend
entirely on the conditions in the question.

In this project a paraphrase turned an objection to reporting small
additions into an account of what the owner had observed across
sessions. The correction at d203dbcbc restores the request to look
for omissions. The distinction matters to someone deciding whether
the practical effect of reporting those additions is already known.

#### Distinguishing original grounds from a new justification

Capture what mattered while the choice is open. Distinguish an owner
preference, an examined tradeoff, a tie and a question nobody considered.
Challenge a consequential choice made during implementation. If the
original grounds are unknown, explain what supports the choice today
and what remains uncertain. A plausible new argument can justify
retaining it today without establishing why it was first made.

Keep intended future behaviour in the plan until the tree supports the
claim. When an existing account conflicts with the implementation,
investigate which side needs correction.

## Organizing explanations for readers `group:organizing-explanations-for-readers`

### Recognise an area before assigning it a home `##recognising-design-areas`

A discussion can establish a body of knowledge before anyone knows
how to implement the solution. Starting with a list of components can
hide it. Here the reasons for giving a group an identifier ended up
beside the checker rule. A contributor redesigning how people refer
to knowledge could miss the reason entirely. See
`design@knowledge@design-navigation`.

During design, look for questions that depend on the same concepts and
ask which would survive replacing the implementation. This can reveal a
wider problem while the owner can still help solve it. When preserving
the result, try to find it from the question a future reader would bring.
This second test can lead to extending an existing area, grouping related
subjects within it or giving a new area a place in the map.

#### Why consider component boundaries separately?

One component can accumulate several independent responsibilities.
Several components can contribute to one outcome. Filing every account
where the code changed would obscure both possibilities. Where the
responsibility itself is shared, keep the account at the common scope
and show each contributor the local consequences. Choosing a home
requires no corresponding change to the code.

### How can a reader understand a design well enough to replace it? `##explaining-design`

An accurate description of a procedure can still leave its reader
unable to tell what would break if they removed it. A writer who
knows the answer can miss the gap. Try explaining a replacement.
Which consequences must it address? Which properties can it change?
Use the answers to find missing parts of the explanation in
`design@knowledge@design-subjects`.

#### Different questions can lead to different causes

A contributor diagnosing a failed checkout may recognise the second
error about an existing directory. To understand why it obscures the
first error, follow registration, hook failure and retry. To decide
whether removal is safe, ask who could have changed the checkout and
whether they relinquished that work. The cleanup in 1a88eac7c
treated the checkout as the operation's own creation. The review
reported at 1e0271968 exposed what this missed. The hook can leave
work of its own. See `design@worktree-pool@take-resets-slot` for the
resulting distinction.

The manifestation helps someone recognise the problem. A mechanism
connects events to consequences. Which mechanism matters depends on
the change under consideration. Investigating a root cause can help
choose a remedy. Demanding a single cause in every account could
hide another mechanism or invite a guess where the evidence ends.

#### Let the reader's question determine the order

A common question can explain an apparent exception. Dropping
repository overrides and keeping the commit's index look inconsistent
until a reader asks which tree the checker must judge. The observations
in `design@git@index-file-variable-kept` identify the index. To check
the consequence, we changed a tracked file named tracked without
staging it. During a commit with the -a option under Git 2.53.0, the
pre-commit hook ran `git show :tracked` with and without GIT_INDEX_FILE.
Only the first reading matched the new commit. This explains the
treatment of the variable. Why the owner required hook support
remains open. See
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook`.

Git gives readers a familiar tool even when they have never written
a hook. Teaching only failure cases could lead writers to invent a
defect to justify a new capability. In a hypothetical example,
an experimenter comparing response times can start with the event
the curves should align on. That use explains
the display choice. A second use, comparison with an instrument log,
explains why the original clock matters too.

The handbook separates what might need explanation from where to
begin. Treating the concepts as required headings would obscure these
different routes. Headings that name the actual distinction let someone
scanning an outline anticipate the argument. A familiar label such as
“Limits” can be clearer when the surrounding title already supplies
the context. A question can identify the subject without pretending
its answer fits in the title. Check what someone reading the outline
alone could wrongly infer. When revising prose, compare accounts for
changes in the argument, especially accepted costs and qualifications
a simpler narrative could hide.

### Organize by the question the reader brings `##partition-by-argument`

Try reading a proposed explanation from a search result. Can a reader
weigh the tradeoff, or would they first have to discover which other
result holds the decisive objection? Try the reverse too. Could a reader
use one answer without learning the others? These questions help a writer
find the boundaries of `design@knowledge@design-subjects`.

#### Why examine choices separately even when explaining them together?

At f0b9e729c a review separated three arguments about what keeps a
commit reachable after cleanup because each defeated a different
alternative. The commit says the sole caller kept
its citation to the entry stating the whole set of holders. This
suggests that the caller still needed the complete definition. Today the accounts of symbolic chains and
worktree HEADs refer readers to each other. See
`design@history@a-holder-reaches-the-commits-through-no-backup-ref`
and `design@history@a-worktree-head-holds-a-backup-ref-s-commits`.
An argument for counting a detached HEAD leaves open whether a
prunable worktree qualifies. Scrutinise both choices. A finding that
one lacks support calls for better grounds. Consider separately whether
another address would help anyone use them.

The recording method invites authors to try a citation in a sentence.
That gives the reader a purpose against which to judge completeness.
Try a different caller before settling on a broad subject. For example,
the model and query records cite `design@knowledge@design-navigation`
for different reasons. Someone implementing name checks can use the
reason for a shared namespace independently of how search presents
surrounding context. These examples illustrate choices an author can
make even before a first citation exists.

#### Why allow different accounts of the same premise?

Two readers might each need a fact in a different explanation.
Moving it to an introduction can obscure its local significance and
deliver it to everyone else as well. The recording method asks authors
to imagine replacing a solution and correcting a premise separately.
This exposes the difference in `design@knowledge@shared-premises`.
A disposable checkout illustrates the other direction. Repeating
why a reproducer might disappear exposes a real dependency on policy.
Copying the directory layout adds a new way to become wrong.

A review can discover a missing argument without needing another
subject. Likewise a change can expose an awkward boundary. A rule
whose exceptions keep getting missed during revisions may belong
with them. Reversing an exception separately is possible even when
the rule would mislead a reader without it. Use the edit as a clue
to what a reader needs together.

#### When readers need the same standard

An inventory at eee5176f reported nine inconsistencies across about
ten texts. An author could supply a measurement and still fail review
because only the reviewer expected the reproducing command. See
“Partial explanations and shared wording” in
`grounding@methodology@shared-wording`. This was a
judgement about earlier instructions. It illustrates how a disagreement
can arise even when each participant reads just one version.

The former issue on reversal repairs, removed at 1c50685b4, reports
ten lines about missed repairs caught before merge in an intake of
79 retrospective files. These counts describe older instructions.
They give reason to look beyond explicit citations when correcting a
premise. They cannot estimate how often today's explanations drift.
We accept the risk for local explanations where a pointer alone would
leave readers unable to judge the consequence. For readers applying
the same requirement, divergence can give two answers to the very
question they need settled alike.

Maintaining one standard reduces divergence. Delivering it several
times has a separate cost in attention, sometimes justified when
activities start independently. A summary can help someone decide
what to consult. A paraphrase everyone must verify by immediately
reading the original can cost both readings without helping either.
Teach authors to check what actually reaches each reader. A shared
standard can still need different examples for writing and reviewing.
At 345057b43 the owner wanted an instruction available at each act
it governs. That remains useful when the reader would otherwise
miss it. It also explains why counting repetitions alone cannot
settle a delivery question.

### Explain a consequential alternative with the choice `##rejected-citation-direction`

Explain what made the alternative attractive, why it lost and what
might change that judgement. Keeping both parts together lets a reader challenge the decision
without first discovering a second register. In the 2026-12-10 inventory
of 29 design searches, grading neighbouring alternatives accounted for
about 5% of the words graded and 3 action verdicts among 985 alternatives.
This measures one selection method. It says little about the value of
explaining an alternative to someone reconsidering the choice. When several choices use the same comparison, link to the argument
from the other uses. It can stay with the choice that explains it
unless the comparison answers a question readers pursue independently.
Two choices using the same observation can still argue different cases.

### Preserve signs of silent failure `##tripwire-admission-test`

A warning earns space when a plausible failure might otherwise go
unnoticed and a reader can act on its signal. Keep it with the affected
assumption or choice. Earlier watches often duplicated ordinary checks.
An arbitrary release horizon could expire without any opportunity to
observe the risk. An existing defect or a worthwhile investigation
belongs in an issue.

### Preserve exact names where the spelling is evidence `##plain-text-exceptions`

Use checked references for dependencies. A specimen of a spelling or a reported diagnostic
must keep the form under discussion. Replacing the specimen with a resolving reference
can erase the defect it demonstrates. Keep such examples distinguishable from routing.

### Keep the issue's verdict evidence before its supplement `##an-issue-supplement-holds-what-no-verdict-needs`

Searches can read many issues before deciding which bear on the task. Reproduction details
can wait until repair. A qualification capable of reversing a verdict must stay in the
main text, because a reader deciding whether to open the supplement otherwise misses it.
