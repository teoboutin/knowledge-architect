# Reading and maintaining explanations

## Let the record grow without losing the premises of an explanation `subject:design-navigation`

Contributors may enter through a map, a direct citation or an assignment
partway through a document. A reader starting at the third subject can
miss a qualification obvious to someone who started at the top. Copying
it into every subject makes it easy to leave one copy wrong.

| Scope | What readers can expect |
| --- | --- |
| Register | A map introducing the collection and directing readers to its areas |
| Area | A shared concern, divided into subareas or explained by subjects in one file |
| Subject | An explanation including the premises and consequences readers need locally |
| Internal heading | A landmark within that explanation |

Put a qualification needed throughout an area in its introduction so
each reader receives it. When only particular arguments need the fact,
keep its relevant conditions with them. We accept some risk of missed
updates to keep those explanations usable separately.

Introductions orient readers entering the collection and supply
conventions needed across it. Each addition reaches even those who
came for an unrelated subject. Two uses of a fact in a large area
give little reason by themselves to put it in every reader's path.
An introduction can state a conclusion needed throughout and lead to
a subject where readers can challenge its grounds. See
`design@knowledge@shared-premises` for what connects the local uses.

### When a topic outgrows its file

Consider a scientific project explaining numerical methods to its
contributors. Different solvers may each need a section on validation.
A global name for every such area would force writers to repeat the
solver name. Let an area in a subject register take its identity
from its full path within the register. Use a distinct citation kind
for areas so a reader can tell whether a reference points to an
explanation or to a collection.

When a file grows, turn it into a directory of the same name. Keep
the common context in its map and give the narrower topics their
own files. The citation to the area still leads to the same topic.
Keep each subject's identifier independent of the path. Review the
premises a relocated explanation now inherits even if every citation
still resolves.

Reserve a material directory for supporting data at each level.
A raw survey can contain examples of invalid citations or claims we
have since corrected. Readers need to verify where that evidence lives
without interpreting its contents as part of the maintained record.

### What a reader needs when entering partway through

Someone following a citation already has a reason to read one explanation.
Requiring them to open the whole map to find its qualifications makes
even a precise citation an unreliable way to deliver knowledge. Giving
them all the navigation on every lookup makes the explanation harder
to find. An investigator starting midway through an assignment may
also lack the conventions for interpreting the collection. Delivering
those once to a different investigator cannot help this one.

| Starting point | Context to recover |
| --- | --- |
| Discover a register | Its opening, map location and organised inventory, including areas with no subjects yet |
| Open an area | The register opening and introductions to its ancestors, then the area's own text |
| Follow a subject citation | The register opening and enclosing area titles and introductions, with a route to the map |
| Receive a portion of the design | The register opening and all applicable area introductions once per reader, with a route to the map |

The surroundings qualify the selected explanation. Receiving an area
introduction does not imply an assignment to investigate every subject
in that area. See `design@query@register-partitions` for how the
selection and accompanying material travel together.

### What establishes reading order?

If mentioning an area made it a navigation entry, a suggestion to
consult that area in the opening could silently cut off later premises,
move the area ahead of its neighbours and disguise its absence from
the map. The same citation can legitimately occur many times in prose.

Give placement a distinct meaning. Begin one bullet per area with its
typed citation. These bullets establish the order. The first such row
or level-two heading ends the opening. A second row leaves readers
guessing which position the author intended. Check for both omissions
and duplicates against the actual areas. Fenced examples demonstrate
the form without declaring an order.

### Why make room before the record grows?

The owner observed that agents often keep extending a single file.
Making room for a new area would first require reorganising the old
material, work easily judged outside the task. Begin design in a
directory so adding an area takes a new document and a map entry.
This removes an obstacle to subdivision. A directory can still contain
one unwieldy file.

### Why use the complete area path?

A reader should be able to take the citation straight to the query
tool without reconstructing the surrounding context. Naming a collection
in the map already gives it a usable address. An author who needs to
cite it later can do so without first editing an unrelated document.

The former group heading supplied another named subdivision inside a
file. It needed separate rules for identity, introductions and navigation
yet offered no next step when the group itself grew. Recursive areas
give the same choice at every depth. A move across parents can require
repairing area citations. Subject identities remain independent of that
choice because readers often need the explanation wherever it now lives.

## Where should a new contributor start looking? `subject:project-map`

A contributor familiar with the project can usually name the part that
owns a problem and distinguish it from its neighbours. Each new session
would otherwise have to reconstruct this familiarity. Even a cheap lookup
has to occur to the reader first. Missing a shared requirement can leave
an apparently sound local repair at odds with the rest of the project.

### What the project must explain

Keep a short purpose beside each component directory and each named
location in the manifest. Ask what would make a reader choose this one
over a neighbour. For instance, knowing that two components handle
references leaves open which one decides what a reference means and
which one implements resolution.

A package summary addresses potential users and some components have
no package. A register introduction may need to explain how to read a
collection. Keeping this orientation with the declaration makes it
available even during repair of the record. Require it when adding a
component so later readers need not reconstruct it. The checker can
detect an omission. Only a reader can judge whether the distinction
helps. Let the project introduction explain the implicit root.

### How can a newcomer recognise an unfamiliar kind of knowledge?

A project can maintain a body of knowledge independently of any
implementation. An artist and a developer can agree how a game should
feel even before the movement code exists. The map can tell someone
where the game design lives, but the reader comparing two control
schemes may never have thought to look for that collection.

Let a project supply the question its readers would recognise beside
the register declaration. An occasion to reconsider the answer can
help too. Requiring one invites an invented rule for collections that
have no common trigger. Derive routes from the declared attachments.
Keep one row per kind so a new component cannot multiply every shared
question. Give a direct route even before the first entry exists.
For an unattached register there is no destination to advertise.

### What containment tells the reader

Show each component beneath the nearest component enclosing its path.
An ordinary directory in between carries no such claim. Preserve
declaration order among siblings so the project can put related
concerns together. A flat list suffices for a single level below the
root. List locations separately with the registers they carry.

Look to the parent when a local choice might reflect a shared constraint.
A sibling can reveal how that constraint plays out elsewhere. This is
a way to find an explanation. Nesting alone establishes neither a
dependency nor an obligation to read every sibling.

### When to deliver it

Generate the map in AGENTS.md so the reader can choose where to begin
even before building the project. Give the same orientation in the
anchor inventory alongside the actual register homes. Keep changing
inventories such as open plans in the command. Otherwise opening a
plan would require refreshing instructions for every contributor.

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
