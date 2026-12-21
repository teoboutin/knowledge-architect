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
the next reorganisation.

### What can the model recover?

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

A declaration is already a citation. Requiring a second mention in prose
can repeat the pointer without explaining the reasoning. Check whether
the reader can recognise the connection and explain it where needed.
The model's reading of the current form is in `design@model@relies-on-list`.

### How the reader’s question changes what to follow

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
