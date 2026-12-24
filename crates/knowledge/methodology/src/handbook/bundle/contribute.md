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

%% See `design@version-control@work-worth-protecting` and `design@history@old-head-kept`.
## Clear what the work left behind

Temporary material protects you while you work. Left in place, it makes
the next person stop and wonder whether it still matters. Look for what your
own work created.

- **A backup from a history rewrite.** Do this as soon as you have checked the
  rewrite, while the old branch is still there to compare. Check the files and
  the [historical documents](#prepare-a-history-others-can-follow). Then run the
  command the rewrite printed to drop its backup.
- **A backup you missed.** `cargo klarch history backups` lists those of every
  session in this clone. Each name contains its branch. Drop your own by name,
  since an age alone would take other people's too.
- **Slots and temporary branches.** Copy a report worth keeping from its scratch
  directory to a place beside the work it supports. Release the slots once nothing
  runs in them.
- **Scratch directories.** Leave them. `cargo klarch worktree prune` clears those of
  every session, and the owner decides when to run it.
- **Notes and files made for one trial.** Keep what someone would need to repeat
  a finding, with the finding.

Look at what something holds before you delete it. Leave alone what another
session made, and ask before removing anything the owner may want.
