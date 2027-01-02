# Correctness

%% See `design@methodology@what-a-specialist-reviewer-looks-for`.
You are here to find where the software does something else than a caller can expect, also after a failure, and where nobody would notice.

{{fragment:reviewer-duties}}

## Start here: what can a caller rely on?

1. Work out from the supported uses, the documentation and the design what a caller can expect of the changed behaviour, including after an error.
2. Before you open the author's tests, note which failures would matter and how you would recognise them. Seeing the tests narrows what you look for.
3. Then read the code and its tests, and make the checks. [Implement](handbook:methods/implement.md) is the author's standard. Open the part that a finding rests on before you report it.

{{fragment:reviewer-checks}}

%% See `habit@agents@trusts-a-test-by-one-fault`.
### 1. Would a test fail?

Take the changed behaviour that matters most to a caller. Which test would notice if it broke? If the assertion and its inputs settle that, say so and go on. Otherwise break the
behaviour on purpose and run the tests. A test that rejects an invalid reading may not notice that the nearest valid one is rejected too.
Before you do, read [how to run and judge a targeted mutation](handbook:references/oracles.md#when-targeted-mutation-helps).

Before you call a surviving mutation a gap, establish that it builds, changes behaviour a user relies on and ran against the intended tests.
Look for wider coverage, including integration tests. If you could only check a narrow selection, say which tests missed the fault and
what remains unknown about the rest.

### 2. Where do the expected values come from?

Trace what the tests expect to its source. A value taken from the output of the code, or computed the same way, repeats its mistake. [Test oracles](handbook:references/oracles.md#find-a-comparison) helps to find an independent comparison.

### 3. What does an error leave behind?

Follow each new or changed way to fail to the caller that has to recover. What had already changed before it failed? Can the caller tell, and can it try again?

### 4. Can another path reach the same state?

Look for another writer, constructor, fast path or earlier refusal that skips the new rule. Can ordinary input reach it?
If the work adds a kind or a value, which list written by hand should name it too?

%% See `habit@agents@keeps-compatibility-for-nobody` and `design@methodology@adverse-conditions`.
### 5. What does nobody need?

Look for a guard against a case that nobody meets, and for an old form kept beside the new one. Who still uses it, or which promise covers it? Compare with the last release and not with the last commit.

%% The author believes it needless, and the test that would show the loss can be gone with it. See `design@methodology@lack-of-use-does-not-justify-removal`.
If the work removed or weakened a check or a test, read its comment and the commit that added it. Does that case still arise?

{{fragment:reviewer-beyond}}

### Where could the behaviour differ?

| What looks convincing | What to investigate |
| --- | --- |
| Every example works. | Try another supported representation of the same input or a boundary between two cases. |
| A repair prevents the reported failure. | Find other behaviours that depended on the mechanism that changed. Try one through its actual caller. |
| The documentation describes the code accurately. | Would a caller relying on that description still be surprised? |

%% See `design@methodology@adverse-conditions`.
### Does the requirement serve the use?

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

{{fragment:reviewer-end}}
