---
kind: observation
---
# A message can hold a line that looks like the heading of another entry

`transcript show` prints each entry under a heading such as `[L99 owner 2026-12-01 10:00]`, and the text below it as it is. An
agent that quotes an earlier output writes such a line inside its own message. A reader then takes what follows for a new entry, here
one by the owner. In December 2026 a reviewer found one real message of an agent with such a line.

It matters most for a conversation saved to Git, where nobody has the original beside it. `--json` is not affected, since each entry is one
object there.

Until this changes, compare the numbers. The `L` numbers of a session only go up, apart from the lines of agents, which carry the agent's name.
A heading whose number does not fit belongs to the text above it.

## Leads

- Indent a line of a message that has the shape of a heading, or put a mark before it. The saved text then differs from the original, so say so.
- Leave the text alone, and count such lines at the end.
