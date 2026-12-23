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

%% See `design@methodology@configured-workflow`.
{{fragment:mandatory}}

- Verify the contribution before integration. Run the applicable checks
  before requesting any further review of the integration candidate.
- Confirm that verification covers the result being integrated. If a repair
  or a change to the base affects an earlier conclusion, repeat the
  relevant checks.
- Confirm that someone independent answered each
  [question the work raises](handbook:methods/review.md#which-questions-does-the-work-raise)
  and looked at how the parts fit together. Work beyond a trivial correction
  needs a reader even if you saw no question.
  Work added since the review raises its own. Whether a repair or a rebase
  deserves another reading is a matter of judgement.
- Establish what the owner has authorised you to integrate and publish.
  A standing delegation may already answer either question.
- Confirm the outcome before retiring working material. Preserve unrelated
  work and branches that still serve a purpose.

%% See `design@methodology@execution-boundaries`.
## Prepare a history others can follow

Your **working history** can include frequent checkpoints. Read the
**contribution history** as someone trying to understand why the
changes belong together. Can they follow a refactor separately from
the behaviour change it enables? Keep useful divisions. Where project
rules permit a rewrite, consider regrouping changes that only make
sense together.

Preserve historical work documents through integration. A plan and
its reports can disappear if you combine the commits that introduced
and retired them. Comparing the final trees would miss that loss.

Before giving up the original history, try retrieving those documents
from the proposed history. Follow the pointers given to reviewers and
successors. Update handoffs if the revisions they name will disappear.
If the integration procedure itself squashes commits, arrange for
the documents to survive first. See [retiring a plan](handbook:methods/plan.md).

%% See `design@methodology@procedure-replacement`.
{{fragment:integration}}
