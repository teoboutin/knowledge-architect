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
treatment of the variable. Why the check has to run in a hook at all is
a question of its own, answered in `design@check@staged-tree-source`.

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

## Organize by the question the reader brings `subject:subjects-follow-the-question-a-reader-brings`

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
suggests that the caller still needed the complete definition. The accounts of symbolic chains and
worktree HEADs then referred readers to each other. All of them went when
backups stopped depending on what else holds a commit, per `design@history@old-head-kept`.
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
`grounding@methodology@repeated-instructions-drifted-and-lost-conditions`. This was a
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

## Explain a consequential alternative with the choice `subject:rejected-alternatives-stand-beside-the-choice`

### An alternative recorded elsewhere can go unread

The owner reported that alternatives we had already rejected were often
missed in design sessions. They came back later, sometimes during the
review of a plan and sometimes after the work. The project then kept
rejected designs in a register of their own. Someone reading about a
choice had to follow a citation to learn that a comparison existed.
Keeping the two connected took rules about which side cites the other
and a check for alternatives nobody cited.

When we examined that register before retiring it, 206 of its 218 entries
were cited by a single design, principle or assumption (467cce38c). For
those, the register mostly separated two halves of one argument. Keeping
both parts together lets a reader challenge the decision without first
discovering a second register. The other twelve were shared. A project that still has such a
register should look at each explanation that cites an entry before it moves it. How the checker treats a file of such a register today is in
`design@model@no-mode-lets-old-records-pass`.

### What would bring the alternative back?

Explain what made it attractive, why it lost and what might change that
judgement. That someone rejected it says little by itself. A design
turned down for the cost of a cold build deserves another look when
builds become cheap. One turned down because it could destroy an
owner's work may not.

Make its status clear early in the passage. A well argued alternative
found through a search can pass for the current design. In a file of its own, the path showed the difference. Leave out
proposals nobody is likely to raise again. An inventory of every lost
argument would hide the few whose weakness took real work to find.

### When several choices draw on the same comparison

`design@worktree-pool@slot-persistence` explains why creating a checkout
for each review costs more than reusing one.
`design@worktree-pool@release-relinquishes-the-slot` meets the same
alternative while deciding what a release gives up. It says that a fresh
checkout would keep the guarantees and lose the incremental build, then
points to the first account. Link to the argument in this way and explain its effect on the
choice at hand. Give the comparison its own subject when it answers a
question readers pursue independently, including why the project has
deliberately done without something. Two choices using the same
observation can still argue different cases.

### What the search figures leave unanswered

In an inventory of 29 design searches in December 2026, reading the
alternatives next to selected decisions took about 5% of the words graded.
It led to 3 action verdicts among 985 alternatives. This measures one way
of selecting material. An explanation that stops someone proposing
a poor design leaves no verdict to count.

We gave up the ability to list every rejected alternative. See
`design@knowledge@heading-meanings` for why a special mark on such
passages did not earn its place. If contributors keep proposing designs
whose drawbacks are already explained beside the current choice, look
again at how they would discover that explanation.

## Preserve signs of silent failure `subject:warnings-for-failures-nobody-would-notice`

### Success can hide the failure

Suppose two machines check the same commit. Both pass and report
different numbers of files. The person who sees the difference may put it
down to local clutter. It could also mean that the machines examined
different documents, which would undermine
`design@model@git-supplies-the-walk`. A warning beside that design tells
the reader what the difference might mean and why to pursue it.

### Which failures deserve a warning?

A warning earns space when a plausible failure might otherwise go
unnoticed and someone who sees the sign could act on it. If a test or
an ordinary review would expose the failure, rely on that. An existing
defect or a worthwhile investigation belongs in an issue.

Two readings of our earlier practice support both halves of that advice.
One judged that about 45 of 64 standing warnings watched failures that
other procedures caught anyway. The other examined 49 occasions when a
warning had been acted on and judged that eight had needed it, or twelve
on a wider view. These are judgements after the fact, preserved in
`grounding@methodology@most-tripwires-were-judged-unneeded`. They suggest that most of
those warnings added little and that a few caught what nothing else would.

### Keep the warning as long as the premise

