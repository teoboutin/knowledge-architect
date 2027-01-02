# Interpreting connections

## What would a reader lose without this citation? `subject:citation-purpose`

A line of code can explain itself to a maintainer who has already
found it. Someone changing a promise elsewhere may have no reason
to look there. A citation in a comment can give that person a route
from the promise to the code, including across component boundaries.
A test pointing to the same promise becomes discoverable from the
implementation through their common subject.

### Why keep a link that carries no obligation to revise?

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

Try explaining what the cited knowledge contributes here. The owner
observed decisions in this project pointing to a goal about owner
authority when the owner chose between alternatives. The goal could
explain why the methodology asks the owner to decide. It could not
explain why the owner preferred one alternative or which consequences
they accepted. The missing knowledge was the reason for the choice.

### What survives when the destination disappears?

A broken reference forces an edit. Deleting the pointer satisfies the
check even when its premise still matters. When we retired agent-skills
in 25ec38900, the version numbering argument kept the exact pin but
lost its route to the reason Cargo would respect it. An earlier review
in f9180c5be had needed that very premise to correct an argument about
automatic upgrades.

For each use, ask what the reader still needs from the retired account.
Follow a surviving premise to its current home. For instance, the
numbering comparison in
`design@knowledge-architect@versioning-policy`
needs the dependency requirement in the Rust scaffold. Refusing to
run an incompatible binary is a different protection. When a premise
has gone away, reconsider the argument that used it.

### What can a reader understand before following a reference?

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
the next reorganisation. The identifier itself is the subject of
`design@knowledge@identifiers-tell-what-entries-teach`.

### What can the model recover?

Index occurrences so a reader can start at the target. An incoming
location identifies somewhere to look. A contributor must still judge
whether it supports an inference, illustrates an approach or depends
on a premise. See `design@knowledge@direct-reliance` for the stronger
claim an author can make. Preserving these routes matters even when
their purposes overlap and the writer never names a category.

A contributor following the documented syntax can still miss a use
outside the scan. The scan covers Markdown, Rust, and the comments of TOML and YAML files, per
`design@model@comments-of-configuration-files`. Elsewhere, such as in a shell script,
a lookup lists the citation and no check resolves it.
Even within the languages it reads, excluding fixtures omitted a comment
citing the design of binary tests at the start of worktree.rs under
the testing component's tests. See
`issue@model@string-literals-in-code-may-not-need-reading-at-all`.
When judging coverage, distinguish references that resolve, occurrences
the reader actually indexed and applications nobody cited.

## Why does an identifier say what its entry teaches? `subject:identifiers-tell-what-entries-teach`

A citation stands in a comment, a diff, a commit message or the report of an agent, mostly without the title of the entry. Its kind, its component and its identifier are then all that the reader has to decide whether opening it would help.
So a name gives a rough idea of the subject and, where it is settled, of the answer. That is enough. A few words cannot carry an entry, and the name has done its work if it gives that idea and misleads nobody who never opens the entry. Someone who reads `design@model@an-entity-belongs-to-its-anchor` has learnt the answer already. The listings add a title, and that is often no substitute. On 2 January 2027, 365 of our 475 design titles were questions, which
leave the identifier as the only hint of the answer.

### Why not a number?

Citing design 142 of a component would be shorter. A number needs no thought when an entry is written and never becomes false. That last point is its real strength, since a name that says something can come to say something wrong. We do not use numbers because

- only a parser can read one. People and agents meet it in the middle of a text, learn nothing from it and have to look it up each time, or go on without,
- a display that adds the title helps only where our tools print it, and not in code, in a diff or in a commit message,
- a mistyped number can name another entry, and two branches can take the same one. A mistyped name almost always names nothing, and the check reports it. We infer this and have not met it.

The length costs little. On the same day our citations took about 2% of the characters in Markdown, Rust, TOML and YAML files, tests left out. Nobody has measured whether readers choose better with such names.

### An outdated name has to go

The choice above holds only as long as the names are true. A kept name goes on telling something false wherever it is cited, every citation resolves, and no check or reader is led to the places that need another look.
One of our subjects was named after a generated list, and kept that name when the list was gone.

On 2 January 2027 we renamed 171 of 813 entries at once. Before that, seven agents read the 621 places that cited them. At least six passages cited an entry that did not say what they took from it, and every check had passed. So the reading finds more than the name.

