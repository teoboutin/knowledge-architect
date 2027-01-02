---
kind: question
---
# Do design discussions involve the owner as they want?

The owner found the 0.12 design skill very good at involving them. With 0.14 they reported that agents were "not properly and reliably presenting arguments and alternatives, and questioning my words", and "jump into implementation overly fast". The method Discuss answers that, per `design@methodology@a-discussion-shows-how-ideas-were-tested` and `design@methodology@nothing-is-built-while-a-discussion-is-open`. Its form was tried in
the discussion that settled it, on 30 December 2026. The owner wrote there that two messages were "considerably more helpful to me than anything I saw since v0.13". That was one discussion, with an agent that had just argued for the form.

## What to look at

- On 2 January 2027 the agent that had written these steps took them twice in the discussion they came from. The first line claimed searches that had not been made. The second named its search rightly, and left out the strongest objection and an idea that the owner had brought in the same answer.
- Does an agent still number an idea that comes inside an answer, and search before a choice stands, above all when the answer releases work? Is the line on why a choice stands true, or filled in by habit? If agents still give way, try giving a discussion a session of its own before you add to the text. Under 0.12 that was common, per `grounding@methodology@where-agents-gave-way-to-the-owner`.
- Do threads stay few, and does the last round over the whole ever change anything?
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

- The goals on designing together now carry the reasons of the owner, among them `goal@designs-decided-on-facts-and-reasoning`. Discuss follows them since January 2027.
  The reference on foundations does not say yet that a goal can carry the owner's reasons, that an agent helps to find them and that it never fills one in, per `design@knowledge@goal-authority`.
- The owner feels a deeper reason for deciding on arguments than those in the goal, and has not found the words yet. Ask when the subject comes up again.
- They also want to try the whole loop on a new feature in a project whose record is in order, "starting with design, planning, implement and review".
- The summary of the record before a merge is new too. The owner finds it "quite useful" after the first two. If later ones forget entries that mattered, see `issue@query@no-command-lists-the-entries-that-differ-between-two-commits`.

The issue can close when the owner has held design discussions with the method and says that it involves them as they want.
