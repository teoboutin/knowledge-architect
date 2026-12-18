# Worker investigation discussion

L numbers refer to the public conversation excerpts in the transcript linked from the specification.
They retain the opening, capability experiments and checkpoints. Journal design and
unrelated implementation exchanges are outside this specification.

## Threads

### Investigation before integration `##worker-sequence`

Owner L32242 questioned the loss of capability. Agent L32425 proposed restoring
it early. Q118 initially left timing open. After the Stage I checkpoint the agent
proposed worker investigation first at L34162. Owner L34171 agreed. The agent reported the separate branch at L34390. Settled in
Status and audience. See `argument@worker-investigation@arg-1`.

### Ordinary tools `##ordinary-tools`

Agent L32425 and L32573, Q115, Q119–121. Owner L32434, L32582 and L34399 approved
access for all investigators. The owner leaned yes on Q121 with exceptional delegation possible. Settled in Launch and lifetime. See `argument@worker-investigation@arg-2`.

### Workspace ownership `##slot-ownership`

Agent L34390 proposed restoring edits. Owner L34399 questioned the premise.
Agent L34432 proposed disposable released slots. Owner L34441 leaned yes on
Q145 and agreed on manual allocation too. Owner L34506 confirmed application
to existing slots, declining the agent's transition rule. The owner replied “yes I think” to Q152 at L34640. We apply this to mutation recovery in released slots. Supersedes Q143. Settled
in Ownership and cleanup. See `argument@worker-investigation@arg-3`.

### Build cache `##slot-cache`

Depends on workspace ownership. Agent L34497 proposed preserving only the
assigned target. Owner L34506 agreed on Q147. Settled in Ownership and cleanup.
See `argument@worker-investigation@arg-4`.

### Selective delivery `##source-delivery`

Agent L32425 proposed separating initial context from access. Owner L32434
and L34399 approved. Agent L34534 proposed ordinary files and withholding
peer reports. Owner L34546 agreed on both and on the direction for edits.
Execution access follows from Q119–120. Settled in Evidence and judgement and Mapping tables.
See `argument@worker-investigation@arg-5`.

### Active descendants `##worker-lifetime`

Agent L34628 proposed bounded supervision in response to recorded hand-backs.
Owner L34640 agreed on Q151. Settled in Launch and lifetime. It conditions
release under `thread@worker-investigation@slot-ownership`.
See `argument@worker-investigation@arg-6`.

### Implementation boundaries `##worker-stages`

Agent L34628 proposed the division of responsibilities and three stages.
Owner L34640 approved the planning shape. The exact Rust names are suggestions.
Settled in Implementation sequence. See `argument@worker-investigation@arg-7`.

### Backup retention `##backup-retention`

The agent tested a backup pointing at a pre-rewrite tip in a temporary
repository using a synthetic backup ref. A released slot still held that
tip when the backup was dropped. Its next use removed the last holder.
Agent L35482 reported the trial. Given owner L35582, the agent judged
the existing check at deletion sufficient. Settled in Backup reachability.
See `argument@worker-investigation@arg-8`.

## Arguments

### Cost of relaying facts `##arg-1`

Owner L32242 on `thread@worker-investigation@worker-sequence`

> And having the main session answer such requests is certainly a waste.

### Discretion over resources `##arg-2`

Agent L32585 on `thread@worker-investigation@ordinary-tools`

> The relevant consideration is whether the operation consumes resources disproportionate to the assignment.

### Storage purpose `##arg-3`

Agent L34432 on `thread@worker-investigation@slot-ownership`

> Relinquishing a slot means relinquishing any expectation that its contents will survive.

Agent L34497 distinguished the recovery in `argument@worker-investigation@arg-9`
from guaranteed replay.

### Experimental residue `##arg-4`

Agent L34497 on `thread@worker-investigation@slot-cache`

> Ignored files survive ordinary cleanup, including experimental configuration files that could affect subsequent investigations.

### Unexpected questions `##arg-5`

Agent L32425 on `thread@worker-investigation@source-delivery`

> That is a particularly difficult prediction to make when we are asking reviewers to discover things we haven't anticipated.

### Handover uncertainty `##arg-6`

Agent L34628 on `thread@worker-investigation@worker-lifetime`

> A successful harness exit, however, doesn't establish that every descendant has terminated.

### Independent tests `##arg-7`

Agent L34628 on `thread@worker-investigation@worker-stages`

> In particular, I would introduce a typed representation of evidence delivery, separating the selection logic from writing files into scratch.

### Recovery window `##arg-8`

Owner L35582 on `thread@worker-investigation@backup-retention`

> backups are not worth preserving on time scales where such a thing truly matters either. And backups pointing to a commit from a slot seems like a weird situation

### Reconstruction cost `##arg-9`

Owner L34441 on `thread@worker-investigation@slot-ownership`

> The order of tool calls as write, edits and even bash commands could fairly easily be recovered from transcripts and reapplied to recover the exact same file. This truly defeats the whole premise IMO. It can be slightly costly, but the need for that would be a fairly rare occurence in any case.
