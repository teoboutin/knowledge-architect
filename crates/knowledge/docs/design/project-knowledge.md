# Project knowledge

A contributor replacing a solution needs to discover which problems it
solves, what others have already established and which conclusions might
change. The organisation of the record determines how much of that
understanding survives the replacement.

Design how people and tools can structure, interpret and explore
knowledge together. A reader following a citation needs the same
premises whether arriving through a command, an investigator's brief
or a future graphical view. Keep the reason for delivering those
premises here so a new reader implementation can recover it.

Consider four perspectives on a design. A single problem can involve
all four. Keep the explanation together when separating them would
hide why a distinction matters.

| Perspective | Question | Example |
| --- | --- | --- |
| Semantics | What does the author assert? | A warning identifies an observation that could overturn a premise. |
| Organisation | Where can a reader find it in context? | The warning belongs inside the subject it qualifies. |
| Exploration | What should a reader recover from an operation? | A warning search should identify the matched heading and lead to the whole explanation. |
| Integrity | What must be checked mechanically, why, and what judgement remains? | An unknown tag can silently defeat selection. Checking the spelling cannot establish whether the risk is credible. |

Keep the design of an exploration algorithm here when the choice affects
what readers can infer from the answer. For example, following only
declared dependencies answers a different question from following every
citation. An optimisation that preserves the answer can be explained
with the implementation. Likewise, keep the reason a property needs
mechanical enforcement here even if several tools could enforce it.

| Question a maintainer brings | Where to follow it |
| --- | --- |
| What does a record mean? What should an exploration reveal? Which distinctions must a tool be able to check? | This area |
| How can contributors recognise knowledge, interpret it in their work and exercise the judgement a check leaves open? | `design-area@methodology@project-knowledge` |
| How do we represent what we read, including incomplete or ambiguous material? | `register@model@design` |
| How does a query select, assemble and present an answer from that representation? | `register@query@design` |
| How are violations detected and reported and repairs offered? | `register@check@design` |

For a choice that spans several rows, keep the problem and its reasoning
together where a replacement would have to answer the same question.
Follow the local consequences into the affected tools and methods.

## Reading and maintaining explanations `group:reading-explanations`

### What understanding should survive a change of contributor? `##preserving-understanding`

A contributor can inherit working software without inheriting the
experience that went into it. There are two ways the project pays for
that gap.

| Cost | What happens on a later task |
| --- | --- |
| Loss of understanding | Someone overlooks a constraint or invents a plausible explanation and changes the wrong thing. |
| Repeated acquisition | Someone reaches the right conclusion after doing work that every subsequent reader may have to repeat. |

For example, someone might infer that we keep issues in the repository
because we lack a suitable issue tracker. Finding a better tracker would
settle that concern. It would leave us with another service to manage
and could make the record harder to search alongside the code or consult
offline. Looking at the files cannot establish which considerations
mattered to the owner.

#### A contributor may start without any knowledge of earlier sessions `assumption:no-prior-context`

A new agent can arrive with no prior conversation. Even an owner
returning to one of several large projects can forget circumstances
they once took for granted.

If understanding a standing commitment requires finding a previous
participant or a private exchange, examine what the project record
lacks or makes difficult to find. Account for this when deciding what
to give a newcomer, what a plan must explain and what to preserve
after the work. An earlier exchange can still help investigate how
a commitment came about.

#### Preserve what helps a future contributor decide

Start with a judgement a future contributor will face. What would help
them notice a constraint, distinguish alternatives or avoid repeating
an investigation? Weigh what they could miss and the effort of
rediscovery, even if they could reliably reach the same conclusion.

Preserve what determined a consequential choice and why. Try explaining
the same result from a different premise. Would the two explanations
lead to different choices if circumstances changed? Make clear what
actually mattered and what remains open so readers can challenge the
choice without inheriting an unintended constraint.

For an implementation fact, ask what would lead a reader to check it
and where they could do so. Sometimes the most useful knowledge to
preserve is why the fact matters and how to verify it.

#### What may a reader rely on?

One observation can serve three purposes. Consider measurements made
while choosing an import strategy.

| Use | What a reader comes to recover | What could go wrong |
| --- | --- | --- |
| Working document | Which strategies are under consideration, what the trials suggest and which choices are settled | An early guess about the bottleneck passes for a conclusion. |
| Maintained project record | Under which conditions a limit holds and how it affects the present design | Someone has to reconstruct the limit from trial notes or treats a planned improvement as available. |
| Historical material | Which result prompted the team to change direction and what was known at the time | A later correction erases the clue to how a misunderstanding arose. |

