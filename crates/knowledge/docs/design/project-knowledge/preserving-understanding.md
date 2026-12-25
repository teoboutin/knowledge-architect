# Preserving understanding

## What understanding should survive a change of contributor? `subject:preserving-understanding`

A contributor can inherit working software without inheriting the
experience that went into it. Consider what happens when the next
contributor faces a related choice.

| Difficulty | What the contributor experiences |
| --- | --- |
| Recognition | They never suspect that a constraint exists, so they never look for it. |
| Reconstruction | They infer a different reason for the same solution. The difference becomes visible only when circumstances change. |
| Repeated acquisition | They reach the right conclusion after repeating the investigation. The next reader will have to do it again. |

For example, someone might infer that we keep issues in the repository
because we lack a suitable issue tracker. Finding a better tracker would
settle that concern. It would leave us with another service to manage
and could make the record harder to search alongside the code or consult
offline. Looking at the files cannot establish which considerations
mattered to the owner. Compare the reasons in
`design@knowledge@the-record-lives-in-the-repository`.

### A contributor may start without any knowledge of earlier sessions `assumption:no-prior-context`

A new agent can arrive with no prior conversation. Even an owner
returning to one of several large projects can forget circumstances
they once took for granted.

If understanding a standing commitment requires finding a previous
participant or a private exchange, examine what the project record
lacks or makes difficult to find. Account for this when deciding what
to give a newcomer, what a plan must explain and what to preserve
after the work. An earlier exchange can still help investigate how
a commitment came about.

### Preserve what helps a future contributor decide

Start with a judgement a future contributor will face. What would help
them notice a constraint, distinguish alternatives or avoid repeating
an investigation? Weigh what they could miss and the effort of
rediscovery, even if they could reliably reach the same conclusion.

Preserve what determined a consequential choice and why. Try explaining
the same result from a different premise. Would the two explanations
lead to different choices if circumstances changed? Make clear what
actually mattered and what remains open so readers can challenge the
choice without inheriting an unintended constraint.

For an implementation fact, ask what would lead a reader to check it
and where they could do so. Sometimes the most useful knowledge to
preserve is why the fact matters and how to verify it.

### Why recoverability makes a poor test

A reviewer asked to recover a particular reason already knows to look
for it. Even a successful reconstruction tells us little about whether
another contributor would recognise the problem unaided. Giving the
reader an established result with its grounds can turn an open-ended
investigation into a much smaller check of whether those grounds hold.

There is a cost to keeping explanations too. Incidental choices compete
with consequential ones in searches. An explanation that nobody thinks
to revisit can keep directing work long after its premise has changed.

Our pruning passes tested where reasons belonged. Much of the material
moved elsewhere. Review recovered reasons lost in those moves. A shorter
register can leave a reader with more to reconstruct and more places to
search. See `grounding@methodology@record-pruning` for what the passes
actually examined.

We later tried limiting the record to knowledge developers needed and
could not cheaply derive. Comparing the cost of one useful reading with
reconstruction misses the cost of all the unnecessary readings. The
owner questioned whether a session could estimate how often those
would occur. Even an accurate estimate would leave the risk of missing
the concern altogether.

Ask what judgement the explanation would help someone make and how
they would find it when facing that choice. If several useful answers
obscure one another, examine their organisation before discarding one.
See `design@knowledge@where-knowledge-was-lost` for ways to locate
the difficulty.

Version 0.12 shipped another test, which left the cost out. A statement was
written only where a developer could not tell it by reading the files. The
owner had chosen it in place of the one above, and later called it severely
wrong. Nobody guarantees that another reader draws the same conclusion from the
same text, "or even derive anything at all". The writer is also the worst judge of it: "everything appears
as derived from reading for the session that would write something such as a
code comment".

They had added it out of fear that an excessive record would bloat the
documentation. They fear this much less now that the methods teach what makes
a record useful. What gets written is then "much more likely to actually be
useful to future readers", and such records are "usually worth preserving".

