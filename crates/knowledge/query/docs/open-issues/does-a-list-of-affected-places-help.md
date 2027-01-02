---
kind: question
---
# Does the list of places that a change may affect help its reader?

`klarch search --change` lists what cites a change, what is cited beside it and what shares its words, per `design@query@search-starts-from-a-change`. On known cases the lists led to the entry with the false statement for 23 of 37, before it followed links.
That does not show that a reader would have noticed it.

## Why it might not help

- The list can be long. The median change of `grounding@knowledge@what-a-change-makes-false` had about 50 rows in the first two lists, and one had 936.
- False lines stayed although a tool had printed them to the author's session. We do not know whether they were read.
- Few changes make anything false elsewhere, so nearly every row is still true. That teaches a reader to skim.
- A reviewer who has the list may stop searching for what it lacks.

## The trial goes on with authors alone

In December 2026 we used it on ten pieces of work, each time as the author and then in the review of the record. The table below has them. We counted pieces of work and not rows, since one change gives several.

| | Result |
| --- | --- |
| False statements in the lists | 8, in 4 of the 10 pieces |
| Noticed by the author from the lists | 3, all in one piece. Of the four pieces that had such a statement, it is the only one whose author opened the entries. One piece is little evidence that opening them helps. |
| New to the reviewers | None. They always searched on their own first, and had found every false statement of the lists before |
| False statements that the lists lacked | 8, in 6 of the 10 pieces |

So the review of the record no longer runs it. Its reader is there to search for what a change made false, by any means, and a list from a tool adds little to that. We never tried a reviewer without a search of their own, so this does not say what the command
could replace.

An author has many duties at once, and that search is only one of them. The owner thinks that a tool which eases the burden a little is more useful there. After the ten pieces we changed the command in three ways, each from what it had missed.

- It lists the links to a section that was changed or lost, handbook links included.
- It lists what names a heading that is gone.
- It says that each place shows one sentence, and that another of the same entry can be the false one.

We replayed six of the ten pieces, all on the handbook. They have 6 of the 8 statements that the lists lacked, and the command now finds 3, a note naming lost headings and two handbook links. For the links we first put back the pages that the commit had already repaired. The other two statements, about `Manifest::base` and target/, come from pieces that we did not replay, and neither is a link or names a heading. In the rewrites of whole methods the links add 17 to 38 rows, and most of these are still true.

We do not mention it in the methods, so other projects meet it only in `--help` and the changelog, which call it experimental. What counts is how many false statements an author repairs because of it before a review. If it still finds few after about ten more pieces of work, we propose to the owner to remove it.
A trial in another project should come before a recommendation to all.

For each use by an author, add a row. Count a statement only if the change made it false. After the review, compare what all the reviewers found with the lists.