The same distinction helps a writer choose a destination and an
investigator choose a starting point. Writing down an incomplete
explanation can itself help someone notice a mistake and challenge
it. Requiring every working note to meet the standard for maintained
knowledge would discourage exposing just those gaps.

These uses can overlap. An issue can maintain an unresolved observation
with a tentative explanation. A historical copy of a plan can preserve
an error that the live plan should correct. Neither the file's location
nor its age establishes the truth of a claim. A finding can enter the
maintained record directly. Requiring a plan and an archive for every
finding would make preservation depend on the scale of the undertaking.

#### Which details carry a commitment?

A failing test, an unusable example in a guide or a plan sketch that
cannot work exposes a discrepancy. Making the software match the text
can turn an incidental choice into a public interface. Changing the
text to match the software can hide the loss of a promise.

Recover what the example was meant to establish. Which details did
the project ask people to rely on? A plan may settle the identity of
the result while illustrating one possible command spelling. A published
guide may have given users good reason to rely on that exact spelling.
A test can pin either detail. Its failure shows which expectation the
change violated. Whether that expectation should govern the repair
depends on the commitment and what people rely on in practice.

#### What should remain available with a revision?

Keep the explanation recoverable with the version it describes. A
reader investigating an older release needs the premises that applied
then. Preserve evidence of how the discussion unfolded separately when
it has continuing investigative value. A transcript can help explain
how a misunderstanding arose even after the maintained account has
been corrected.

For ways to notice what has become obvious to the person who did the
work, see `design@methodology@recognise-valuable-knowledge`.

### Why did a contributor miss something the project knew? `##where-knowledge-was-lost`

Suppose an implementation overlooks an operating limit. Adding the
limit to a second document could help a reader who never encountered
the first one. It also creates another place to keep current. If the
reader saw the limit and misunderstood its scope, the same words in
a second place could reinforce the mistake.

#### Trace where relevant knowledge was lost `principle:trace-knowledge-loss`

When a contributor overlooks a constraint, follow it from its source
to the decision. Try this for both project knowledge and the methods
we teach. Establish where the evidence runs out before choosing a repair.

| Possible gap | What to investigate |
| --- | --- |
| Recording | Where could someone have learnt the constraint at the time? Did anyone write it down? |
| Representation | Could the model recognise the passage as the kind of knowledge the reader sought? |
| Discovery | Would the search or handbook pointer lead someone who knew only the problem to that passage? |
| Delivery | What reached this contributor before the choice? Compare the actual brief or exchange with the available material. |
| Interpretation | What did the reader understand the passage to mean in this situation? |
| Application | If the reader understood it, what competing demands or practical obstacles affected their choice? Was departing from it justified? |

When designing a selection tool, identify what it cannot see. Give
readers a route beyond its results. An author and an independent
reviewer starting from the same selection can share the same omission.

#### How can we distinguish possible causes?

Find a point where two explanations predict different observations.
If a worker missed a warning, inspect the source at the revision it
used. Can a query recover the warning? Did the actual assignment
include the result or a way to discover it? A successful lookup now
can demonstrate a route without establishing who took it then.

Several gaps can coexist. Repairing a missing declaration can make
the warning discoverable while leaving the reader without a reason
to look. Try the route again from the problem alone. When the evidence
cannot distinguish competing explanations, preserve that uncertainty.
See `design@methodology@evidence-scope` for what a trial can establish.

### Keep an engineering problem recognisable when its solution changes `##design-subjects`

A decision can cease to apply while the problem that motivated it
remains. When we replaced installed skills, we could account for where
the instructions about checked references went. We still left a reader
able to encounter a reference before learning how to interpret it.
Tracing the fate of each old instruction missed the question that
mattered. What must a newcomer know on first encountering a reference?

Make a **subject** the unit someone can cite and read to understand one
such question. Include the opportunity or difficulty, the response,
why it fits and what could change the judgement. A replacement can then
revise the response while preserving what we learnt about the problem.
If the difficulty came from the old solution itself, reconsider whether
anything still needs to address it.

#### Recover the problem before retiring its solution

