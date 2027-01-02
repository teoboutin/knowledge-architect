---
kind: question
---
# Do design discussions involve the owner as they want?

The owner found the 0.12 design skill very good at involving them. With 0.14 they reported that agents were "not properly and reliably presenting arguments and alternatives, and questioning my words", and "jump into implementation overly fast". The method Discuss answers that, per `design@methodology@a-discussion-shows-how-ideas-were-tested` and `design@methodology@nothing-is-built-while-a-discussion-is-open`. Its form was tried in
the discussion that settled it, on 30 December 2026. The owner wrote there that two messages were "considerably more helpful to me than anything I saw since v0.13". That was one discussion, with an agent that had just argued for the form.

## What to look at

- Does an agent open a discussion by itself, and does it still hold the form after many rounds and a compaction?
- Does it test the ideas of the owner, also when it has work waiting, and does it propose a substantially different design?
- Does it wait with building, and does that cost too much when the owner is away?
- Does the part on code happen, and does the owner catch something there?
- Is a list of goals and designs still doing work, or filled in by habit? Have made-up alternatives come back, in messages or in commits?
- Are the messages still short enough to read in full?
- Does the agent recommend a plan first where the owner would want one? They have "not gone once through a design session followed by writing a clean plan, then autonomous implementation" since 0.12.

Check first that no older design skill leads the discussion, such as the plugin with the old threads and tables. Check also whether personal instructions on the machine send the session to a discussion, since an agent
then does not open one by itself. See `design@knowledge@learning-from-our-own-use`.

## What may follow

- The owner wants to "clarify the record and maybe goals with my expectations on this subject". We proposed to
  leave `goal@design-with-agents-as-counterparts` and `goal@owner-participation-in-design` alone until some discussions show what they should say.
- They also want to try the whole loop on a new feature in a project whose record is in order, "starting with design, planning, implement and review".
- The summary of the record before a merge is new too. The owner finds it "quite useful" after the first two. If later ones forget entries that mattered, see `issue@query@no-command-lists-the-entries-that-differ-between-two-commits`.

The issue can close when the owner has held design discussions with the method and says that it involves them as they want.
