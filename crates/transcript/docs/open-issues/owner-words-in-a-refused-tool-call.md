---
kind: observation
---
# The owner's words in a refused tool call are labelled as a tool result

When the owner refuses a tool call and says what to do instead, Claude Code puts their words inside the result of the
call. A plan it puts to the owner for approval is the input of a call. The reader labels both `tool`, so `show --conversation`
leaves them out and `list --containing` does not find them. A reviewer showed this on a session written by hand.

On 24 December 2026 our transcripts held five calls refused by a person, none with a message, and no plan put up for approval.

## Leads

- Collect a real refusal with a message, and a real approval of a plan. `toolDenialKind` alone does not show that a person refused. See
  `grounding@harnesses@recorded-authorship`.
- Then label the words `owner-answer`, as answers in a dialog are. See `design@transcript@transcript-labels-in-code` before
  reading them from the text.
