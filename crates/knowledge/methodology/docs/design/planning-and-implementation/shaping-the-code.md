# Shaping the code

When to separate code, and when two operations should share it.

## How can a designer find a useful separation of responsibilities? `subject:separating-responsibilities`

### Work backwards from a decision

A designer can recognise that a routine mixes decisions and effects
yet have no idea where to separate them. Try making one decision
on paper. Missing facts reveal what the representation must preserve.
A second caller reveals which parts of the answer belong to the
decision even when the presentation changes. For example, a comparison
tool and a person reading a log both need to distinguish a delivered
reply from a clean exit without one.

Model, Input, Logic, Outcome and Render name perspectives on an
operation. Treating the names as implementation boundaries would
encourage copying the same information into successive wrappers.
One delivery judgement can simultaneously represent knowledge about
an attempt, result from interpreting its events and supply a later
decision. A distinct type earns its cost when it protects a distinction
or invariant that a shared representation would lose.

### What do two callers need in common?

Two callers can present the same answer differently. They can also
make different decisions from the same observation. A status display
can report that delivery remains uncertain while a retry policy uses
that uncertainty to withhold another attempt. Giving each caller
its own way of inferring delivery risks contradictory answers. Sharing
the retry policy with the display would make presentation depend on
a choice it never needs to make.

### How much machinery does an effect need?

A direct read and write can leave the decision independently testable.
When another decision depends on an external response, describing an
action and the event observed by a backend lets tests vary the response
without incurring the effect. For a paid launch, a proposed action and
a confirmed launch differ in precisely the way that matters after an
interruption. An explicit interaction protocol adds concepts to follow
and cannot establish which events a real backend can supply. Teach
the choice through both cases and keep real boundary checks visible.

## Which operations should share an abstraction? `subject:function-boundaries`

### Similar code can express independent knowledge

A display threshold and an instrument's detection limit can coincide.
Sharing one threshold then makes a presentation change capable of
altering the interpretation of archived measurements. The opposite
failure occurs when each renderer independently decides what counts
as missing. A change to one can leave two accounts of the same
measurement. Ask which answers must agree and try changing the
premise behind each one. Independent policies can still share a
mechanism such as converting units.

Our own exploration commands meet both situations. Whether the record is
sound enough to explore is one question with the same answer for all of them,
as `design@knowledge@validity-for-exploration` explains. Whether a
particular request makes sense stays with the command that receives it.

### What does the reader have to reconstruct?

Two requests can affect a function because it coordinates their
results. Ask what a maintainer changing one must understand about
the other. Hiding a measurement rule in a renderer can defeat a
change even when the caller reads simply. Separating every step
can also hide the invariant a reader needs to see together.

Teach extracting an operation and mentally inlining it as complementary
experiments. An informative name, a useful contract or an independent
way to exercise a decision can justify even a single use. A wrapper
that repeats a comparison can add a jump without explaining anything.
Give the architecture reviewer the same experiments. Requiring a
defence of every local boundary would invite arguments about style
without identifying a consequence for readers or callers.

## When should code be separated before a change? `subject:module-split-guidelines`

Group code judged together against a contract, invariant, specification
or effect. A second subject can obscure what a reviewer must read.
Failure to read the whole file even when explicitly requested is another
signal. Default read limits vary. A line count cannot tell which code
needs to be considered together. See
`grounding@methodology@thaum-gives-no-reason-for-its-module-line-limit`.

### Why decide on preparation early?

Investigate the boundary in design. The owner reports that when
contributors are only asked to consider a split, nobody ever makes one.
They discover the need in the middle of something else and judge it out
of scope, for good reasons. Postponement can make sense for each feature
separately while leaving the same obstacle in place for every subsequent
feature.

Once a restructuring is judged worthwhile and put off, what remains is when to do it. Treat it as identified work to schedule, for example on the roadmap.
Otherwise each session weighs its merit again, and finds the same good reasons to leave it. Reopen that judgement when one of its reasons changes.

Code that is being added is another matter. Putting it in a module of its own moves nothing that exists, so it is in
the scope of whoever writes it, and often the need appears only then. So Implement asks where new code belongs, for
`habit@agents@extends-the-file-at-hand`, and a split of existing code stays a question for design.

Separate preparation from behaviour changes when that helps a reviewer
tell which step introduced a regression. A pure move makes that
comparison easy. Requiring one even when the new boundary needs a small
refactor would force an artificial intermediate layout. In that case
explain the equivalence to check.

### What can a successful move conceal?

In 0ebccb3d3 private decoders in the Git module moved to a sibling
module with crate-wide visibility. Compare the declarations of
`nul_strings` before and after the move. The assessment in bd99f2577 explains
why the widening was harmless in that case. Only `Invocation` was
to run the process. Calling a decoder directly could bypass no such
restriction. A blanket ban on widening would treat that move as a
defect. Requiring child modules would also exclude siblings sharing
only operations already available to both.

Existing tests can exercise unchanged behaviour and existing clients
can keep their import paths while a new caller gains access to an
unchecked operation. Distinguish behaviour, reach and interface in
Implementation, and let no more code reach the operation than the move needs. In December 2026 we first wrote to keep reach the same unless a new caller needs access. A reviewer compiled a move to a
sibling module and showed that Rust then forces wider access with the same callers. Keeping the same visibility
marker can change reach when the enclosing module changes. Conversely,
a private helper moved into a child can need parent visibility to
preserve access. A deliberate widening deserves examination on its
merits. Explain consequential changes where an editor could lose the
reason. Requiring a comment for every widened marker would also demand
explanations for ordinary moves that preserve exactly the same access.
