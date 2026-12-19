---
kind: todo
---
# The refusal of a plan's file cited by its path from the plans anchor names no relative link, even in the plan's own `README.md`

## Summary

A `path` reference from the `plans` anchor to a file inside a plan's directory, such as
`path@plans@specs/<spec>/deliberation.md`, written in that spec's own `README.md`, is refused with
the cause `PlanDocumentByPath`, whose repair names the plan's form alone, as `spec@plans@<spec>`.
It does not name the relative navigation link by which that `README.md` reaches the file beside it,
which the repair of the same pointer written at the plan's own anchor, `path@<spec>@deliberation.md`,
names there.

## Details

### What

- The site: `anchored_target` in `path@model@src/resolver.rs` returns `Cause::PlanDocumentByPath`
  where `plan_document` names a plan for the target, before the deepest-anchor rule; that cause's
  repair, in `Cause::texts_at`, is "cite it as `<form>`; a plan document has one name, so `show`
  finds every citation of it", whatever document the reference stands in. These Rust items are
  named in prose, per `issue@model@a-rust-item-named-in-prose-has-no-checked-form`.
- The causes `AtMilestone` and `AtSpec`, of a `path` reference written at the plan's own anchor,
  carry a `PlanLink`, and their repair gains the clause "from this `README.md`, reach the file by a
  relative navigation link, `[<rel>](<rel>)`" where the reference stands in a `README.md` inside the
  plan whose directory holds the target, per `design@model@plan-document-path-citation-refused` and
  `design@check@links-are-navigation-rows`.
- Found by a record searcher at the grounding of the change that gave those two causes the clause;
  not reproduced through the binary. The two forms a session can write from a plan's `README.md`
  for a file beside it are therefore told apart: one names the link, the other does not.
- Not established: whether a session writes the `plans`-anchored form from a plan's own
  `README.md`; the instance that opened the work wrote the form at the plan's own anchor.
- A constraint on a fix: `PlanDocumentByPath` has no plan directory at hand where its plan is
  deleted, and `plan_document` returns the form alone; a fix computes the plan's directory beside
  the form, and gives the clause only for a plan the tree holds, since a link to a deleted plan's
  file dangles.

### Why it matters

`design@check@finding-names-the-repair` asks a refusal to name the repair of its case; from a plan's
own `README.md`, the one form legal for a file beside it is the relative link, so a session met by
this refusal there may write the pointer in words, which `design@knowledge-architect@plain-text-is-no-repair`
refuses as a repair, against `goal@documentation-stays-consistent`.

### What would close it

`PlanDocumentByPath` carries the plan's directory and the target where the plan exists and the
reference is a `path` one, and its repair gains the same clause as `AtSpec`'s under the same site
condition; with a test in `path@model@src/resolver.rs` over a spec and a milestone with a slice,
shown to discriminate by `cargo x mutate`.
