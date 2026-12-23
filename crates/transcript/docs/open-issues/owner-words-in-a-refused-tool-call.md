---
kind: observation
---
# The owner's words in a refused tool call are labelled as a tool result

When the owner refuses a tool call and says what to do instead, Claude
Code returns their words inside the result of the call. A plan it puts to
the owner for approval is the input of a call. The reader labels both
`tool`, so `show --conversation` leaves them out and `list --containing`
does not find them. A reviewer showed this on a session written by hand.

On 23 December 2026 the transcripts on one machine held ten refused calls,
none with a message from the owner, and no plan put up for approval.

## Leads

- Collect a real refusal that carries a message, and a real approval of a
  plan. The refused calls seen have `toolDenialKind` and the value "User
  rejected tool use" in `toolUseResult`. Check whether a field separates
  the owner's words from the harness's text.
- Then label the words `owner-answer`, as answers to a question tool are.
  See `design@transcript@transcript-labels-in-code` before reading them
  from the text.