| Change | Used by | Rows in the first two lists, and what they cost | False statements in the lists | Were they noticed? | Found outside the lists, and why they lacked it |
| --- | --- | --- | --- | --- | --- |
| The command itself, December 2026 | Its author | 32 and 42. Printed with most sentences filtered out. | 1, the map of the design area, which named two uses of `search` where there are now three. It was the first row. | No. The author told the owner that there was none. | |
| The same | The reviewer of the record, after a search of their own | One reading of about 4,000 tokens. The first list row by row, the second skimmed. | The same one | Yes, and their own search had found it before | 1, the doc of `Manifest::base`, which lists who uses the key. The new code calls it, and no citation connects them. A search for `base` finds it. |
| `worktree prune` and `release` go on after a failure, December 2026 | Its author | 38, all read. About 2,000 tokens. | 1, by its entry only: `design@cli@exit-code-ladder`, which says that a failed first write gives 2. The rows gave its title and another sentence, which is true. | No. The author told the owner that there was none. | |
| The same | The reviewer of the record, after a search of their own | One reading of the same 38. Little was new. | The same one | They had found it before, by the citation at the top of the `render` module. With the list alone they would probably have passed over it. | None. The reviewer of the code found the same contradiction without the command. |
| `worktree take` names a lease it could not end, December 2026 | Its author, who also opened the entries that seemed most affected | 19, all read | None | | |
| The same | The reviewer of the record, after a search of their own | 19, about 1,000 tokens. Eight of them came from the edit of this issue. | None | | None. The mistakes that both reviewers found were in the new statements, which the command does not look for. |
| The Review method gathered by subject, December 2026 | Its author, on the page alone before the records were edited | 17, all read | None | | |
| The same | The reviewer of the record, after a search of their own | 52, with 4,000 to 5,000 tokens for the whole output. Five came from the edit of the roadmap. | None | | 2. The migration note of 0.14.0 sends readers to two headings that are gone. It names them in words, and `git grep` for the old headings finds it. The opening of the reference that received a section no longer covered it, which reading the edited page shows. |
| The gates keep what a failed gate printed, December 2026 | Its author | 33, all read | None | | |
| The same | The reviewer of the record, after a search of their own | 33, about 2,000 tokens. Of little use, they said. | None | | 1, "Everything in it can be made again" about target/, a few lines above a table row that the author had edited. The lists named that entry through another sentence, which is true. The reviewer found it by reading the page around the edit. |
| The Record method gathered by subject, December 2026 | Its author, on the pages alone before the records were edited | 40, all read by title, and four of the entries opened | None | | |
| The same | The reviewer of the record, after a search of their own | 61, about 2,700 tokens. It named nothing new to them. | None | | 2, both in the Plan method, which sent its reader to Record for what had moved to a reference. They link to Record with a `handbook:` link, which the command does not follow. `git grep` for the name of the page finds them. |
| The Design method gathered by subject, December 2026 | Its author | 52, all read | 2, by their entries only. `design@methodology@no-handbook-page-over-40000-bytes` said that nobody had judged what could leave the page, and the row showed the sentence before it. `issue@methodology@what-record-and-design-do-not-say` still proposed what this change had settled. The author had edited another part of it. | No. The author told the owner that there was none. | |
| The same | The reviewer of the record, after a search of their own | 52, about 2,500 tokens. It named nothing new to them. | The same two | They had found both before, one by `git grep` for the name of the method and one by opening a report that the issue points to. | 1, "In the export example", which now came before the example. Three readers found it by reading the page. |
| The Investigate method gathered by subject, and when to hold the merge of an unanswered choice, December 2026 | Its author, who opened the entries this time | 70 before the last repairs | 4. Three entries on unanswered questions and on what left the methods, and a link in the Design method to what had moved | Three, by opening the entries. Not the link, whose row was the first and showed the sentence before it. | |
| The same | The reviewer of the record, after a search of their own | 84, about 4,500 tokens. It named nothing new to them. | 1, the link that the author had passed over. The author had repaired the others. | Yes, and `git grep` for the name of the page had found it before. From the row alone they might have passed over it. | None |
| Small repairs of the Plan, Implement and Contribute methods, December 2026 | Its author, on the pages alone, who opened eight of the entries | 17, all read | None | | |
| The same | The reviewer of the record, after a search of their own | 57, about 4,500 tokens for the whole output. Five came from the edit of the roadmap. It named nothing new that mattered. | None | | 1, a row of a table in Plan about “the diagnostic”, whose example now came later. Another reader found it by reading the page. |
| A part of the Author method gathered, and a reference on how to gather a page, December 2026 | Its author | 41, all read | None | | |
| The same | The reviewer of the record, after a search of their own | 41, about 2,500 tokens. It named nothing new to them. | None | | None. It had lost one `%%` citation and put another above the wrong passage. The rows showed both and could not tell that something was wrong. |
| Links and lost headings in the command itself, December 2026 | Its author, who opened the entries that cite the design and the issue | 37, all read | None | | 1, "Generated files and changelogs do not count as changed" in the README of the command line, which the author had edited a few lines above. The reviewer of the record found it by reading the page. |
| Parts of the Record method moved to references, December 2026 | Its author, who opened the entries that seemed affected | 63 and 56. The first list read, the second skimmed. | 1, a link in the reference on instructions to the arrangement of maps, which had moved | Yes, and repaired before the review. The repair was incomplete, since the new target lacked a part of what the link promised. | 2, a heading that counted habits without an answer and a sentence that counted what had left Record. Both stood in a page that the author had edited, and the reviewer of the record found them by reading around the edits. |
| The links to references in all methods, December 2026 | Its author | 25 and 30. The first list read, the second skimmed. | None | | 1, a design that said who the page on habits is for, after the list in AGENTS.md no longer said so. It names the page without citing it. The reviewer found it by comparing the line with the page and the design. |
| Passages that left the Design method, December 2026 | Its author | 41 and 33. The first list read, the second skimmed. | 2. `design@methodology@a-discussion-shows-how-ideas-were-tested` said that nobody knows yet whether agents follow the method, which the owner had just reported on. `design@methodology@no-handbook-page-over-40000-bytes` sent readers to an issue for Design's list, which was gone | The first, and repaired before the review. Not the second, whose row showed the false sentence | 1, a paragraph that relied on a table which had gone. It uses the words of the table and does not cite it. The reviewer found it by searching for those words. |
| Passages that left the Investigate method, and principles as required reading, December 2026 | Its author | 28 and 38. The first list read, the second skimmed. | 1, `design@methodology@no-handbook-page-over-40000-bytes` named Investigate among the methods still to be judged | Yes, and repaired before the review | 3. Two designs relied on examples that had gone, and the reviewer found them by opening the design cited above each cut. An issue named a third, which a search for the words of the example finds. |
| Passages that left the Review method, December 2026 | Its author, on the page alone before the records were edited | 20 and 13, all read | None | | None. What the reviewers found false was in the new text. |
| Passages that left the Plan method, December 2026 | Its author, on the page alone before the records were edited | 15 and 6, all read | None | | 1, `design@methodology@early-scrutiny`, which said that the instructions single out one moment for early scrutiny. The new order in Plan is a second. Neither passage cited the other. The reviewer of the record found it by searching for the words of the changed sentence. |
| Passages that left the Implement method, December 2026 | Its author, on the page before the records were edited, who opened the entries on repairs and on splits | 5 and 12, all read | 2, by their entries only. `design@methodology@repair-decisions` explained an example that had gone, and `design@methodology@module-split-guidelines` said "strongly prefer" | Yes, and repaired before the review. The second repair was wrong, since the lines above it argue against it | 2. `design@methodology@adverse-conditions` described a table that had gone, and the reviewer found it by opening the design cited above the cut. `issue@mutate@a-mutation-of-a-manifest-leaves-the-lock-file-rewritten` spoke of advice that had moved, and a search for the subject finds it |
| Passages that left the Author method, December 2026 | Its author, on the pages before the records were edited, who opened four of the entries | 14 and 18, all read | 3, by their entries only. `design@knowledge@value-of-guidance` spoke of four questions in Author, which are now in a table of five. `design@methodology@no-handbook-page-over-40000-bytes` said that Author was still to be judged, and `design@methodology@teaching-a-method` explained an example that had gone | The first, by opening the entry, and repaired before the review. Not the others, whose entries the author did not open again. The reviewers did. Two citations that the list showed "in a line you removed" had been lost by mistake, and are back | |
| How records explain the present state, December 2026 | Its author, who opened the entries that seemed affected | 26 and 25, all read | None. One row named an open task on statements that teach nothing, which the author did not know and which overlaps with the new one. | | |
| The same | The reviewer of the record, after a search of their own | 30 and 48, about 5,500 tokens. Nearly half of the second list came from edits of the roadmap and of this issue. One entry that only shared words showed them a gap. | None | | 1, a request in `design@methodology@methods-gathered-by-subject` to tell the event of each rewrite there. No citation connected it. The reviewer found it by searching for the words of such a request. |
| Passages that left the Record method, December 2026 | Its author, after the records were edited | 80 and 66. The first list read, the second skimmed. | 1, by its entry only. `design@methodology@method-occasions` said that Record teaches how to present a change of meaning, which had gone. | No | |
| The Assessment method revised, December 2026 | Its author, who read the first list | 37 and 42. The first list read, the second not. | None | | 2. Investigate still sent readers to Assessment for advice that had moved to a reference, and a design said that Assessment is left as it is. The first links to the page as a whole, the second names it without citing it. Both reviewers found the first. |
| The wording of the Investigate method, December 2026 | Its author, who looked at which places it names and opened few | About 45 places | None | | 1, a row of `design@methodology@what-a-method-keeps` that quoted a passage which had gone. The same subject was edited a few rows further down. Both reviewers found it. |
| The same | The reviewer of the record, after a search of their own | 80 and 66, about 9,600 tokens for the whole output. One row showed them a sentence that had lost part of its support. | The same one | They had found it before, by searching for the words of the passage that went. | 1, `issue@knowledge@sharing-tentative-observations`, which keeps apart the memory of a harness that the new text had called maintained. Nothing cites it from there. |
| Design divided into Design and Discuss, December 2026 | Its author, after the records were edited | About 100 and 70. The first list read, the second partly skimmed. | 3. `habit@agents@decides-for-the-owner` and `design@methodology@plan-handoff` said when an unanswered choice waits, and `issue@methodology@how-many-examples-do-the-methods-need` still waited for the two dialogues | Yes, and repaired before the review | 6. Contribute, `design@knowledge-architect@owner-reservations` and AGENTS.md still let an agent decide what an open discussion or the owner's choice of a plan now settles, `design@methodology@early-scrutiny` counted the moments wrongly, and two entries still called Design close to the size limit. The size was in no list, since nothing connects a length with its page. |
| When to archive a design discussion, December 2026 | Its author, who read the first 60 lines of the output | 62, and 20 entries | None in what was read. The rest listed the paragraph of Plan that a reviewer later corrected. | No. They read without the list. | 3. The line of `register@methodology@grounding` on the saved exchanges, a row of `design@methodology@what-a-method-keeps` on how to save one, and `issue@methodology@preserving-work-evidence-in-history`. None cites what was edited. |
| Two commands that change which commit holds a file, December 2026 | Its author, who read the first two lists in part | 98 and 79 | 1, by its entry only and in the last list, which only shares words. `design@knowledge-architect@git-typed-by-hand` counted two cases that need no clean tree, and there are more now. | No | 1. `design@methodology@plan-handoff` spoke of the plan of these commands as active. It names them in words and cites neither the plan nor their design. The reviewer of the record found both statements. |
| Names that tell what an entry teaches, and parts of the Record method moved, January 2027 | Its author, after the records were edited, who read about the first 90 lines of the output and its end | 108 and 69, counted after the repairs | 1, by its entry only. `design@methodology@no-handbook-page-over-40000-bytes` said that Record had grown back to its limit, which this change had made false. | No. The reviewer of the record found it by measuring the page. | 1, the comment above “Leave quotations as they were written” in Record, which described what its section asks. It stood in the page that was edited, and a reviewer found it by reading there. |

