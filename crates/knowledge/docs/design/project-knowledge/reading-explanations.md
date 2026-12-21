# Reading and maintaining explanations

## What connects explanations that use the same premise? `subject:shared-premises`

A contributor replacing one solution may remove the only account of
a fact still needed elsewhere. This can happen when we ask the first
subject to mention the fact to maintain it for everyone. It also makes
a search for consequences of changing that solution lead to apparently
dependent choices that never relied on it.

### What would make the reasoning fail?

Suppose two tools with independent policies both account for the
expiry of reflog entries. Replacing the recovery mechanism can leave
the cleanup argument intact. Discovering that we misunderstood expiry
can undermine both. Distinguish a dependency on a project's chosen
solution from separate uses of the same evidence. If cleanup also
promises to honour a recovery policy, that promise supplies a real
dependency even if the two explanations use entirely different words.

Our own case illustrates that second arrangement.
`design@history@no-reflog-entry-holds-a-backup-ref-s-commits`
explicitly relies on `design@history@old-head-kept`. Recovery solely
through a reflog counts as loss under the project's policy. The owner
also reported difficulty recovering commits that way. Expiry alone
would give an incomplete account of our reasons.

Preserve a shared investigation when its evidence, scope or cost of
rediscovery warrants it. Give readers a route to those grounds from
the applications. A second mention alone establishes neither the need
for a separate account nor a direction of reliance between applications.

### How can repeated explanations remain reliable?

The owner wanted room to present a fact differently when that makes
each application clearer. A pointer alone can leave a reader to
reconstruct the argument. Local accounts can save that work. They also leave more
places where a correction could be missed. The risk is greatest when
an editor would otherwise have no reason to revisit the second use.
Even for a fact that is easy to look up, a shared account may earn its
place by helping editors find consequential uses.

A reference helps locate a use when a premise changes. It can still
resolve after an exception has invalidated the inference beside it.
Even if we added a check for verbatim quotations, it could match
unchanged words while missing a new qualification elsewhere. On revision
follow the uses and examine their conclusions. Look for implications in other words and for
uncited uses as well. See `design@knowledge@direct-reliance`
for what an incoming reference can establish.

## Which distinctions should the model carry? `subject:choosing-structure`

A contributor who has identified a dependency can name it once.
That lets later readers retrieve the affected arguments together.
A declaration that the contributor examined all dependencies would
also be easy to collect. It would leave each reader to rediscover
which dependencies mattered and give them little help finding omissions.

### Structure knowledge where it helps people exercise judgement `principle:structure-for-judgement`

Before requiring a field, classification or relationship, try using
it. What could a reader discover, compare or check? What could they
miss without it? What would a mistaken declaration lead them to believe?
For a relationship, try starting from each end.

Count the choices each contributor and reviewer must remember to make
across a whole task. Even easy judgements compete for attention. Where
a convention can prevent a mistake or make it detectable, weigh the
saving across later uses against the work of maintaining the structure.

Include the effect on what people think to record. An empty register
can help a newcomer recognise a kind of knowledge worth preserving
and see where to put it. Leave authors room to organise an explanation
around the problem their readers need to understand.

### Does a reader need to address this part independently?

A reference to a numbered instruction can silently change meaning
when someone inserts a step. Giving every step a stable identity would
let a reference survive renumbering. Authors would have to maintain
those identities through edits, splits and combinations. Try reading the step apart from the method.
If the reader needs the surrounding conditions anyway, keeping the
instructions together can remove the need for the reference.

A warning illustrates another possibility. A tool can select the
subject by a marked passage while readers cite the whole explanation.
See `design@knowledge@explicit-knowledge`.

## What can a reader infer from the absence of a match? `subject:explicit-knowledge`

A reader looking for a warning might find a heading about a migration
that lost citations. The same words could introduce a historical account,
a condition worth monitoring today, or both. Searching the words can
find candidates. To select a meaning reliably, give authors a way to
declare it.

### When readers need every item

A contributor assigning design subjects to investigators expects the
selection to include even a subject whose author forgot to identify it.
Recognise the subject by its heading level independently of its slug.
Otherwise the same omission could hide it from the inventory and the
check intended to catch it. Keep the observed subject visible for repair.
Require an unambiguous identity before using it to assign work. See
`design@model@an-entry-is-a-heading-at-the-register-level` and
`design@query@register-partitions`.

### When authors choose what to signal

An author can mark an internal heading as a warning or an alternative.
A warning calls attention to a sign that could undermine the design even
when ordinary checks succeed. An alternative helps someone reopening a
choice find a competing approach and the grounds for deciding between
them. A reader can use either distinction without requiring every subject
to contain both kinds of reasoning.

Before introducing a classification, identify what a reader could ask
a tool to recover or check with it. For instance, a maintainer questioning
a premise can look for warnings. A designer exploring which reasoning
applies across the project can retrieve principles. Recognition and
judgement both help explain the value of recording a hazard, but which passages serve those
purposes depends on the reader and task. We have no corresponding use
for classifying passages by those benefits. Asking writers to do so
would add work and suggest a precision the labels cannot support.

Use a controlled vocabulary so authors and tools can agree on the
question a tag answers. An unrecognised spelling would otherwise look
like an absence. Each heading carries its own declarations. A parent can
give a match context without classifying every child the same way.

Select by the marked heading, read and cite by subject. Show which
headings matched and return the explanation once even when several
match. This keeps the premises and qualifications available and lets
authors reorganise the explanation without breaking citations. An empty
selection can establish at most that no matching declaration was found
in the material examined. A design may still carry an unrecognised risk.

### Define simple conventions for the knowledge tools must recognise `principle:conventions-for-modelled-knowledge`

Start with what the author needs to express. For a distinction the
model already carries, choose a spelling that tells a reader what
was declared and lets a tool recover it reliably. Try reading a
citation away from its source. Can someone identify the target and
its provenance and use the citation directly for lookup?

We can require a single spelling when alternatives express the same
thing. Each additional form needs consistent interpretation wherever
we check, retrieve or present that knowledge. Reconsider a restriction
when it prevents useful expression or makes ordinary work needlessly
difficult. Leave unrelated presentation choices to the author.

Where a plausible spelling would silently lose the relationship,
check whether we can recognise the attempt reliably and suggest
the accepted form. Try the same spelling in ordinary prose and in
examples of another project's notation before deciding to report it.

### Why check the declaration?

Asking every successive reader to notice a malformed declaration
defeats the purpose of relying on selection. A reviewer given only
matching subjects may never see the author’s attempt. Check the form
where the record is written. When reserved syntax makes an attempted
declaration recognisable in a position where it has no effect, point
the author to that site. A tag before a heading title, for example,
can look convincing to a reader while going missing from every search.
Ordinary prose can still discuss the syntax. Leave the significance of the observation,
the soundness of the argument and the possibility of missing knowledge
to readers able to investigate them. See `design@check@meaning-of-a-pass`
for the scope of a check.
