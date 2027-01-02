---
kind: observation
---
# A search of the owner's lines does not say that it left some out

`klarch transcript search --role owner` leaves out what the owner sent while the agent worked, which is `owner-queued`, and their answers in a dialog, `owner-answer`. It names these labels only when nothing matches.
So a search with some hits looks complete.

On 2 January 2027 a reviewer searched this project for what the owner had said against named threads in discussions. With `--role owner` alone it missed the clearest message, which was queued. From 1 December on, the sessions on one machine held 1319 lines of `owner`, 143 of `owner-queued`
and 12 of `owner-answer`.

Discuss prints the command with all three roles since. Someone who uses the command without that page can still miss a message and report that nothing was found.

## Leads

- Say after the hits how many lines of the owner's other labels match too.
- A single value for everything that the person wrote, beside the labels. The design of the transcripts explains why the labels are apart.
