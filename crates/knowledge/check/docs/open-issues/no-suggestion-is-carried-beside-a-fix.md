---
kind: opportunity
---
# A finding carries a fix, which `check --fix` applies, and no suggestion an editor or an agent could offer beside it

A finding can carry a `Fix`, a write or a removal that `check --fix` applies without asking, per `design@check@fix-scope`. A repair that needs a
choice, such as which of two spellings of a path to keep, stands only in the words of the finding. Those words are internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, so no program can offer the repair.

A finding could also carry a list of candidate edits that no command applies, each tagged with how safe it is, as rustc's `Applicability` does with
`MachineApplicable` and `MaybeIncorrect`. We weighed this when findings became an enum, under
`design@knowledge-architect@a-finding-is-an-enum-of-kinds`, and left it out because nothing would read it. No editor integration or agent text reads a finding as data.

The nearest use was a set of quick fixes for paths. On 5 December 2026 the owner had its spec deleted unbuilt. It had been on hold for long, they were "not
convinced there is much use in it anymore", and history keeps it if they want to reopen it. The spec is in the tree before the commit "The spec of the path quick
fixes leaves unbuilt, on the owner's word, with the issues on it". This issue noted two days later that the owner had not fully ruled them out, and that an extension might want quick fixes
of its own.

## What a design would decide

- Is a suggestion a variant of `Fix` that `--fix` never applies, or a field of its own?
- Who reads it?
- Does `design@check@safe-fix-definition` admit any of them to `--fix`?

Come back to this with the first fix that needs a choice, or with an editor or an extension that asks for suggestions.
`issue@check@no-command-applies-the-repair-a-message-finding-names` meets the same limit for a respelling in a message.
