---
kind: design
---
# An item re-exported into the consumer interface is hard to see from the crate that defines it, and a fine split into crates makes such chains common

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

Under decision “re-exported-item-is-interface-at-the-consumer-s-path”, an item a crate of
the consumer interface re-exports is in the consumer interface, while the crate that defines it may
stay internal. A session editing that lower crate learns which of its items are re-exported only by
following `pub use` chains up the dependency graph. The more finely a project is split into crates,
the more such chains it has. For now this rests on the reviews and on design heads that list
correctly what is in the consumer interface.

## Details

### What

Instances, in this repository at the commit that opens this entry:

- `path@cli@src/lib.rs` re-exports `Document`, `Finding`, `Manifest` and `Model` from
  `knowledge_architect_check`, which re-exports them from `path@model@src/lib.rs`: four types of
  `model` are consumer interface two crates down, by `grep -rn "pub use " crates/*/src/lib.rs`.
- `path@testing@src/lib.rs` re-exports items of `knowledge_architect_check::run`.
- The status line an internal crate carries, per decision “crate-status-line-cites-the-interface-head”,
  excepts the items a crate of the consumer interface re-exports, without naming them, as the
  crate-level documentation of nine crates of this repository states it, `path@check@src/lib.rs`
  among them.
- decision “documentation-lints-asked-where-the-review-relies” asks the documentation
  lints of the crate that defines a re-exported item, since a lint fires in the defining crate and
  never in the re-exporting one: the session that sets up the lints has to find those crates too.

An open question beside the instances: a type of an internal crate can reach a consumer through a
signature of the consumer interface with no re-export, such as the return type of a public function
of a crate of the consumer interface, which a consumer can then name only through that function.
Whether such a type is in the consumer interface is not established:
decision “re-exported-item-is-interface-at-the-consumer-s-path” speaks of a re-exported
item, and no head of agent-skills rules on a type reached through a signature alone. If it is, the
documentation-lint ask, which covers a crate that defines a re-exported item, leaves its defining
crate uncovered, and its status line tells a session the API may change in any release.

Suspected mechanism, in one sentence: the consumer interface is decided at the crate a consumer
depends on, while the code, its edits and its lints live in the crate that defines it, and nothing
mechanical maps one to the other.

The owner reported thinking that the wider cause may be guidance that leads a project to split into
crates too finely; that this repository could hold the `klarch` binary as one crate of layered
modules, with crates for `mutate` and `gates`, which would be easier to manage; and that the design
concentrated in one Component this way might no longer matter much, now that the design search
procedures and other parts of the workflow are narrowed. The session's hypothesis for the last
point, not measured: the record search packs its units by subject, not by Component. Not merging
this repository's crates now, over merging them: the owner ranked the size of that change above the
easier management the owner reported for one crate, which no goal ranks. The installed criteria of a
Component, skill “knowledge-architect-component-creation”, decided in
decision “component-cut-grounds”, already refuse a second reason to change as a ground
for a split; whether the crates of this repository each meet a ground they admit is not
judged. Two premises to measure before any decision: the size of the design home a merged
Component would hold against the 40000-word bound of a unit of `cargo klarch worklist`,
the former query decision `worklist-bound-is-40000-words`, and the
number of re-export chains each layout gives.

Options named, none weighed: the status line naming the items or paths it excepts; a command or a
check that lists the re-exported items of each crate, for instance from rustdoc's JSON output; a
rule that a crate of the consumer interface wraps an internal type rather than re-exporting it;
fewer crates, so that fewer chains exist.

### Why it matters

A session that edits an internal crate and misses a re-export changes the consumer interface while
the crate's status line, per decision “crate-status-line-cites-the-interface-head”, tells
it the API may change in any release: a break an intended consumer meets, which strains
decision “re-exported-item-is-interface-at-the-consumer-s-path” and goes against
`goal@coherence-across-contributions`, and which the reviews and the heads catch only where they list
the item. If the wider cause is a split too fine, it bears on
decision “component-cut-grounds”.

### What would close it

The discussion of the re-entry point, ruling how a session editing a crate finds its items of the
consumer interface, and whether the installed criteria or this repository's split into crates
change; or the owner's ruling that the reviews and the heads suffice.

### Re-entry point

A design discussion under skill “knowledge-architect-design” on the split of a project into crates,
or on how the consumer interface is found from the crate that defines an item, opened on the
owner's word; or a break of the consumer interface traced to a missed re-export.

### Leads

- `issue@knowledge-architect@component-heads-may-argue-a-criterion-by-a-second-reason-to-change`
  asks whether heads of this repository argue its Components on a ground the criteria refuse, the
  question this entry leaves not judged.