Earlier warnings expired after a set number of events such as commits or
releases.
A deadline can pass without giving the risk any opportunity to appear.
We retired the counting along with a separate register and its scheduled
inspections. Someone who meets the sign may never open the register, and
inspecting every warning costs more as they accumulate. Keep a warning
with the affected assumption or choice. Remove it when the premise goes away or something else reveals
the failure.

### The person who sees the sign may be looking elsewhere

End the heading with `tag:warning` so that a reader can list warnings
across components without opening every subject. That helps someone who
thinks to look. The reviewer of the record is asked to, for the components that changed. In the case recorded by ef3fede7b, an audit had split two
entries that their authors wrote while following the same rule about when
to split. Each correction looked like an ordinary success of the audit.
A warning led the project to ask whether the rule could be applied
consistently at all. Someone correcting entries has no obvious reason to
open the design of the rule.

Consider separately how the sign will reach someone during other work.
A project using our handbook may never see this record. If a method can
fail in its hands, teach the reader of the method what to notice. If the
meaning depends on seeing something twice, open an issue for the first
occurrence so that the second has something to join. How a reviewer could
notice a warning that a change removes remains open in
`issue@query@a-review-can-miss-a-removed-warning`.

## Preserve exact names where the spelling is evidence `subject:plain-text-exceptions`

A report explains that the checker overlooked a misspelt citation. An
editor tidying the document replaces it with the correct one. Every
reference now resolves and the report no longer shows the defect.

### Keep what the witness wrote

Use checked references for things the reader is meant to follow. A
specimen of a spelling, a reported diagnostic or someone's exact words
must keep the form under discussion. In one intake we found two sessions
that had altered a quotation from the owner to satisfy the checker. See
`grounding@methodology@misattributed-owner-words-and-conflicting-rules`. A reader of the altered
version could no longer tell what the owner had said.

Quotation marks let the checks on identifiers and on citations written
without backticks leave such text alone, as in
`design@check@quotation-read-by-no-id-lint`. A citation in backticks
still has to resolve there, so quote a broken one without them and say
that the original had them if it matters. The price of the exemption is
that a pointer in a quotation goes unchecked. If readers also need to
reach the target, cite it outside. To show a form without naming
anything, use a placeholder in angle brackets.

### When no checked form can express the pointer

An author may need to point to something the reference syntax cannot name,
such as a record in another project. See
`issue@check@cross-project-references`. Write the pointer in plain text
in the same paragraph as a checked reference to the issue describing the
missing form. The checker accepts reference-shaped text there.

The issue makes the exception recoverable. Its incoming references lead
to each place that used it, and closing the issue exposes them all for
repair. An explanation in a commit message would leave nothing to find.
A general marker for ignoring a finding would fit every finding and hide
the ones that matter. When a checked form does exist, use it, as in
`design@knowledge@plain-text-is-no-repair`.

## Keep decisive qualifications out of an issue's supplement `subject:an-issue-supplement-holds-what-no-verdict-needs`

### One issue serves two readers

Someone planning a change wants to know whether an issue affects it.
They may read a dozen before finding one that does. Someone repairing the
defect wants the commands, logs and measurements that reproduce it.
When we introduced the optional Supplement, about two thirds of the words
in our issues lay outside the passages explaining the problem, why it
mattered and what would resolve it (295007e2e).

The first reader can use `show --without-supplement`. It stops at the
Supplement and gives the number of words left out, the references they
contain and the command for reading everything. Ordinary `show` prints
the whole issue because the person repairing it needs the rest. See
`design@query@show-prints-whole-unless-asked-without-supplement`.

### What could reverse the reader's judgement?

Suppose a failure occurs only when a repository has a sparse checkout.
The steps for creating one can wait in the Supplement. The condition
cannot. Without it a reader may dismiss an issue that affects their work
or change a plan for one that does not. Keep anything capable of changing
that decision in the main account, including circumstances that should
bring someone back to the issue. A reader who stops early cannot know
which qualification they missed.

### Why leave the division to the author?

We considered a word limit on the main account and found no measurement
to set one. A long explanation can be necessary, and a short one can omit
the decisive condition. We kept the details in the same file so that an
issue remains one thing to move, cite and close. The Supplement comes
last because the shorter reading leaves out everything from its heading
to the end.
