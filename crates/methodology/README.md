# knowledge-architect-methodology

Internal guidance assembly and delivery for knowledge-architect.

## Interface map

`path@methodology@src/delivery.rs` defines `Document`, `DeliveryBudget`,
`Cursor` and `Delivery`. Publish the exact result of `Document::bytes`
before offering a page through a transport. Its SHA-256 is the artifact
handle in the cursor. Use the same document for continuation and recovery.
A page identifies its units and byte ranges. Inspect missing ranges
against the full artifact. Request guidance directly without piping or
redirecting command output.
