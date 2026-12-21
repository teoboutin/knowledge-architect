# Contribute

Prepare the change against the branch that will receive it. A conflict
discovered after review can change the very behaviour a reviewer examined.
For [intermediate reviews](handbook:methods/review.md), tell the reader
which parts are ready and what remains open.

%% See `design@methodology@repair-decisions`.
A failed check or conflict can leave you choosing between two
different behaviours. For a code repair, use [Implementation](handbook:methods/implement.md)
to examine what the change affects. Reopen [design](handbook:methods/design.md)
when the choice itself needs reconsideration.

## Essential responsibilities

- Verify the contribution before integration. Run the applicable checks
  before requesting any further review of the integration candidate.
- Confirm that verification and review cover the result being integrated.
  If a repair or a change to the base affects an earlier conclusion,
  repeat the relevant checks and seek reassessment where needed.
  Earlier independent scrutiny counts wherever its conclusions still hold.
- Establish what the owner has authorised you to integrate and publish.
  A standing delegation may already answer either question.
- Confirm the outcome before retiring working material. Preserve unrelated
  work and branches that still serve a purpose.

%% See `design@methodology@procedure-replacement`.
{{fragment:integration}}
