---
kind: question
---
# Should we flag a hash followed by a heading's slug inside its working document?

The planning method teaches the checked form `work@<id>@<slug>` for a heading of a working document. Writers also use a plain or
backticked `#<slug>` and expect the same result. In a fresh project with one named heading, both spellings passed the check, a wrong name
passed too, and `show` listed no reference to the heading. A checked citation in the same place made the use visible.

## What it has cost

- A wrong slug, written as the name of an acceptance criterion, passed every gate until a reviewer noticed it.
- The files of one plan named one of its headings this way about 35 times, and `show` said that nothing referred to it.
- A spec took over 68 plain pointers to its own items from the discussion before it. A reviewer found them, and they were rewritten as citations.
- In Thaum a source comment and another plan named a heading of a plan as `#<slug>`. When a design took over the decision, nothing reported
  that they should now cite the design. A reviewer found three such places by reading.
- A plan named design subjects that were still to be written by the slugs of its own headings. The plain form then seemed to name the headings.

## Inside the document

A check could report a `#<slug>` that equals the slug of a heading in the same working document, with the citation as its repair.

`design@check@hash-slug-span-read-by-no-lint` leaves the form alone for two reasons. It is often another project's notation, such as an
issue number. A check limited to the document's own headings does not meet that, since they form a small set
known to it. The owner also reported that a slip in a plan is very likely caught by review. Whoever designs this has to say whether that covers the inside
case. The slips above were caught in review, at the cost of the reviewers' attention.

Compare the cost of missing a use with that of asking authors to rewrite unrelated text. See `design@knowledge@declare-a-meaning-so-tools-can-select-it`.

## Outside the document

Working documents can cite one another's headings, under `design@model@work-headings-are-cited-only-by-working-documents`. Everything else has to cite the whole
document, so a writer there has no checked form. The finding they meet even spells the unchecked one, as in "Describe the significance of
#stage-one in prose if needed". Decide this case too, or say that it stays open.

The owner once suggested another way, to change the notation that a discussion uses to name its topics. It would become
one that a check reads, or one that nobody takes for a citation.
