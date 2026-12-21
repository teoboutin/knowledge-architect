# Project knowledge

A contributor replacing a solution needs to discover which problems it
solves, what others have already established and which conclusions might
change. The organisation of the record determines how much of that
understanding survives the replacement.

Design how people and tools can structure, interpret and explore
knowledge together. A reader following a citation needs the same
premises whether arriving through a command, an investigator's brief
or a future graphical view. Keep the reason for delivering those
premises here so a new reader implementation can recover it.

Consider four perspectives on a design. A single problem can involve
all four. Keep the explanation together when separating them would
hide why a distinction matters.

| Perspective | Question | Example |
| --- | --- | --- |
| Semantics | What does the author assert? | A warning identifies an observation that could overturn a premise. |
| Organisation | Where can a reader find it in context? | The warning belongs inside the subject it qualifies. |
| Exploration | What should a reader recover from an operation? | A warning search should identify the matched heading and lead to the whole explanation. |
| Integrity | What must be checked mechanically, why, and what judgement remains? | An unknown tag can silently defeat selection. Checking the spelling cannot establish whether the risk is credible. |

Keep the design of an exploration algorithm here when the choice affects
what readers can infer from the answer. For example, following only
declared dependencies answers a different question from following every
citation. An optimisation that preserves the answer can be explained
with the implementation. Likewise, keep the reason a property needs
mechanical enforcement here even if several tools could enforce it.

| Question a maintainer brings | Where to follow it |
| --- | --- |
| What does a record mean? What should an exploration reveal? Which distinctions must a tool be able to check? | This area |
| How can contributors recognise knowledge, interpret it in their work and exercise the judgement a check leaves open? | `design-area@methodology@project-knowledge` |
| How do we represent what we read, including incomplete or ambiguous material? | `register@model@design` |
| How does a query select, assemble and present an answer from that representation? | `register@query@design` |
| How are violations detected and reported and repairs offered? | `register@check@design` |

For a choice that spans several rows, keep the problem and its reasoning
together where a replacement would have to answer the same question.
Follow the local consequences into the affected tools and methods.

- `design-area@knowledge@project-knowledge/preserving-understanding` — What a new contributor could miss and how to locate the loss
- `design-area@knowledge@project-knowledge/kinds-of-account` — Where to find an answer and what a reader can rely on
- `design-area@knowledge@project-knowledge/finding-an-explanation` — How newcomers discover relevant knowledge and recover its context
- `design-area@knowledge@project-knowledge/reading-explanations` — Which distinctions to model, when exploration can proceed and what silence means
- `design-area@knowledge@project-knowledge/foundations` — Which choices require the owner and how contributors discover guidance and assumptions across components
- `design-area@knowledge@project-knowledge/connections` — Where a citation leads, which explanations share evidence and which arguments depend on a premise
