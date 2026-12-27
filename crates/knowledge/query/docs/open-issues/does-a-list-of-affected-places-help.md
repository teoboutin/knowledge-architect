---
kind: question
---
# Does the list of places that a change may affect help its reader?

`klarch search --change` lists what cites a change, what is cited beside it and what shares its words, per `design@query@search-starts-from-a-change`. On known cases the lists led to the entry with the false statement for 23 of 37.
That does not show that a reader would have noticed it.

## Why it might not help

- The list can be long. The median change of `grounding@knowledge@what-a-change-makes-false` had about 50 rows in the first two lists, and one had 936.
- False lines stayed although a tool had printed them to the author's session. We do not know whether they were read.
- Few changes make anything false elsewhere, so nearly every row is still true. That teaches a reader to skim.
- A reviewer who has the list may stop searching for what it lacks.

## The trial

The owner wants to try it in our next record reviews, and would also consider it for grounding our own changes. We do not mention it in the methods until we know more, so other projects meet it only in `--help` and the changelog,
which call it experimental. .knowledge-architect/guide.md asks for it here. After a few more pieces of work, decide whether the methods should recommend it, to whom, or whether to remove it. We have not settled which result would speak for
either. Count pieces of work and not rows, since one change gives several. All of them would come from this repository, so a trial in another project should come before a recommendation to all.

For each use, add a row. Count a statement only if the change made it false. After a review, the session that asked for it compares what all its reviewers found with the lists, also those who
did not run the command.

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
| The Design method gathered by subject, December 2026 | Its author | 52, all read | 2, by their entries only. `design@methodology@guidance-selection` said that nobody had judged what could leave the page, and the row showed the sentence before it. `issue@methodology@passages-that-say-the-same-thing-twice` still proposed what this change had settled. The author had edited another part of it. | No. The author told the owner that there was none. | |
| The same | The reviewer of the record, after a search of their own | 52, about 2,500 tokens. It named nothing new to them. | The same two | They had found both before, one by `git grep` for the name of the method and one by opening a report that the issue points to. | 1, "In the export example", which now came before the example. Three readers found it by reading the page. |
| The Investigate method gathered by subject, and when to hold the merge of an unanswered choice, December 2026 | Its author, who opened the entries this time | 70 before the last repairs | 4. Three entries on unanswered questions and on what left the methods, and a link in the Design method to what had moved | Three, by opening the entries. Not the link, whose row was the first and showed the sentence before it. | |
| The same | The reviewer of the record, after a search of their own | 84, about 4,500 tokens. It named nothing new to them. | 1, the link that the author had passed over. The author had repaired the others. | Yes, and `git grep` for the name of the page had found it before. From the row alone they might have passed over it. | None |
| Small repairs of the Plan, Implement and Contribute methods, December 2026 | Its author, on the pages alone, who opened eight of the entries | 17, all read | None | | |
| The same | The reviewer of the record, after a search of their own | 57, about 4,500 tokens for the whole output. Five came from the edit of the roadmap. It named nothing new that mattered. | None | | 1, a row of a table in Plan about “the diagnostic”, whose example now came later. Another reader found it by reading the page. |
| A part of the Author method gathered, and a reference on how to gather a page, December 2026 | Its author | 41, all read | None | | |
| The same | The reviewer of the record, after a search of their own | 41, about 2,500 tokens. It named nothing new to them. | None | | None. It had lost one `%%` citation and put another above the wrong passage. The rows showed both and could not tell that something was wrong. |

The reviewer of the exchange read all 32 sentences and found the same one. The reviewer of the record would want the command after their own search, as a check that nothing is missing.

## What the misses can teach

The owner expects this comparison to suggest improvements, and what usage to recommend. So say for each statement found outside the lists what connected it with the change, and how it was found.

| Why the lists lacked it | What it may suggest |
| --- | --- |
| It was linked in a way that the command does not follow | Another link to follow |
| It should have cited what changed | A question for the author or the reviewer, or a new relationship |
| It uses other words for the same thing | A search in one's own words beside the command |
| It stands in the page that was edited | Reading the page again, which no list replaces |
| The code calls what the statement describes, and no citation says so | Looking at who describes a changed or newly used function |
| It sends the reader to the changed page by a `handbook:` link, for something that is no longer there | The command could follow these links, narrowed to the sections that changed |
| It names a heading that the change removed or renamed | The command could search for the old headings |
| It speaks of a page by name and does not cite it, as records do of our methods | A search for the name |
| Nothing could have connected them | A limit to state |

A statement that was in the lists and that a reader passed over matters as much. It speaks about the length, the order or the sentence shown. Four authors passed over one by December 2026. In three of the four cases
the row showed another sentence of the entry, and that one was true. So an author should open the entries that the change could concern, and the command could say that it shows one sentence of several.

## What else to watch

- A `%%` citation in the handbook can end up above another passage when text moves. The command could show the citations whose next passage changed.
- The role of the reviewer of the record tells them to look for the edited designs and files among the open issues with `git grep`. If the command is recommended, it could replace that.
- Would one entry or one function at a time serve an author better?
- When an entry that only shared words turns out to matter, its reader knows why. Is that a good moment to write the citation or the reliance that was missing?
- Does a mark for a changed claim, given by the author, shorten the list enough to be worth writing?

See `issue@knowledge@which-relations-should-guide-knowledge-selection` for what new relationships could add.
