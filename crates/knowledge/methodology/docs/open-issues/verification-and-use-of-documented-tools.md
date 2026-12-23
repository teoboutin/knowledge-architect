---
kind: question
---
# How much verification helps when using a documented tool?

The owner suspects that agents may interpret “verify before relying”
as a need to investigate an unfamiliar tool's implementation even when
its documented operation would suffice. Recreating the capability or
choosing a familiar shortcut can then look cheaper. We have no direct
evidence that this explains a particular choice.

## Why this is worth investigating

The owner recalls seeing agents here invest considerable effort reading
the checker implementation before writing checked syntax, including
when the old primer explained the syntax in detail. This is testimony
about repeated behaviour. Its frequency, motivation and payoff are
uncertain. Distinguish missing instructions from reluctance to rely on
ones that are available. The owner also sees a positive interpretation.
Checking can be exactly the behaviour the instruction was meant to
encourage. The cost of the chosen check may still be excessive even
when the question is worth settling.

During the engineering knowledge discussion the main session reused a
direct Claude helper where our own worker manager, since removed, could have
preserved inspectable transcripts and detailed reports. See
`issue@transcript@worker-activity-beside-reports`. Familiarity with
the helper and insufficient guidance on discovering the manager
are also plausible explanations.

The v0.12.0 primer on verification treated prose as a lead and explicitly
included tools. It also specified reference syntax under the checker
model and the account of where knowledge goes. An agent could reasonably
read the first instruction as applying to the second. The same primer
allowed verification by observing a run. Investigate now distinguishes using a
documented operation from establishing its behaviour or completeness.
Compare `design@methodology@testing-an-answer` with the
earlier failures reported in
`issue@methodology@verify-before-relying-lapses-recur-beyond-the-claim-check`.
There is a real cost to trusting an unsupported inference too.

## Leads

Compare real occasions when an agent used a documented operation,
reimplemented it or audited its implementation first. Look for what
uncertainty the extra work resolved, whether it changed the outcome
and whether a cheaper observation would have settled the same question.
Separate these questions.

- What instructions are sufficient to try the documented operation?
- Does the result cover the particular input, revision and scope?
- What further claim about the tool itself needs independent evidence?

Compare writing a documented citation and checking the document,
investigating an unexpected rejection, and making a claim about what
the checker accepts across all Markdown contexts. For the first task
the documentation specifies the intended convention. A successful
check alone cannot tell the author whether a pointer was recognised
or silently ignored. If that distinction matters, a lookup from the
target can test this use directly. Examine whether a visible indication
of recognition would reduce the need to inspect the scanner.

For example, help and a preview can explain how to dispatch a search.
A returned report alone cannot establish that the worker read a
particular source. A suspected defect in transcript capture can justify
examining the implementation. Revisit these distinctions when revising
investigation and the project introduction.
