# Correctness

%% See `design@methodology@review-axes`.
Establish what a caller can rely on, including after failure. Follow a
consequential claim through the callers, state changes and observable
results. Try to expose a defect the author's evidence could miss.

## Where could the behaviour differ?

Consider independent derivation if seeing the tests could narrow
your search. When you choose it or the assignment calls for it, work out
which failures matter and how you could recognise them from the
supported uses. Preserve those expectations before looking at the
author's tests.

When examining the implementation and its checks, use what looks
convincing to choose a challenge.

| What looks convincing | What to investigate |
| --- | --- |
| The writer validates every input. | Find another way to construct or modify the same state. Can ordinary input reach it? |
| The error is handled. | Follow it to the caller that must recover. What changed before the operation failed? Can the caller retry? |
| Every example works. | Try another supported representation of the same input or a boundary between two cases. |
| A test checks the expected result. | Trace the expectation to its source. Could it repeat the implementation's mistake? |
| A repair prevents the reported failure. | Find other behaviours that depended on the mechanism that changed. Try one through its actual caller. |
| The documentation describes the code accurately. | Look for a fast path, earlier refusal or second writer. Would a caller relying on that description be surprised? |

## Would anyone catch a plausible fault?

Try a focused experiment if it would settle a doubt. For example, a
test rejects an invalid reading. Would it catch rejecting the nearest
valid reading too? [Test oracles](handbook:references/oracles.md#find-a-comparison) helps to find an independent comparison.
Before you try a targeted mutation, read [how to run and judge one](handbook:references/oracles.md#when-targeted-mutation-helps).

Before calling a surviving mutation a gap, establish that it builds,
changes behaviour a user relies on and ran against the intended tests.
Look for wider coverage, including integration tests. If you could
only check a narrow selection, say which tests missed the fault and
what remains unknown about the rest.

%% See `design@methodology@adverse-conditions`.
## Does the requirement serve the use?

Identify the guarantee your counterexample tests. For a rare but
supported input, show where the behaviour breaks the promise. For
an excluded case, try reaching it through ordinary use and examine
the consequences of failure. Explain why the exclusion deserves
reconsideration if you find the boundary itself questionable.

Check separately for guarantees that hold even outside intended use.
For example, try an unexpected sequence of safe Rust calls when
examining the soundness of an abstraction over unsafe code.

When a repair adds another guard, try a nearby case that passes
all the guards. Which guarantee does the caller still lack? For a
game loader, a consistent position might still be unreachable through
legal play. Show which promise the example violates. If the input
itself falls outside supported use, check what the failure does to
existing work the caller expects to keep.

If a requirement appears infeasible or counterproductive, show the
conflict even on the first attempt. If successive repairs leave the
same guarantee in doubt, explain why
another check might still fall short. Report any defect against the
current commitment separately from reasons to reconsider that
commitment with the owner.

{{fragment:findings}}
