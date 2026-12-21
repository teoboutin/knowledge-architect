# Recover knowledge from project history

%% See `design@methodology@recovering-reasoning`.
Suppose a check blocks a simplification. You know what it rejects,
but the explanation no longer makes sense. Was someone protecting
a use you have overlooked? Did a later change remove the danger?
The answer could affect both the repair and what you tell future
maintainers.

## What are you trying to recover?

| Question | What to look for |
| --- | --- |
| What happened? | Compare revisions, tests and reports of actual use. Under what circumstances did the result change? |
| Why did someone choose it? | Look for the alternatives participants weighed, their reasons, reservations and rulings. |
| What problem did it address? | Find the difficulty or opportunity that mattered to someone. Would a different solution still have to address it? |
| What remains worth preserving? | Try the old case today. Which needs, discoveries or precautions would still matter if you replaced the solution? |

Start with the question that could change the decision. A test can
reveal the input someone took trouble to protect while leaving their
reason unknown. You can decide the case still matters without knowing
who first asked for it.

%% See `design@methodology@delegating-investigations`.
## Give a substantial search to an investigator

Following an idea across several revisions can take many reads.
As the main session, prefer delegating when you can use the findings
without having to reconstruct the whole trail. Keep a quick lookup
local. If each discovery changes the question you need to discuss
with the owner, try delegating one uncertainty at a time.

Give the [investigator](handbook:roles/searcher.md) the choice at stake,
the revision, useful leads and the access needed to follow them.
Say what could change the answer and where to save a detailed report.
Here is one assignment.

> We may remove the check for duplicate sample times. Find what went
> wrong, who relied on rejection and whether later changes addressed
> it elsewhere. Start with the importer tests. Check whether a second
> reading at the same time was ever meaningful to an instrument user.
> Give us the decisive passages and revisions, including contrary
> evidence and what you could not establish.

The investigator can use the techniques below directly. If a separate
search would help, recommend it to the caller and explain what it could
settle. Leave further dispatch to the main session.

## Find the project as it was

Start with something distinctive that survives today. Try an error
message, test input, phrase in an explanation or unusual name. For
example, from the repository root try these searches.

    git log --oneline -S'duplicate sample time' -- .
    git log --oneline -i --grep='duplicate.*time'
    git show COMMIT
    git ls-tree -r --name-only COMMIT
    git grep -in -e 'timestamp' COMMIT -- .

Replace COMMIT with a revision you found. The first search looks for
a change in the count of an exact string. The second looks in commit
messages. Reordering lines can leave that count unchanged. Try
`git log -G'time.*order' -- .` for matching lines in patches. Pick
up older terms from tests, diagnostics and the surrounding discussion.

Inspect the instructions, examples and directory layout at that
revision. A component might have had another name or kept its design
in one document. Someone may have explained the behaviour only in a
comment, issue, release note or message. Read historical instructions
as evidence of expectations at the time. Your current assignment
determines what you may do.

For a removed document, try `git log --diff-filter=D --name-status -- .`
with a narrower path if you know it. Read the old file with
`git show COMMIT^:PATH` for a deletion relative to the first parent.
Inspect the relevant parents separately at a merge. Check for shallow
history or a missing branch before drawing conclusions from absence.

### Where did people discuss the choice?

Try `git log --diff-filter=A -- .knowledge-architect/history/` for
saved exchanges. Look inside earlier plans as well, including their
supplementary material and the revision before retirement. The project
may have used a different convention or saved no conversation at all.

Read the question with the answer. Was the owner choosing between two
solutions, endorsing the reason offered or agreeing to a trial? Look
for later qualifications. A summary written by the implementer may be
the only surviving account. Attribute it accordingly.

## Follow the choice forward too

Compare the earlier state, the change and what happened when people
tried it. Inspect the next repairs, review findings and revisions to
the explanation. Search for changes to the alternatives as well.

### An argument can expire during implementation

In knowledge-architect, a trial suggested that giving a collection its
own location could not put it inside a component's documentation.
That supported a proposal to attach collections directly to components.

Another change let a collection live directly at its declared location.
The trial no longer ruled out that alternative. A review corrected the
argument. Direct attachment still saved a declaration and let readers
cite the collection under the component's familiar name.

An investigator stopping at the proposal could mistake convenience
for necessity. Try the alternative under the conditions in which the
choice will now apply.

### A problem can outlive both proposed remedies

An earlier workflow raised a question about splitting a large source
file whenever a change touched it. The procedure for small changes
allowed contributors to leave the question open without weighing it.
An issue reported two occasions where the question surfaced and
nobody had to decide it. It left the frequency unknown.

The issue proposed changing which work would raise the question or
what small changes required. Both remedies assumed a distinction the
project later removed. Finding the issue closed would tell us little
about which remedy anyone favoured.

Here is a lesson we can draw today. When arranging to bring a concern
back to someone's attention, ask whether that person will have a
real opportunity to decide it then. Try that reasoning in another
situation before proposing it as a principle. Give the original
participants credit only for conclusions you can attribute to them.

## Leave an answer someone can examine

Lead with what the caller can decide and what might change it. Give
the revision, path and passage or a way to reproduce the observation.
For a contested explanation, include the strongest evidence against
it and why you still favour it or leave it open. Identify gaps that
limit the conclusion, especially for a claim that something never
happened.

Separate what participants said, what you infer from the evidence and
what you would recommend today. For example, an old test rejected
duplicate times. You suspect this protected interpolation. Today's
importer may need to preserve simultaneous readings from different
sensors. Which evidence would distinguish those uses?

For a long investigation, save the supporting account in the agreed
location and give the caller a short answer with directions to the
decisive evidence. The caller can check the consequential inference
there and request further work on a specific gap. Use
[recording](handbook:methods/record.md) to preserve what future
contributors would otherwise have to recover again.