We draw two consequences, which nobody has tested. That confidence rests
on the teaching, so it reaches less far for records written up to 0.12, whose
rules could produce arguments nobody had. If bloat returns, look first at what
the methods teach before limiting what may be written. The owner has since described how it feeds itself. A
recorded detail looks important because somebody recorded it. See `habit@agents@magnifies-the-incidental`.

### We ask for more documentation from writers who already write too much

The owner calls this a key observation about the project. A good part of it "is trying to push agents to write more documentation, of higher
quality, while at the same time acknowledging and coping with the fact that agents often write documentation that is not relevant or
useful, and tend to write excessive quantities of it". They find that "balancing these two aspects is very hard, and we can accept a few failures and
occasional lapses. Nothing can ever be perfect."

Both failures showed here on 25 December 2026. A pass over the comments of our code took them from about 238,000 to 168,000 words. Another pass, meant to remove approvals that stood in for reasons, removed about a dozen real instructions
and permissions of the owner.

We draw the following from it, and nobody has tested it.

- An instruction against one failure can feed the other. "Record more" brings statements nobody needs. "Leave out what is not
  needed" loses reasons. Before changing such an instruction, ask what it does on the other side.
- One failure is no reason to change a method. Repeated failures on the same side are, and so is a single one that does serious damage.
- The two do not cost the same. Someone can remove a useless statement later, though every reader pays for it until then. What only
  the owner could tell may be gone once the conversation is. So record that first, with the reach they gave it. This says nothing against
  recording what an agent found itself. That another could find it again is a poor test, as explained above.

### Correcting a stale statement can keep one that teaches nothing

The owner observed that agents who meet an outdated statement tend to update
it, even when it is of no use. Sentences about how the code worked long ago
survive that way, and so do counts such as the number of tests, which change
all the time. Correcting the facts is a complete task in itself, so nothing
prompts the agent to ask why the sentence is there.

Version 0.12 had a rule against this. A statement that no longer matched the
project went through the test of what a developer could not tell by reading the
files, and one that failed was "deleted, not updated". The owner had asked for
this because otherwise nothing would prune a statement once written and sweeps
would be needed all the time. That is still why we ask at the moment of the
edit. See "Before a statement that no longer matches the project" in
`git show v0.12.0:crates/agent-skills/content/PRIMER.md`. We dropped the test
for the reasons above, and the prompt went with it. The owner wanted the
behaviour corrected and found the old instructions too rigid.

We first proposed a table that told what to do with each kind of statement. An
account of how the code used to work was to be removed unless it explained a
mistake someone could repeat. The owner objected that it "should not lead to drop useful
things". "This function used to do that" is rarely useful, while the same
sentence with the reason it failed is. So is a pointer to where an old
behaviour can be found.

A statement is there to teach a future reader something useful, wherever it
stands and whether someone writes or updates it. The owner asked that updating follow no other
rule than writing, so we ask one question: what will a reader learn from it? In the owner's words, it should bring them "higher knowledge than they would have just by reading what
stands in the current project implementation". Taken alone, that phrase can be
read as the old test. We asked whether they meant what a reader would understand
or notice, and not that whatever the code shows is useless, and they confirmed
it. A reviewer added the effort of working something out again. The Record method says so beside the
question. Its examples show that the answer can be to keep, to rewrite or to
remove. They are no test for admission, which
`design@methodology@recognise-valuable-knowledge` explains would let in almost
everything or almost nothing. We have not yet observed whether agents remove
more, or too much.

### What survives when work stops?

An obsolete example can still point to a live defect. Try to reproduce
the problem under current conditions before closing the issue. When
the defect really has gone, ask what someone replacing the solution
would need to understand to avoid bringing it back.

The same question arises when a proposal is abandoned. While considering
automatic repairs we found the same spelling with one matching directory
used for two things. Some authors meant this project's directory. Others
meant a layout common to all adopting projects. Finding one candidate
could not establish which meaning the author intended. That observation
still matters to someone proposing a similar inference, even though we
never built the proposed repair.

