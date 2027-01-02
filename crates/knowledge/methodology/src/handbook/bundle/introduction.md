## Where to work

Each task needs its own files, index and branch. The **principal checkout** is the
first that `git worktree list` shows. Keep it available for other sessions.

{{fragment:concurrent-work}}

If the project integrates locally, all sessions have to share one principal checkout.
See [where contributions meet](handbook:references/setup/tools.md#decide-where-contributions-meet).

%% See `design@methodology@where-to-divide-work-for-review-and-merging`.
Commit often on your branch. A checkpoint lets you return to a trial or show an exact
revision to a reviewer. [Contribute](handbook:methods/contribute.md) covers the final history and the integration.

## Methods

%% See `design@methodology@recognise-design-work` for the trigger.
%% Keep repairs explicit. A reviewer can identify a defect without settling the design of its remedy.
**Read Investigate, Design and Record before any change**, including edits of
documentation and repairs during a review, and when someone asks whether a design
still fits. A one-line repair can reverse a choice that others rely on, and you learn that only by looking. So read them for a small one too, and then use them lightly.

%% See `design@knowledge@methods-together` and `design@methodology@repair-decisions`.
Several methods can apply at once. When the work changes, look at this list and at the
project's own standards again. For example, read Implement when a repair of the documentation
leads you to the code.

%% See `design@methodology@principles-and-methods-are-read-in-full`.
Read a method whole, with the project's additions at its end. Prefer your file reader, since a harness
cuts the output of commands more often. A cut can fall in the middle, so check for missing ranges.

Do not read again what you still have in full, unless it has changed. After a context compaction, restore the
principles, the assumptions and the methods you are using. A summary can keep what you concluded and lose when you have to ask the owner or stop. It can also keep the owner's "yes" without the question, so
read [how to find the exchange](handbook:references/knowledge/discussions.md#find-the-session) before you rely on it.

%% See `design@methodology@root-introduction` for why a line has no link.
The files in this list are under .knowledge-architect/handbook/methods/.

{{methods}}

## References

%% See `design@methodology@what-a-method-keeps`.
A reference goes deeper into one question. Where a method tells you to read one, at a step or when something happens, it is part of the method there, so read it then.
Otherwise judge from its line, or from what the method says, whether it would help. Look at the list again when your work raises a new
question, and open the page at the part that answers it.
The files in this list are under .knowledge-architect/handbook/references/.

{{references}}

## Tools and agents

- `{{command}} --help` lists the project's tools. If the build fails, read [what to check](handbook:references/setup/tools.md#a-project-command-does-not-start).
- As the main session, launch your harness's agents whenever a method calls for them or you
  judge that they help. You need not ask. Leave a long search to one, since what you read yourself stays in your
  context. The [handbook index](handbook:README.md) lists the roles. Ask the owner before you launch more than about
  ten at once, which can use a noticeable part of their quota, or any agent of another harness or billed separately.
- Read .knowledge-architect/local.md in the principal checkout if it exists. It has instructions for this machine.