A successful solution can hide the difficulty that made it necessary.
Before replacing an implementation, removing a check or rewriting a
method, ask what would become difficult or go wrong without it. Look
for the original concern in the record, tests, issues or history.
Check who still depends on the result and which conditions have changed.

Examine what the old solution itself made harder. Some problems leave
with it. For each concern that survives, follow a concrete case through
the replacement to the point of use. Decide whether another mechanism
already handles it, whether the remaining risk is worth accepting or
whether something still needs to change.

Ask separately what solving the problem taught us. A requirement
can disappear with the activity that needed it while an observation
about how people carried it out remains useful. Keep the observation
with its conditions where it informs a live question. If only the
sequence of events matters, historical material may suffice. See
`design@knowledge@experience-into-guidance` for the particular risk
when replacing instructions.

#### Where the replacement has to work

Consider teaching the syntax of checked references during setup.
Someone joining an established project may never run setup. Follow
a reference from the first document that newcomer encounters. What
would tell them how to read it there?

#### How much belongs in one subject?

Independent arguments can explain different sides of one tradeoff.
The owner observed that splitting on each change of argument encouraged
repetition and chains of references. A search could return just one
side. Keep the explanation together until readers can use its parts
independently. A larger account can still be easy to navigate if the
reader can see its outline.

A discussion follows the order in which participants discover and
resolve questions. The owner recalls that trying to preserve those
divisions in the record sometimes led to further splits during review.
Other difficulties contributed too. A later
reader may need several of the answers at once, or approach one part
of a broad discussion independently. Give that reader an address for
the explanation they can use and landmarks for navigating its parts.

#### What a title can hide

A search for work on changelog refusals once passed over a title about
the resolver. The reasoning also applied to the writer and checker
explaining the same refusal. The repair made one operation determine
the cause and supply the explanation to both callers. Someone choosing
what to read needed a clue to this wider application.

Require an internal heading so authors can expose distinctions inside
a subject to someone scanning an outline. Leave the titles and order
open. Prescribing a section for alternatives, for example, would invite
an author to invent one even when the important distinction was between
two applications. A heading can expose a premise to a searcher. Only a
reader can judge whether it helps.

### Let the record grow without losing the premises of an explanation `##design-navigation`

Contributors may enter through a map, a direct citation or an assignment
partway through a document. A reader starting at the third subject can
miss a qualification obvious to someone who started at the top. Copying
it into every subject makes it easy to leave one copy wrong.

| Scope | What readers can expect |
| --- | --- |
| Register | A map introducing the collection and directing readers to its areas |
| Area | A document bringing together subjects people approach through a common concern |
| Optional group | A named subdivision within the area |
| Subject | An explanation including the premises and consequences readers need locally |
| Internal heading | A landmark within that explanation |

Put a qualification needed throughout a group in its introduction so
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

#### When a topic outgrows its file

Consider a scientific project explaining numerical methods to its
contributors. Different solvers may each need a section on validation.
A global name for every such area would force writers to repeat the
solver name. Let an area in a custom subject register take its identity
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

#### What a reader needs when entering partway through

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
| Follow a subject citation | The enclosing area and group titles and introductions, with a route to the map |
| Receive a portion of the design | The register opening and all applicable area and group introductions once per reader, with a route to the map |

The surroundings qualify the selected explanation. Receiving a group
introduction does not imply an assignment to investigate every subject
in that group. See `design@query@register-partitions` for how the
selection and accompanying material travel together.

#### What establishes reading order?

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

#### Why make room before the record grows?

The owner observed that agents often keep extending a single file.
Making room for a new area would first require reorganising the old
material, work easily judged outside the task. Begin design in a
directory so adding an area takes a new document and a map entry.
This removes an obstacle to subdivision. A directory can still contain
one unwieldy file.

#### Why give a group a name before anyone cites it?

An author who needs to refer to an unnamed group faces a similar
choice. Amending someone else's record first can make an imprecise
pointer seem more attractive. Give each explicit group an identifier
when it is written. Keep it independent of the containing area so
moving the group within the component preserves references.

Areas and groups share a namespace within the component. Someone
discussing a landmark by name should be able to tell which collection
it denotes. Short names can orient a reader even when they would say
too little about an individual problem. A typed reference distinguishes
a request for a collection from a request for one explanation.

### What makes the evidence reusable outside the argument? `##grounding-subjects`

