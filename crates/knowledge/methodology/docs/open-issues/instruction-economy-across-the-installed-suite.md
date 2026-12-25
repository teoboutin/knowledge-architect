---
kind: opportunity
---
# What does a contributor actually need to read?

Measure the cost of the generated introduction, methods, references,
worker briefs and project additions in real tasks. Check what is read
again across turns and handoffs. Shortening a sentence can obscure a
condition. Check whether the same knowledge could reach fewer readers
without becoming harder to discover. Measure the work readers would
then have to do to find it. See `design@knowledge@value-of-guidance`.

`grounding@methodology@handbook-file-reads` has what reading the methods costs in tokens, for the text of 21 December 2026, and
where Claude Code and Codex cut a long file. It leaves out the introduction, the references, the briefs and the rest of a task.

AGENTS.md is read by every session and every agent, project additions included. Codex stops reading it at 32 KiB by default, and ours came
close to that on 25 December 2026, with about 31,200 bytes, and was then cut to about 24,100. `check` says when it gets near. Which parts an agent needs is
`issue@methodology@startup-instructions-by-role`. When comparing ways to deliver the introduction, test the complete generated file with
the project's own instructions in each harness. Keep an explicit read where shortening would sacrifice necessary context.

The list of references takes about 3,000 bytes of it, and the methods link to most of them. The handbook index has the same
list, so a pointer to it could replace this one, at the cost of one more file to open before an agent knows what exists. The owner kept the list whole for 0.14.0 and wants to
discuss it again before the following release. When they answered, we had told them that nothing else lists the references.

A definition of reviewer independence, given once at dispatch, could replace repeated wording, if it still
reaches both first reviews and re-checks.
