# Examining the project without a proposed change

## Starting point after Q1419

The owner wants a way to ask where the project could be better even
when nobody has proposed a change or identified a defect. The name
Audit is provisional. It can suggest that we already know the standard
and merely need to check compliance.

Choose an **axis**, the quality or concern worth examining, and a
**subject**, the part of the project or use to start from. A recurring
concern can warrant another look even after sound individual changes.
Illustrative axes include completeness and correctness of the record,
simplicity of code, performance, methodology and user documentation.
These are examples, not an inventory to work through.

## How the owner proposes to work

- Start small enough to learn something that can change the next
  question. Follow a useful lead across the initial boundary or
  change direction as understanding develops.
- Combine investigation, review and design techniques. Avoid asking
  for a comprehensive analysis and a complete set of proposals before
  trying anything, then repeating the whole exercise until it converges.
- Often the useful result is a well-grounded issue. A repair or a small
  trial can also inform the next inquiry. Discovering a problem carries
  no general mandate to undertake a redesign.
- Look for new opportunities too. A substantially different approach
  can be worth investigating even if the current one fulfils its
  promises. Keep a promising lead distinct from a decision to pursue it.

## Questions to settle together

How should someone recognise this activity alongside an investigation
that explains existing behaviour or a review that challenges a proposal?
What name invites both finding defects and exploring alternatives?
Which techniques belong in one common method and which need a reference
for a particular axis? No change to the published Audit page yet.

## Earlier experience to examine

Compare the roadmap after Q102, the [migration method](migration-method.md),
the published Audit reference and its local checker addition. Look for
what made starting a large audit expensive and when pruning first helped.
See `design@methodology@convergence-count-scope` for how repairs can generate
new findings. `design@query@audit-inventory` concerns the narrower case
where someone needs to account for a whole collection.