Someone investigating how to recover a missing conversation can use
`grounding@transcript@codex-history-discovery` even if the implementation
that prompted the comparison has gone. Searching for the original
decision would require knowing who used the finding and why. Give
reusable evidence an address under the component that studies the
question. An observation needed only to understand one choice can stay
with that argument.

#### Let the reader find the relevant part of a survey

The same survey can establish several things independently. Which
runs can share a cache and which checks permit a merge both concern
GitHub Actions. They send readers to different evidence. Give each
question a subject. Supply the survey's shared sources and circumstances
in its area opening, so either route brings them to the reader.

A component carries a grounding register even before anyone has
written an account. Create its map during setup to make the destination
obvious. An absent directory also describes an empty register. Once
material exists, require a map so that following it cannot silently
miss an area.

#### Warn a reader about extending a finding

A local result can be accurate yet insufficient for the next use.
An applicability heading lets a reader spot which condition might
matter before pursuing the evidence. In the transcript comparison
the installation and version matter. A source comparison of cleanup
strategies supplies no evidence of a successful run on Windows. A date alone would reveal
neither distinction. Leave the wording to the author and keep the
evidence and its limits together.

### When does a collection need its own register? `##custom-registers`

A scientific project can explain a numerical method to its users
and cite the same explanation when discussing its implementation.
A game designer can describe the intended experience of movement
before anyone builds the controls. Both collections make sense to a
reader who knows nothing about the program's components. Hiding them
in implementation design makes them harder to find and encourages a
second version for users or designers.

#### What question does the collection answer?

Give an independent body of knowledge a name readers can use in
citations. A game design subject can describe how momentum should feel.
Keep measurements of how players actually steer in grounding and the
reasons for a particular input filter in software design. Each can
change while the other two remain useful. Link the accounts where a
reader needs to compare them.

A team can abandon a plan for implementing the controls and still
stand by its intended player experience. Keeping that intention only
in the plan risks losing it when the plan retires. Stating it as
current behaviour can mislead players and testers. A game design
register lets the team revise its intentions on their own terms and
compare each implementation with them.

#### Which distinctions need separate identities?

| What varies | How to represent it |
| --- | --- |
| The kind of knowledge readers seek | Declare a register. Use the subject shape for related explanations. A file register suits individual documents with common fields. |
| Where the collection belongs | Attach it to the relevant components or give it a named location. A location can put its only register directly at its own path. |
| How readers navigate one collection | Arrange subjects in areas. Splitting an area changes the reading map while citations to the subjects remain valid. |

Making each topic an anchor would let several topics each have a
subject called *movement*. It would also turn an editorial subdivision
into a new namespace for paths and records. A contributor reorganising
one explanation would have to find out which citations now mean
something different. Keep subject identifiers unique within one
register at one anchor. Where collections really have independent
identities, separate locations let each use its own names.

### Where should a new contributor start looking? `##project-map`

A contributor familiar with the project can usually name the part that
owns a problem and distinguish it from its neighbours. Each new session
would otherwise have to reconstruct this familiarity. Even a cheap lookup
has to occur to the reader first. Missing a shared requirement can leave
an apparently sound local repair at odds with the rest of the project.

#### What the project must explain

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

#### How can a newcomer recognise an unfamiliar kind of knowledge?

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

#### What containment tells the reader

Show each component beneath the nearest component enclosing its path.
An ordinary directory in between carries no such claim. Preserve
declaration order among siblings so the project can put related
concerns together. A flat list suffices for a single level below the
root. List locations separately with the registers they carry.

Look to the parent when a local choice might reflect a shared constraint.
A sibling can reveal how that constraint plays out elsewhere. This is
a way to find an explanation. Nesting alone establishes neither a
dependency nor an obligation to read every sibling.

#### When to deliver it

Generate the map in AGENTS.md so the reader can choose where to begin
even before building the project. Give the same orientation in the
anchor inventory alongside the actual register homes. Keep changing
inventories such as open plans in the command. Otherwise opening a
plan would require refreshing instructions for every contributor.

### What connects explanations that use the same premise? `##shared-premises`

A contributor replacing one solution may remove the only account of
a fact still needed elsewhere. This can happen when we ask the first
subject to mention the fact to maintain it for everyone. It also makes
a search for consequences of changing that solution lead to apparently
dependent choices that never relied on it.

#### What would make the reasoning fail?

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

#### How can repeated explanations remain reliable?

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

### Which distinctions should the model carry? `##choosing-structure`

