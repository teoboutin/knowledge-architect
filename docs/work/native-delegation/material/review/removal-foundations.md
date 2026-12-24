# Foundations review: b12a4c865 against origin/main (3073f9161)

Questions asked
1. Do the remaining commitments fit together and say what the owner wants?
2. Did either removed goal protect something that nothing else now does?
3. Do the reworded assumptions and principles still hold and guide the designs that rely on them? Does a remaining design rest on a removed commitment?

## Starting point

I did not see the authoring session's replies at the start. My context held the owner's global
instructions and a copy of AGENTS.md from before this branch; I read the current map in the checkout.
I read the plan's reasons before judging the goals, so my view of the removal is not blind to the ruling.

## Conclusions

1. Yes. Both removals are the owner's explicit rulings, and the goals file needs no other edit.
2. No outcome the owner still wants is unprotected. Availability, concurrency and continuing an exchange
   are now only good practice, which the owner accepted with those consequences in front of them.
3. The four rewordings are faithful. One principle, `managed-resource-lifetime`, now depends on a check in
   the review method that can say "free" while work continues (finding 1). No remaining design cites or
   argues from a removed goal.

## Findings

### 1. The check that now carries `principle@managed-resource-lifetime` can give a false all-clear (demonstrated defect, worth repairing before merge)

The principle says that without evidence that the next user can take over, the resource stays out of reuse.
The branch rewords its end to "establish that the work using it has stopped". The manager used to supply
that evidence. The review method now does ("Collect the report before releasing the checkout"), with a `find /proc ... cwd` listing.
Its only stated limit is a command that uses the slot from elsewhere. Two ordinary cases also give an empty list.

**a. The agent itself is still working.** A native agent is not a process in the slot. While I was
reviewing from slot 5, the method's command for slot 5 printed nothing. The earlier text said "Check that
the agent and the commands it started have ended". The branch dropped the agent half, and the replacement cannot see it.
The incident of 22 November in `design@methodology@worker-lifetime-delivery` is this case: two auditors
were still working and their checkouts were removed. Between commands, the new check would have shown neither.
That subject says the listing "finds most survivors", and `issue@harnesses@a-dispatched-agent-can-hand-back-while-its-own-agents-run`
points to it as what a caller checks. Neither says that it misses a live agent.

**b. The main session runs in the Codex sandbox.** I started a `sleep` in a directory of my scratch.
- outside: `/proc/1049981/cwd`
- `codex sandbox -c sandbox_mode=workspace-write -- find /proc ...` (codex-cli 0.179.0): empty, exit 0
- default `codex sandbox`: empty; /proc showed 4 processes
Errors go to /dev/null, so nothing hints at it. Setup describes `workspace-write` as a mode adopters use.
The investigator had warned of this (material/removal/execution.md:129-131: "an agent inside it may find nothing"),
and the removed `design@orchestration@coordinator-recovery` recorded it. I found it in neither the grounding nor the methods.
`grounding@knowledge-architect@termination-evidence` omits it.

Consequence: the session releases the slot, and the next take resets it under live work.
Limits: I used the sandbox helper, not a live Codex session. With full access the problem should not arise. (a) needs no unusual setup,
though our roles tell agents to launch no others, which makes it rarer.
Possible repair: restore "check that the agent has ended, in the harness", and state both limits beside the command and in the grounding.

### 2. The subject around that principle still names the old responsible party (defect in the record, small)

`design@knowledge-architect@resource-handoff`, table "Which decision belongs to whom?": "The tool managing a process or checkout must
account for its use through handoff and recovery." No tool of ours manages a process now. The pool holds a lease until
someone releases it and does not look at processes. The session has to supply the evidence, as the plan and the review method say.
Case: a contributor reading this row could take a successful `worktree release` as the tool's assurance that the slot is free.
The next paragraph ("First take away its permission to start, then look for it") lost its subject with
`design@execution@worker-scope`. A reader cannot tell what permission that is for a native agent.
The principle's title, "resources our tools control", still fits checkouts. I would leave it.

### 3. What "in combination" means is recorded only in the plan (knowledge at risk, small)

`goal@supported-agent-harnesses` promises several harnesses "in combination". The plan reads this as sessions of different harnesses on
one project. The session told the owner so after they agreed to keep the goal, and they did not object.
`design@knowledge-architect@supported-clients` says "Maintain each alone and together" and then that a session wanting a worker from
the other harness can use its command line. It never gives the reading. Once the plan retires, someone could cite the goal to restore
cross-harness workers, which the owner "barely" needs (Q1448). The plan said to revise this statement. The part about
backends was revised and the reading was not added. One sentence in that subject would do. The goal's words need no change.

## What the removed goals protected

| Outcome | Where it stands now |
| --- | --- |
| Substantial work entrusted to agents | `goal@extensive-agent-assistance` |
| Independent investigation | `goal@independent-review` for reviews. The methods for investigators. |
| Not repeating an investigation | `goal@lifetime-economy`. The review method says to continue the same agent. |
| Main agent available, concurrent work | The review method only. Accepted at Q1460. |
| Quality comparable to the harness | Moot, since the harness supplies it |
| Tools that select and combine project knowledge | `goal@discover-and-use-project-knowledge` |
| A project building its own tools on the model | `goal@project-specific-capabilities` |
| Our developers composing agents with mechanical steps | Given up (Q1449): "an excessive commitment compared to the means I have" |

Q1452 had described the delegation goal too narrowly. Q1460 named the three missing outcomes, and the owner replied that the goal
"only made sense if we were the ones providing the mechanism" (spelling mine). That is informed consent to the loss.

## Reworded assumptions and principles

| Entry | Judgement |
| --- | --- |
| `assumption@main-session-coordination` | Holds. Transcripts replace the journal. The harness can delete them, which the subject says, and the assumption already tells readers to check what is available. |
| `assumption@cooperative-participants` | Holds. Its text is unchanged. The new application (`agent-definitions`) relies on what it says about agents' good faith. The lost one, the role at the reviewed revision, is covered in the same subject. |
| `principle@consider-portability` | Holds. Only the example changed, and it is accurate. The method offers no check outside Linux; `platforms-served` says so. |
| `principle@managed-resource-lifetime` | Holds, and the wider wording is right. See findings 1 and 2. |

## Challenges the work withstood

- Citations of either goal at HEAD are only "former goal" mentions in plans. No design or method cites them. `cargo klarch check` passes.
- I searched the remaining designs, issues and methods for orchestration, workers, backends, supervision and MCP, to find uncited reliance.
  What remains is history or generic use of "worker".
- The goals' opening, the group introductions, AGENTS.md and README promise no orchestration. The removed goals' group has no introduction, so
  its other members inherit nothing different.
- `query` partitions keep a reason of their own, and the owner left their fate open.
- Tried: a contributor proposes a new worker manager. No goal asks for one, and `supported-clients` explains why ours was dropped.
- Tried: someone drops "continue the same agent" from the review method. Only the cost goal now objects. The owner accepted that.
- A lease never expires on its own, so ending the process-tied leases does not by itself hand a slot to a second user.

## Not examined

I read all the owner's messages in session c751a0e2 and the agent turns around the goals, Q1448-1472 and the removal, not every agent turn.
I did not run the transcript view with tool calls. I did not review the code removal or the moved grounding beyond what these commitments need.
No paid run was made. Every process I started has ended, and the slot is unchanged.
