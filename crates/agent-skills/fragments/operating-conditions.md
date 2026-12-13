%% The rule is `principle@code-designed-for-its-operating-conditions`; one fragment, hosted by the
%% design skill, which applies it in the conditions thread, and the development skill, which applies
%% it when the session writes code and at the triage of the adversarial review, per
%% `design@agent-skills@shared-text-fragment`.
**Code is designed for the operating conditions its Component states, where it states any.** A
failure that only a situation outside them produces is no defect, and a repair that serves only
such a situation is not made. With none stated, every situation is in scope. Whether a Component
states operating conditions, and which, is its project's choice.

- **Where they are stated.** In one head of the Component's design home, written when a design or
  the triage of an adversarial review first needs it, and only where its reason passes the record gate of `primer@record-gate` and a
  placement test of `skill@knowledge-architect-decision-recording@what-earns-a-head` places it. A situation is **inside** the operating
  conditions where no such head of the Component excludes it. The **intended use** is the uses the
  project's goals serve. Whether the line falls between a concurrent actor during a run and an
  unusual state that exists before it is each Component's to decide in that head.
- **What is still owed outside them.** No correct result, no recovery and no cleanup. A guard is
  kept, or added, only where it is one check at a site that already performs the operation, such as
  a compare-and-swap, or a read of the destinations before a batch of writes. A failure the code
  itself observes is still reported, by the exit code its command owes; the detection of a situation
  the code cannot see is not owed.
- **When a situation is added to them.** Where it is outside the intended use, and covering it
  needs more than such a guard of one check. A situation that a system the project is developed or
  delivered on produces in ordinary use is never outside the intended use. The session argues the exclusion and records it in the head; an exclusion of a situation an actor reaches
  through an input the code accepts argues why no review need cover it, since the adversarial
  review is the one that attacks accepted inputs. Where only one of the two holds, the situation
  stays inside: inside the intended use, it is never excluded; outside it, with a cover that is a
  guard of one check, the guard is made.
- **One site, at design.** Where the operating conditions leave a case the code would handle at
  several sites, look for a shape that handles it at one site, in the design discussion and when
  writing the code. For example, a command that writes several files computes each write as a path
  and its bytes from pure functions, checks every destination once, then writes all: where the
  operating conditions exclude a concurrent writer during the writes, such a writer leaves a state
  not cleaned up.
