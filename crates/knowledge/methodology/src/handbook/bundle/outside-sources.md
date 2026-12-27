# Learn from outside the project

%% See `design@methodology@learning-from-other-systems`.
The part on replacing a system also helps when you replace a part of this project. Use this page with [Investigate](handbook:methods/investigate.md), which says how to test what you find and when
to discuss a [larger survey](handbook:methods/investigate.md#how-far-to-take-a-survey).

## What could another source establish?

A project may know which results
it needs to reproduce. To understand why a numerical routine loses
precision, you might need a description of the algorithm, the library
version in use and a calculation on the project's own data.

| Purpose | Where to start | What to watch for |
| --- | --- | --- |
| Establish an external fact | Compare a dependency's documentation with a run on the relevant version. | An observed behaviour can change without breaking a promise. |
| Interpret an external requirement | Read the applicable edition of the specification, including definitions and exceptions. | Another implementation can illustrate a reading and still violate the specification. |
| Survey prior art | Find another system facing the same engineering difficulty. Trace its solution through a difficult case. | A mechanism may depend on conditions we cannot assume. |
| Explore available capabilities | Try a library or tool against an important use and a likely failure. | Similar feature names can conceal different guarantees. |
| Understand a predecessor | Follow what users supplied, understood and relied on through the earlier system. | Copying the interface can still lose a distinction its users needed. |
| Acquire technical understanding | Look for a derivation or worked example. Try a case near the limits of its assumptions. | A result for independent measurements may fail when two readings share a source of error. |

## Which ideas transfer?

Name the difficulty in terms another field might recognise. Suppose
you need to show which explanations depend on a disputed finding.
A build system also has to find things affected by a change. Follow
how it discovers dependencies and what happens when one goes undeclared.

Try its approach here. Following incoming citations can identify
explanations worth checking. An author may have relied on the same
finding without citing it. What would let you claim that you found
every use? The survey can suggest a useful search even when you cannot
transfer the other system's guarantee.

Look for the conditions that make a mechanism work. Compare an
ordinary use with one where those conditions fail. Keep what you
observed separate from what you infer would work here.

## When replacing an existing system

Try a task familiar to a user of the old system. Follow the input,
choices, outputs and failures. Which distinctions does the user rely
on? Where can they still make those distinctions in the replacement?

Suppose a study produces many files but the researcher declares a
subset for verification. A new tool lists every output. Can someone
still tell which files must be checked? Try writing the verification
command using the new interface.

A missing distinction can expose a lost capability, a need now met
elsewhere or a difficulty that disappeared with the old approach.
Recover why it mattered before deciding which. Try this within a
project too, especially when a refactor moves a responsibility.
