---
kind: question
---
# How much verification helps when using a documented tool?

The owner suspects that agents may interpret “verify before relying” as a need to investigate an
unfamiliar tool's implementation even when its documented operation would suffice. Recreating
the capability or choosing a familiar shortcut can then look cheaper. We have no direct evidence
that this explains a particular choice.

The owner recalls seeing agents here invest considerable effort reading the checker
implementation before writing checked syntax, including when the old primer explained the syntax
in detail. This is testimony about repeated behaviour. Its frequency, motivation and payoff are
uncertain. Distinguish missing instructions from reluctance to rely on ones that are available.
The owner also sees a positive interpretation. Checking can be exactly the behaviour the
instruction was meant to encourage. The cost of the chosen check may still be excessive even
when the question is worth settling.

The v0.12.0 primer treated prose, tools included, as a lead that needs evidence, and also
specified the syntax of references. An agent could reasonably apply the first to the second.
Investigate now distinguishes using a documented operation from establishing its behaviour or
completeness, as `design@methodology@testing-an-answer` explains. Whether agents act differently
since is what we do not know. There is a real cost to trusting an unsupported inference too, and
the same design has four cases.

## Leads

Compare real occasions when an agent used a documented operation, reimplemented it or audited
its implementation first. Look for what uncertainty the extra work resolved, whether it changed
the outcome and whether a cheaper observation would have settled the same question.

Writing a citation is a good case to watch. The documentation gives the form. A successful check
alone cannot tell the author whether a pointer was recognised or silently ignored, and a lookup
from the target can. Examine whether a visible indication of recognition would reduce the need
to inspect the scanner.