A contributor who has identified a dependency can name it once.
That lets later readers retrieve the affected arguments together.
A declaration that the contributor examined all dependencies would
also be easy to collect. It would leave each reader to rediscover
which dependencies mattered and give them little help finding omissions.

#### Structure knowledge where it helps people exercise judgement `principle:structure-for-judgement`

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

#### Does a reader need to address this part independently?

A reference to a numbered instruction can silently change meaning
when someone inserts a step. Giving every step a stable identity would
let a reference survive renumbering. Authors would have to maintain
those identities through edits, splits and combinations. Try reading the step apart from the method.
If the reader needs the surrounding conditions anyway, keeping the
instructions together can remove the need for the reference.

A warning illustrates another possibility. A tool can select the
subject by a marked passage while readers cite the whole explanation.
See `design@knowledge@explicit-knowledge`.

### What can a reader infer from the absence of a match? `##explicit-knowledge`

A reader looking for a warning might find a heading about a migration
that lost citations. The same words could introduce a historical account,
a condition worth monitoring today, or both. Searching the words can
find candidates. To select a meaning reliably, give authors a way to
declare it.

#### When readers need every item

A contributor assigning design subjects to investigators expects the
selection to include even a subject whose author forgot to identify it.
Recognise the subject by its heading level independently of its slug.
Otherwise the same omission could hide it from the inventory and the
check intended to catch it. Keep the observed subject visible for repair.
Require an unambiguous identity before using it to assign work. See
`design@model@an-entry-is-a-heading-at-the-register-level` and
`design@query@register-partitions`.

#### When authors choose what to signal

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

#### Define simple conventions for the knowledge tools must recognise `principle:conventions-for-modelled-knowledge`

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

#### Why check the declaration?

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

## Interpreting connections `group:connections`

### What would a reader lose without this citation? `##citation-purpose`

A line of code can explain itself to a maintainer who has already
found it. Someone changing a promise elsewhere may have no reason
to look there. A citation in a comment can give that person a route
from the promise to the code, including across component boundaries.
A test pointing to the same promise becomes discoverable from the
implementation through their common subject.

#### Why keep a link that carries no obligation to revise?

The agent-skills account “a-reference-claims-a-revisit” in
documents-point.md at v0.12.0 treated every citation as a claim
that changing the target required revisiting the source. It aimed
to reveal the consequences of change without maintaining a second
list by hand. It dismissed a link that failed this test as decoration.

There is a real cost to a checked link. Removing or renaming its
target leaves a dangling citation to repair even when the local
argument still holds. See `design@model@an-unresolved-reference-is-never-dropped`.
That warning is valuable when an issue disappears but the workaround
it prompted remains. An extra link between two subjects merely sharing
a topic can incur the same cost for little benefit.

Restricting links to dependencies loses useful routes. For example, a reader learning a technique
can follow a comparison to see how another component applies it.
Changing that application might leave the original argument intact.
Conversely a test can make an application discoverable in reverse
even when the assertion already tells its reader what to expect.
Either direction can justify the link. Explain what connects the two
when the surrounding text leaves that unclear.

#### What can a reader understand before following a reference?

An agent can first encounter a passage in an investigator's report
or a search result, away from the file that supplied its context.
Even a cheap lookup becomes recurring work if every new reader must
first infer what the notation means or reconstruct the argument to
give the tool.

Try reading a marker or citation in isolation. Prefer a word that
names the distinction over a symbol whose meaning depends on remembering
a convention. For example, the word in `assumption:no-prior-context`
tells an editor what the heading declares. A reader following
`assumption@no-prior-context` can use that citation directly with
`klarch show`.

For a citation, ask which parts of the target's identity and provenance
would otherwise be left to guesswork. A component name distinguishes
two local accounts of the same problem. Keep the complete lookup
usable when copied elsewhere. Repeating the storage path of a subject
whose identity survives a move could instead mislead readers after
the next reorganisation.

#### What can the model recover?

Index occurrences so a reader can start at the target. An incoming
location identifies somewhere to look. A contributor must still judge
whether it supports an inference, illustrates an approach or depends
on a premise. See `design@knowledge@direct-reliance` for the stronger
claim an author can make. Preserving these routes matters even when
their purposes overlap and the writer never names a category.

