---
kind: question
---
# Does verification guidance discourage using documented project tools?

The owner suspects that agents may interpret “verify before relying”
as a need to investigate an unfamiliar tool's implementation even when
its documented operation would suffice. Recreating the capability or
choosing a familiar shortcut can then look cheaper. We have no direct
evidence that this explains a particular choice.

## Why this is worth investigating

During the engineering knowledge discussion the main session reused a
direct Claude helper where a managed investigation could have preserved
inspectable transcripts and detailed reports. See
`issue@orchestration@worker-activity-beside-reports`. Familiarity with
the helper and insufficient guidance on discovering managed operations
are also plausible explanations.

The v0.12.0 primer on verification treated prose as a lead and explicitly
included tools. The current investigation method speaks of consequential
premises. Compare `principle@verify-claims-before-reliance` and the
earlier failures reported in
`issue@methodology@verify-before-relying-lapses-recur-beyond-the-claim-check`.
There is a real cost to trusting an unsupported inference too.

## Leads

Compare real occasions when an agent used a documented operation,
reimplemented it or audited its implementation first. Look for what
uncertainty the extra work resolved. Separate these questions.

- What instructions are sufficient to try the documented operation?
- Does the result cover the particular input, revision and scope?
- What further claim about the tool itself needs independent evidence?

For example, help and a preview can explain how to dispatch a search.
A returned report alone cannot establish that the worker read a
particular source. A suspected defect in transcript capture can justify
examining the implementation. Revisit these distinctions when revising
investigation and the project introduction.
