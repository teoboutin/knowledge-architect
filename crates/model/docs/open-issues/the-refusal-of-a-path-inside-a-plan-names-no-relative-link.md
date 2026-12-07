---
kind: todo
---
# The refusal of a `path` reference at a plan names no relative link, the form a plan's `README.md` uses for a file beside it

## Summary

A `path` reference at a milestone or a spec is refused, and the finding's repair names the forms
that cite the plan document whole and its items. It does not name the relative navigation link by
which a plan's `README.md` reaches a file beside it, such as `deliberation.md`, so a session that
meets the refusal while writing such a pointer in the `README.md` finds no form, and writes the
pointer in words.

## Details

### What

The instance: C2 of 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow, on a
tree at `v0.11.0-385-gb10326fb`. A row of the Names table of a milestone's `README.md` pointed to
the milestone's own `deliberation.md`; the checker refused the `path` reference at the milestone,
"names the milestone … which carries no path kind", and the session wrote "this milestone's
`deliberation.md`" in words, which no check judges.

The repairs, in `path@model@src/resolver.rs`, for the cases `AtMilestone` and `AtSpec` of the
function that renders an unresolved reference, name for a milestone the form of a slice spec, of
the milestone document and, from inside the milestone, of its items, and for a spec the form of the
spec and of its items, each ending "a plan document has one name, so `show` finds every citation of
it". The form they omit is decided by
`design@model@plan-document-path-citation-refused`, "A plan's `README.md` reaches the files beside
it by a relative navigation link, per `design@check@links-are-navigation-rows`", and stated by the
planning skill's plans layout. Two tests read the message, in
`path@testing@tests/checks_over_mocks.rs` and `path@check@src/check/references.rs`: both read its
first part, and the first also reads that the milestone's repair names the form of a slice spec of
the mock's milestone; neither reads the whole repair.

Ruled out: a missing checked form. The relative link resolves, and the file's other proposal, a
`path` form inside a plan, would reverse `design@model@plan-document-path-citation-refused`.

### Why it matters

`primer@checker-model` says "A finding names its repair": a repair that omits the one form legal
where the pointer stands sends a session to plain text, which `principle@plain-text-is-no-repair`
refuses as a repair, against `goal@documentation-stays-consistent`.

### What would close it

The two repairs gain a clause naming the relative link from the plan's own `README.md`, such as
"; from the plan's `README.md`, a file beside it by a relative navigation link", with a test that
the refusal's repair names it, shown to discriminate by `cargo x mutate`.
