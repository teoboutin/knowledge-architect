---
kind: observation
---
# The owner's words in a refused tool call are labelled as a tool result

When the owner refuses a tool call and says what to do instead, Claude Code puts their words inside the result of the
call. A plan it puts to the owner for approval is the input of a call. The reader labels both `tool`, so `show --conversation`
leaves them out and `list --containing` does not find them. A reviewer showed this on a session written by hand.

On 24 December 2026 our transcripts held no confirmed refusal by a person, and no plan put up for approval. Ten results say that "The user doesn't want to
proceed". At least six of them were calls stopped while they ran, as the same text says further on. The other four, all in agents' files, do not tell.

## Leads

- Collect a real refusal with a message, and a real approval of a plan. Neither `toolDenialKind` nor the opening words show that a person refused.
  `grounding@harnesses@recorded-authorship` has the text that tells an interrupt apart.
- Then label the words `owner-answer`, as answers in a dialog are. See `design@transcript@each-printed-line-is-labelled-by-author` before
  reading them from the text.
