# Organizing explanations for readers

## Recognise an area before assigning it a home `subject:recognising-design-areas`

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

### Why consider component boundaries separately?

One component can accumulate several independent responsibilities.
Several components can contribute to one outcome. Filing every account
where the code changed would obscure both possibilities. Where the
responsibility itself is shared, keep the account at the common scope
and show each contributor the local consequences. Choosing a home
requires no corresponding change to the code.

## How can a reader understand a design well enough to replace it? `subject:explaining-design`

An accurate description of a procedure can still leave its reader
unable to tell what would break if they removed it. A writer who
knows the answer can miss the gap. Try explaining a replacement.
Which consequences must it address? Which properties can it change?
Use the answers to find missing parts of the explanation in
`design@knowledge@design-subjects`.

### Different questions can lead to different causes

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

### Let the reader's question determine the order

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

## Organize by the question the reader brings `subject:partition-by-argument`

Try reading a proposed explanation from a search result. Can a reader
weigh the tradeoff, or would they first have to discover which other
result holds the decisive objection? Try the reverse too. Could a reader
use one answer without learning the others? These questions help a writer
find the boundaries of `design@knowledge@design-subjects`.

### Why examine choices separately even when explaining them together?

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
the model and query records once cited the same explanation for
different reasons. Someone implementing name checks needs the rules
of identity in `design@knowledge@design-navigation`. Someone presenting
a search result needs `design@knowledge@reading-in-context` even if
the rules of identity stay unchanged. These examples illustrate choices an author can
make even before a first citation exists.

### Why allow different accounts of the same premise?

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

### When readers need the same standard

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

## Explain a consequential alternative with the choice `subject:rejected-citation-direction`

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

## Preserve signs of silent failure `subject:tripwire-admission-test`

A warning earns space when a plausible failure might otherwise go
unnoticed and a reader can act on its signal. Keep it with the affected
assumption or choice. Earlier watches often duplicated ordinary checks.
An arbitrary release horizon could expire without any opportunity to
observe the risk. An existing defect or a worthwhile investigation
belongs in an issue.

## Preserve exact names where the spelling is evidence `subject:plain-text-exceptions`

Use checked references for dependencies. A specimen of a spelling or a reported diagnostic
must keep the form under discussion. Replacing the specimen with a resolving reference
can erase the defect it demonstrates. Keep such examples distinguishable from routing.

## Keep the issue's verdict evidence before its supplement `subject:an-issue-supplement-holds-what-no-verdict-needs`

Searches can read many issues before deciding which bear on the task. Reproduction details
can wait until repair. A qualification capable of reversing a verdict must stay in the
main text, because a reader deciding whether to open the supplement otherwise misses it.