Keeping a name saves the work of changing its citations. That work is small, a median of 4 citations in 3 files for our entries, and at most 9 citations for nine in ten. It is also useful, since the changed entry is a reason to read those places again. After a rename `check` lists them,
and the list shortens as they are handled, which following the references of an unchanged name does not give. It leaves out the places that no check reads, such as scripts and excluded paths, so Record also asks to search for the old name. See `design@knowledge@validity-for-exploration` and `design@model@broken-citation-says-which-part-failed`.

So stability is no aim for an identifier. We looked for what it could serve. An agent remembers no names from one session to the next. An old commit message or an archived discussion keeps the old name, and the commit of the rename shows both. Another branch that cites
the old name fails its check once it is brought up to date, in its files and in its commit messages, and the finding says how to look for that commit. That an identifier stays when its entry moves to another file of the component is a different matter. It follows from `design@model@an-entity-belongs-to-its-anchor`, and is no reason to keep one that misleads.

### What the name has to hold

The test is what someone would believe who sees only the name. It can be made. Two agents wrote down what they expected from the new names before they opened the entries, and 163 of 171 told them the right thing. Readers who knew the entries had passed the other eight. The two had read our AGENTS.md, so a stranger would probably do worse.
 It does not have to be complete, or each exception found in a review adds a word. Under a test that asked a title to cover the full scope of its decision, two titles reached 51 and 54 words (c811787e).
A name that lists the cases of today becomes false with the next one, so name what they have in common. Agents who
judged the titles of the 0.12 record found that fault in 27 of 189, and a repair that moves a case into the title brings it about (`title-states-the-rule` at v0.12.0).
How much of the entry changed does not tell either. One word can make a name false, and a full rewrite can leave it true.

Whether to state the answer or to name the problem depends on the entry. An answer tells more and becomes false sooner. Where it is settled we prefer it, and accept the rename. An entry that is open, or that answers several questions, has no single answer to state, and a specific problem such as
`what-a-failed-import-leaves` still tells more than `import-handling`.

### A goal is the exception

Its words are the owner's, and so is its name. Agents ask before they rename one, however clearly it misleads. See `goal@owners-get-the-project-they-intend`.

### Who looks at it

An author knows the text, and cannot see that the name alone says something else. So the reviewer of the project record reads each title and identifier by itself. A script can change every citation and leave the arguments around them, as in
`issue@knowledge@no-command-renames-or-moves-an-entry-or-a-component`, so Record asks to read each place.

- `relies-on` `design@knowledge@citation-purpose`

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

Our own record had such a case until December 2026. The rule for cleaning up
backups of a rewrite did not count a reflog entry as keeping a commit. It relied on
the subject that explains why a rewrite makes a backup at all, now
`design@history@old-head-kept`. The project's policy counted recovery from
a reflog as a loss, and the owner had reported how difficult it was. Expiry alone
would have given an incomplete account of our reasons.

Preserve a shared investigation when its evidence, scope or cost of
rediscovery warrants it. Give readers a route to those grounds from
the applications. A second mention alone establishes neither the need
for a separate account nor a direction of reliance between applications.

### How can repeated explanations remain reliable?

A project maintaining one evolving standard in several places can
quietly start asking authors and reviewers for different things.
In an earlier comparison here, the recording instructions asked for
a measurement while review also expected a way to reproduce it. See
`grounding@methodology@repeated-instructions-drifted-and-lost-conditions` for what the comparison found
and what it could not establish.

The risk is forgetting a repair. Saving the effort of updating several
passages matters less than avoiding false guidance. But making the
first application the sole home of a shared fact introduces a false
dependency. A reader may also need to reconstruct the local reasoning
every time they follow the pointer.

Ask what would bring an editor back to each use if the premise changed.
If the local conclusion would already need rechecking, explaining the
premise there in terms familiar to those readers can save work. If the
only reason to return would be to refresh a copy of a changing standard,
keep the rule in one place and explain how it bears on the local choice.
Even an inexpensive fact can deserve a shared account if it helps
editors locate consequential uses.

A reference helps locate a use when a premise changes. It can still
resolve after an exception has invalidated the inference beside it.
Even if we added a check for verbatim quotations, it could match
unchanged words while missing a new qualification elsewhere. On revision
follow the uses and examine their conclusions. Look for implications in other words and for
uncited uses as well. See `design@knowledge@direct-reliance`
for what an incoming reference can establish.

## Which arguments depend on a premise? `subject:direct-reliance`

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