In the first piece the reviewer of the exchange read all 32 sentences and found the same one. In that first piece the reviewer of the record wanted the command after their own search, as a check that nothing is missing. In nine later ones it named nothing new to them, and in two it showed them a gap that was no false statement.

## What the misses can teach

The owner expects this comparison to suggest improvements, and what usage to recommend. So say for each statement found outside the lists what connected it with the change, and how it was found.

| Why the lists lacked it | What it may suggest |
| --- | --- |
| It was linked in a way that the command does not follow | Another link to follow |
| It should have cited what changed | A question for the author or the reviewer, or a new relationship |
| It uses other words for the same thing | A search in one's own words beside the command |
| It stands in the page that was edited | Reading the page again, which no list replaces |
| The code calls what the statement describes, and no citation says so | Looking at who describes a changed or newly used function |
| It speaks of a page by name and does not cite it, as records do of our methods | A search for the name |
| Nothing could have connected them | A limit to state |

A statement that was in the lists and that a reader passed over matters as much. It speaks about the length, the order or the sentence shown. By December 2026 several authors passed over one. In most of these cases
the row showed another sentence of the entry, and that one was true. So an author should open the entries that the change could concern.

## What else to watch

- A `%%` citation in the handbook can end up above another passage when text moves. The command could show the citations whose next passage changed.
- Does an author open the entries now that the first lines ask for it?
- A link to a whole page is listed whenever the page lost a heading, whatever the link is about. Do these rows get read?
- Would one entry or one function at a time serve an author better?
- When an entry that only shared words turns out to matter, its reader knows why. Is that a good moment to write the citation or the reliance that was missing?
- Does a mark for a changed claim, given by the author, shorten the list enough to be worth writing?

See `issue@knowledge@which-relations-should-guide-knowledge-selection` for what new relationships could add.
