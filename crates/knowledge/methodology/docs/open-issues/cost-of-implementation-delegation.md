---
kind: question
---
# When does delegating implementation pay?

The owner recalls trying implementation delegation and then reverting it. Revisit the trade-off after exercising implementation design.

What we know of the earlier trial is in `design@methodology@whether-to-hand-implementation-to-an-agent`. On 25 December 2026 agents worked at the same time in this repository, and about 60 pull requests were
merged, from small repairs to a new command. The owner had asked for work whose design was settled. Nobody measured what that cost, or compared it with doing the work in one session.

## Context

Examine the earlier trial and its reasons for reversal. Compare real tasks whose architecture is settled. Count repeated orientation and verification by a worker, coordination, owner interruptions, integration and review repairs alongside any savings from parallel work or cheaper models.

## Why it matters

Independent verification can cost a worker as much as the main session would spend on the whole change. Dispensing with verification risks carrying a mistaken example into code.

## Possible resolution

Identify conditions where delegation pays without undermining verification or discretion. Record the evidence and decide whether to change the method.