When we tried recovering those declarations from existing prose,
two independent passes proposed 262 additions in common and 175
between them that only one proposed (5e4b50272). A third judgement
retained 49 of the disputed additions (7518385be). Both passes started
from citations already present. Even complete agreement could have
missed an uncited dependence. See
`issue@knowledge@which-relations-should-guide-knowledge-selection`
for the open question of using these declarations to narrow a search. What they reached in later
corrections is in `grounding@knowledge@what-a-change-makes-false`.

### What the author can tell the reader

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

### What the model can tell us about a connection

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

### What to look for in each direction

From the dependent entry, follow the declaration to question its
premise. From the premise, inspect declared uses to see how contributors
have applied it and which conclusions may need revision. A new use can
fall within the same reasoning even if no previous application resembles
it. A missing declaration cannot establish independence.

The direction of a citation can even oppose that of reliance.
An account of a general policy can point to a particular application
as an example. The application may rely on the policy. Changing the
example need not affect the policy at all.

A declaration is already a citation. Requiring a second mention in prose
can repeat the pointer without explaining the reasoning. Check whether
the reader can recognise the connection and explain it where needed.
The model's reading of the current form is in `design@model@a-relies-on-bullet-belongs-to-the-innermost-entry`.

### How the reader’s question changes what to follow

| Use | Reader’s question | How reliance helps |
| --- | --- | --- |
| Discovery | What knowledge exists that could matter to this work? | Start with a familiar application and follow its premises to other uses. |
| Contextual delivery | What additional knowledge should accompany the explanation I am reading? | Draw attention to conditions on the findings the argument uses directly, and to the parts of a design it uses that callers cannot rely on yet. |
| Impact analysis | What other knowledge might need reconsideration if this finding changes? | Start with the finding and examine the arguments that rely on it. |

Consider the comparison in `grounding@harnesses@codex-history-discovery`.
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

### Where a change stops

Two arguments can establish the same promise from different evidence.
Replacing one argument may matter to someone relying on the evidence
directly while changing nothing for a reader who needs only the
promise. Follow each route until the conclusion used at the next
step is established again. Reachability alone can neither require
a revision nor rule one out along a different route.

### When the route leads back to the starting point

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

## What do checked citations give us? `subject:what-checked-citations-give`

That a citation resolves is worth little by itself. Its use comes when an entry changes or goes. Whoever changes it can list what cites it and read
that again, and a renamed or removed entry makes the check fail at each citation that it reads and that still has the old name. Three things have to hold together for that.

| What has to hold | Who sees to it |
| --- | --- |
| A citation in the syntax names a declared entry. | The checker |
| The identifier of an entry does not stand in a text outside a citation. | The checker, as long as the entry exists. Once nothing declares the identifier, nobody can tell that the word was meant as a pointer. So this has to work before the removal. |
| A passage that relies on an entry cites it, and nobody words a pointer differently to get rid of a finding. | The author, and the reviewer of the record. A title or a paraphrase looks like any other prose to a tool. `design@knowledge@plain-text-is-no-repair` says what to do instead, and when words are right. |

Identifiers in quotations, among others, escape the second row, see `design@check@quotation-read-by-no-id-lint` and `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`.
The third is taught by the handbook, in Record and in the role of that reviewer. Without it an adopter has two rows and believes to have the whole.

### What a resolved citation does not show

Nothing in the table looks at what a sentence says. Somebody once followed the repair that a finding offered and pointed fifteen sentences at the wrong entry. Every citation resolved, and only
reviewers noticed, per `design@check@backticked-bare-id`. `design@check@meaning-of-a-pass` says what the verdict tells.

## Repair an intended reference with a checked form `subject:plain-text-is-no-repair`

When a finding identifies an intended pointer, use the appropriate reference,
repair its target or remove the unsupported claim. Removing the backticks
alone can hide the problem forever. Use a placeholder in an illustration,
a planned path in a plan for future work, or an external path for material
outside the tree. When the entry was removed and nothing replaced it, say in words what still holds. Ordinary explanatory prose needs no artificial reference.

Where the grammar cannot express a necessary pointer, keep a checked
reference to the tracking issue beside the plain wording. Preserve exact
spelling where it is evidence under `design@methodology@plain-text-exceptions`.
Material outside the walk supplies no checked connection.

### When the remedy would weaken the check

An unchecked spelling can silence the current finding and every future
finding about the same dependency. Repeating that repair across a
project would leave the check passing as its coverage disappeared.
When a new exception seems necessary, examine which uses would escape
checking and whether those readers still need to follow a reference.
