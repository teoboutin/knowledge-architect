# knowledge-architect-methodology

Internal guidance assembly and delivery for knowledge-architect.

## Interface map

`path@methodology@src/lib.rs` exports `CRATE_DIR` and `PACKAGE` for the
binary's build origin check and `component_dir` for its source walk.

`path@methodology@src/delivery.rs` defines `Document`, `DeliveryBudget`,
`Cursor` and `Delivery`. Publish the exact result of `Document::bytes`
before offering a page through a transport. Its SHA-256 is the artifact
handle in the cursor. Use the same document for continuation and recovery.
A page identifies its units and byte ranges. Inspect missing ranges
against the full artifact. Request guidance directly without piping or
redirecting command output.

## Selection

`path@methodology@src/guidance.rs` defines `GuidanceRequest`, `Activity`,
`Role`, `Purpose`, `Condition`, `Guidance`, `Selection` and `Reason`. Call
`assemble` with the project additions and inspect the decisions separately
from the delivered text. Supply observed conditions from Work. For an
independent query the condition set can be empty. Explicit topics retrieve
conditional instructions within the requested role.

The first activity is `ground`, for design, audit and intake. Its main
session topics are `scope`, `selection`, `verification`, `routing` and
`recheck`. The latter two apply on `decision-pending` and `input-changed`
respectively. The seed reviewer receives `scope` and `selection`. The
searcher receives `coverage`, `verdicts` and `report`, plus `repair` on
`report-rejected`.

## Project additions

The caller supplies the tracked `path@knowledge-architect@.knowledge-architect/methodology.toml`
to `Project::parse` from `path@methodology@src/project.rs`. Use the default
project only when this source is absent. Treat a read or validation failure
as a blocked request. This interface is internal until adoption and cutover.

```toml
version = 1

[fragments]
register = "Check the listed register titles for missing subjects."

[[addition]]
id = "review-register"
activity = "ground"
role = "seed-reviewer"
when = ["input-changed", "decision-pending"]
text = """
%% Reason for maintaining this project check.
{{fragment:register}}
List missing subjects in the omissions report.
"""
```

Use `main`, `seed-reviewer` or `searcher`. Omit `when` for every invocation
of that role. Any listed condition activates the addition once. Retrieve
it explicitly as `project/review-register`. Active additions follow the
common brief in declaration order. There is no replacement field.

Names start with a lowercase ASCII letter and contain lowercase ASCII
letters, digits and hyphens, at most 64 characters. The
`knowledge-architect` prefix is reserved. Use whole lines for fragment
references and start maintenance comments in column one with `%%`.
Close fences within each source. Indented comments and comments within
fences are errors. Fragment references can nest. Validation bounds expansion to 64 nested
levels and 1 MiB across fragment definitions and additions, counting a
line ending for each line. Keep machine-local content out of this source.

## Main activities

Use `Activity::MAIN` for direct activity names. Assemble with role
`main` and no search purpose. Choose `ground` with a purpose for
search roles. The two forms are disjoint. Give each project addition
its intended activity. A response includes ordered sections with their
origin, followed by any active project additions.

The migration comparison in `path@methodology@tests/port.rs` checks
the installed suite against a frozen inventory under tests/baseline.
The source list records SHA-256 and project-relative path. The other
files group duties and decisions by destination. Reconcile changes
before updating a digest. The check detects drift and missing names.
It takes an independent reading to detect lost meaning.