The investigation initially identified seven apparent wrong matches.
After the owner questioned the classification, four remained, all here
in passages about other projects' layouts. The investigators found none
in Thaum's 42 single-candidate file findings. This establishes a possible
ambiguity. It gives little reason to expect it frequently in an adopting
project. The owner cautioned against letting our unusual need to describe
the checker itself determine its design for everyone.

Decide separately what reasoning still informs work, which measurements
remain applicable and what someone investigating the original exchange
might want to recover. See `design@knowledge@kinds-of-account`.

### Which details carry a commitment?

A failing test, an unusable example in a guide or a plan sketch that
cannot work exposes a discrepancy. Making the software match the text
can turn an incidental choice into a public interface. Changing the
text to match the software can hide the loss of a promise.

Recover what the example was meant to establish. Which details did
the project ask people to rely on? A plan may settle the identity of
the result while illustrating one possible command spelling. A published
guide may have given users good reason to rely on that exact spelling.
A test can pin either detail. Its failure shows which expectation the
change violated. Whether that expectation should govern the repair
depends on the commitment and what people rely on in practice.

### What should remain available with a revision?

Keep the explanation recoverable with the version it describes. A
reader investigating an older release needs the premises that applied
then. Preserve evidence of how the discussion unfolded separately when
it has continuing investigative value. A transcript can help explain
how a misunderstanding arose even after the maintained account has
been corrected.

For ways to notice what has become obvious to the person who did the
work, see `design@methodology@recognise-valuable-knowledge`.

## Why did a contributor miss something the project knew? `subject:where-knowledge-was-lost`

Suppose an implementation overlooks an operating limit. Adding the
limit to a second document could help a reader who never encountered
the first one. It also creates another place to keep current. If the
reader saw the limit and misunderstood its scope, the same words in
a second place could reinforce the mistake.

### Trace where relevant knowledge was lost `principle:trace-knowledge-loss`

When a contributor overlooks a constraint, follow it from its source
to the decision. Try this for both project knowledge and the methods
we teach. Establish where the evidence runs out before choosing a repair.

| Possible gap | What to investigate |
| --- | --- |
| Recording | Where could someone have learnt the constraint at the time? Did anyone write it down? |
| Representation | Could the model recognise the passage as the kind of knowledge the reader sought? |
| Discovery | Would the search or handbook pointer lead someone who knew only the problem to that passage? |
| Delivery | What reached this contributor before the choice? Compare the actual brief or exchange with the available material. |
| Interpretation | What did the reader understand the passage to mean in this situation? |
| Application | If the reader understood it, what competing demands or practical obstacles affected their choice? Was departing from it justified? |

When designing a selection tool, identify what it cannot see. Give
readers a route beyond its results. An author and an independent
reviewer starting from the same selection can share the same omission.

### How can we distinguish possible causes?

Find a point where two explanations predict different observations.
If a worker missed a warning, inspect the source at the revision it
used. Can a query recover the warning? Did the actual assignment
include the result or a way to discover it? A successful lookup now
can demonstrate a route without establishing who took it then.

Several gaps can coexist. Repairing a missing declaration can make
the warning discoverable while leaving the reader without a reason
to look. Try the route again from the problem alone. When the evidence
cannot distinguish competing explanations, preserve that uncertainty.
See `design@methodology@evidence-scope` for what a trial can establish.

## Keep durable knowledge with the project `subject:the-record-lives-in-the-repository`

Keep the maintained record, including open issues and active plans, in
versioned files. Commit history can retain useful context after a plan
leaves. A contributor can search one checkout offline, check citations,
read the record that accompanied an older revision and move the project
without managing a second service. Opening an issue can therefore require
a branch and review. We accept that cost. Reconsider storage if important
material becomes too large for this arrangement.

Discussion can take place elsewhere. Keep the outcome and the reasoning
future contributors need in the project. Temporary operational evidence
can remain local.

### Why even an issue lives in the tree

A reader of an older checkout can follow the intent and outstanding
work together. The checker resolves references against one tree.
An external tracker cannot tell it whether a particular issue existed
at that revision or which explanation it qualified. Even if a URL
still opens today, its contents may now describe a different problem.
