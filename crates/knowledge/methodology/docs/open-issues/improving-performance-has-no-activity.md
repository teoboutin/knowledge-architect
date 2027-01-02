---
kind: opportunity
---
# Improving performance has no dedicated activity

Assessment suggests questions about performance. Someone who then wants to make a path faster finds no procedure for it: how to
choose the workload, how to take a measurement that two runs agree on, and how to record the before and after as evidence. The next
contributor can struggle to verify a reported improvement.

Version 0.12 also asked for a measurement before and after a change to a path that the project had declared performance-critical. The
handbook no longer does. An investigation in December 2026 found no reason given for the removal, and only an issue reporting that no
project had declared such a path. It suggested bringing back two sentences of advice without the declaration: measure the same workload before
and after, and treat what reading the code suggests as a suspicion to test. One project did merge five commits on code that
runs often, and no reviewer of code had read them. Section 4.7 of that report has the evidence, `git show 99b600f51:docs/work/engineering-knowledge/material/implementation/history.md`. It leaves open
a question to the owner, whether the removal was discussed. In January 2027 an agent searched questions 432 to 470 of the archived discussion for it (9f2fed3d1) and found no mention.

- Thaum keeps a procedure of its own, a bench tool with recorded runs and workload fingerprints. It is a case to generalise from.
- One change cost 84% on a benchmark, in a project that had declared no such path. A warning recorded there caught it.
- Three cases are newer than the owner's remark below or were not known then. A benchmark caught losses of 6 to 21% that no test would have shown. On another branch nobody took a baseline, although that project asked for one, and the loss of 7 to 10% came out shortly before the merge. A change was called four times faster from figures of another machine, and was at most twice as fast.
- The baseline has to be taken before the first step, since nobody can easily take it afterwards.
- A reviewer for performance was considered and withdrawn. One who judges speed by reading code cannot reproduce its findings.

Whether to support this activity across projects is a product scope decision under `design@knowledge-architect@shared-product-scope`. The owner is
not sure how much of it belongs here. On 26 December 2026 they thought that it should "either go serious or let projects handle it on their own", and were
considering a complete reference, since Thaum has experience that could generalise. That would be a larger piece of work, and Thaum
covers its own need meanwhile. So bring them the scope of such a reference before adding a few sentences on measuring.