A contributor following the documented syntax can still miss a use
outside the scan. At the commit
“Trace citations in both directions through code, tests and instructions”,
our CI YAML and Cargo configuration both contained
design citations. Neither file type participates in the built-in
Markdown and Rust scan. See
`issue@model@references-are-read-in-markdown-and-rust-only`.
Even within those languages, excluding fixtures omitted a comment
citing the design of binary tests at the start of worktree.rs under
the testing component's tests. See
`issue@model@string-literals-in-code-may-not-need-reading-at-all`.
When judging coverage, distinguish references that resolve, occurrences
the reader actually indexed and applications nobody cited.

### Which arguments depend on a premise? `##direct-reliance`

A contributor who changes a premise needs to know which arguments to
examine again. Following every incoming citation brings in examples,
comparisons and navigation too. Ignoring citations because many are
incidental risks overlooking the argument that needs attention.

A stratified sample reported in the scoped record search discussion
at 6c4ac13c5 classified 46% of 80 citations between design entries here
and 50% of 50 in Thaum as expressing reliance. The investigators judged
only 35% and 34% respectively to be firm cases. These judgements about
older records illustrate the ambiguity a reader faces when inferring
a relationship from prose.

#### What the author can tell the reader

Declare direct reliance when an argument uses a premise whose loss
would require reconsidering that argument. The same conclusion may
still follow from the remaining grounds. A reference to a related
implementation or a comparison with an alternative conveys less than
this declaration. A short explanation can identify which part of
a broader account matters.

A design can rely on an operating assumption. An assumption can itself
depend on an implemented design. For example, expecting two callers
to agree may depend on their sharing a computation. A principle can
also lose its justification when a premise changes. Each step is a
separate claim. If a reader follows two steps, they have found a reason
to investigate whether the effect propagates.

#### What the model can tell us about a connection

| Connection | Question it answers | Example |
| --- | --- | --- |
| Containment | Where can I read this in context? | A design subject belongs to an area. |
| Citation | Where does the author direct my attention? | A comparison points to another subject that took a different approach. |
| Semantic relationship | What does the author assert about the two entries? | The argument for one subject relies on a premise in another. |

The distinctions matter when finding the consequences of change.
Moving text can change its surroundings while preserving what the author
claims. A citation in a comparison can remain useful even if the other
approach changes completely. Treating every pointer as reliance leaves
the reader to rediscover which arguments actually need reconsideration.

#### What to look for in each direction

From the dependent entry, follow the declaration to question its
premise. From the premise, inspect declared uses to see how contributors
have applied it and which conclusions may need revision. A new use can
fall within the same reasoning even if no previous application resembles
it. A missing declaration cannot establish independence.

A declaration is already a citation. Requiring a second mention in prose
can repeat the pointer without explaining the reasoning. Check whether
the reader can recognise the connection and explain it where needed.
The model's reading of the current form is in `design@model@relies-on-list`.

#### How the reader’s question changes what to follow

| Use | Reader’s question | How reliance helps |
| --- | --- | --- |
| Discovery | What knowledge exists that could matter to this work? | Start with a familiar application and follow its premises to other uses. |
| Contextual delivery | What additional knowledge should accompany the explanation I am reading? | Draw attention to conditions on the findings the argument uses directly. |
| Impact analysis | What other knowledge might need reconsideration if this finding changes? | Start with the finding and examine the arguments that rely on it. |

Consider the comparison in `grounding@transcript@codex-history-discovery`.
In the installation examined, listing threads missed children that
could be read by identifier. Someone choosing how to discover children
needs to know which installation and queries the comparison covered.
Someone discovering a new listing capability needs to find the
arguments for other ways of locating children. The original observation
can remain accurate even when those arguments deserve another look.

A declaration should express the dependence the author understands.
Which links to follow depends on the reader's question. A reader
investigating impact may need to pursue several steps, examining at
each step whether the affected conclusion supplies the next premise.
Presenting every reachable condition alongside an explanation would
suggest that the author relied on all of them.

#### When the route leads back to the starting point

A cycle is a reason to question how the account was written. Try stating
the problem and the argument for the solution without the division into
entries. If the parts answer one question together, separating them may
have forced each to borrow its justification from the other. Keep the
reasoning together. If the parts address independent problems, ask in
each direction which premise would be lost. One direction might only
point to an application of the other.

A cycle alone cannot decide this. Two independently useful arrangements
can each need reconsideration if the other changes. The author still
owes the reader grounds for the arrangements beyond their mutual fit.
