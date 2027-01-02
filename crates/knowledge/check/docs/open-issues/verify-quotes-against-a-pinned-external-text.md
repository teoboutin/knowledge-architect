---
kind: opportunity
---
# The citation regime could be offered by `check` over any pinned text

Thaum verifies every quote of a Comprehensive Rule against a pinned copy of the rules, in an extension of its own, per
`design@check@extensions-compiled-into-the-binary`. A project that cites a specification, a standard or
a law verbatim could use the same. Today it would have to copy the code out of Thaum, and two copies drift. We know of no such project yet.

Most of the mechanism has nothing to do with that game.

- **Generic:** the marker that introduces a claim about an entry of a text (`CR:` in Thaum), the identifier form a name carries (`cr_`), the
  grammar of an entry number, the verification of a quote against the pinned text with elision marked, the whole-body rule for a name, and the rules
  for the scope and distance within which a quote must stand.
- **Specific to Thaum:** the parser of `MagicCompRules.txt` and its table-of-contents offset, the watch for new releases on Wizards' page, the archive of
  past releases with its manifest, and the check of the changelog.

## Two shapes

- An extension implements a corpus trait, with the marker, the identifier prefix and the number grammar declared and not compiled in.
- The manifest declares that a citation of certain places or registers always needs a verbatim quote. The text itself could be a custom register that the project
  generates. The owner suggested this in December 2026 and thinks it "very doable". They see Thaum's quotes as the only reason why extensions exist today, and
  would rather retire extensions one day, see `issue@knowledge-architect@distribution-without-rust-extensions`.

The second shape might also serve quotations of a project's own record, see
`issue@check@a-quotation-beside-a-reference-is-not-checked-against-its-entry`.

Required quotations have a cost for whoever writes them. See how often agents failed a check of this kind in
`grounding@methodology@what-record-searches-by-many-agents-missed-and-cost`.

Come back to this with a second project that needs verbatim quotes, or with the work on extensions.
