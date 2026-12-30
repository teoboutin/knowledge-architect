# Gather a page by subject

%% See `design@methodology@methods-gathered-by-subject`, which tells what went wrong when we did this with our own pages.
Instructions grow by additions, each at the place where somebody noticed a need. After a while one subject stands in several
places, and a reader who comes for it finds only a part. Gathering a page puts each subject in one place and keeps what the page says.

It helps with the methods, references and roles that your project wrote, with its long additions to ours and with its introduction. Edit their
sources in .knowledge-architect/handbook-src/, as [Maintaining this handbook](handbook:references/handbook.md) explains. Every published page is generated, so a change there would be lost.
Of a page that ends with an addition of yours, you can only gather your part.

Use this page with [Author](handbook:methods/author.md#when-you-change-or-remove-an-instruction), which says how to judge a single passage that changes, moves or goes.

## Does the page need it?

We expect that mostly the owner will ask for it. You can also propose it when you see these signs.

| Sign | How to look for it |
| --- | --- |
| A reader has to collect one subject from several places | Take two or three real tasks. List the passages that each one needs, and the headings you would have opened to find them. |
| A subject is introduced again each time it returns | Look for the same example, warning or definition in other words. |
| What the reader must do is spread through the text | Try to list the responsibilities from the headings alone. |
| A heading promises something else than its text gives | Read the headings as a table of contents. |

A subject in two places can be right. The same caution may meet its reader at two different moments, such as before a dispatch and before a clean-up. Ask whether
the reader needs both places for one task.

Each rewrite can lose something. We gathered four of our methods in this way, and had to repair something in each. So choose the smallest change that helps.

- **Leave the page** if each subject stands together. Say so, also when the owner asked for the rewrite. Few readers and little use speak for waiting too.
- **Move or link a few passages** if a reader would miss only those.
- **Gather one subject** if only that one is scattered, and leave the rest alone.
- **Gather the whole page** if most tasks have to be collected from several places.

## Agree on what may change

Discuss with the owner whether the aim is order or also a shorter page. If it is order, remove only what is said twice. When something else looks removable, leave it in place and put it on a list with
why it might go and what it does for its reader. A removal hidden in a rewrite is hard to notice, and the owner can judge the list on its own.

Take one page at a time, with its own review. The first one teaches you what goes wrong in your project.

## Rewrite the page

1. Keep a copy of the old page. List what links to it, and which records speak of it by name.
2. Name the subjects, and note for each passage which one it serves.
3. If the page has binding responsibilities, list them near the top, each with a link to the section that says how. Do not make the list longer than what bound before.
4. Give each subject one section. Where another section needs it, leave a link and enough words to know when to follow it.
5. Consider a reference for what only some work needs, so that the ordinary case does not pay for the rare one. Keep in the page the occasion for opening it, and say what the reader will find there. If the step goes wrong without it, tell them to read it before that step. “See” only offers it, and agents often pass over an offer. What every reader needs stays in the page. The page on maintaining the handbook says how to declare a new one.

A passage can leave the page only if its reader notices the occasion. If they would make the mistake without noticing, they never open the reference, so
the warning stays where they are. A role is stricter. Its agent may receive nothing else, so keep in the role whatever it cannot do without.

## What goes wrong

The words can all survive and the page still say something else. Look for these.

| What happens | How to look for it |
| --- | --- |
| A merged table or list turns a suggestion into a rule. | Compare the headings and the sentence before the table. Did “possible”, “usually” or “for example” go? |
| A passage moves without the caution that stood beside it. | Follow each link to a moved passage and read on until its end. |
| An example is used before it is introduced. | Search the page for each example that several sections share. |
| Advice arrives after the choice it was meant for. | Go through a real task in order. |
| A new heading leaves out a case that the passage also served. | Ask who used the passage before. Would each of them open this section? |
| “Above”, “below”, “this” or “both” now points to something else. | Search for such words in and around what moved. |
| A `%%` comment in the source, which tells the next editor why a passage is there, stands above another passage, or no longer covers the sections that left its heading. | Check each one. It may have been wrong before, so look at the commit that wrote it. |

Then look around the page.

- Other pages may still link to it for what has moved. `{{command}} check` does not notice a link to a heading that is gone.
- Records may speak of the page by name without a citation. Search for the name.
- The opening and the description of a page that received a passage may no longer cover what it holds.
- If others link to your pages, tell them which headings are gone and where the text is now.

## Check the result

List each sentence of the old page that is not in the new one word for word, and find the place that says it now. A small script does this well. It
cannot see a sentence that kept its words and lost its effect.

So have a gathered page read by people or agents who did not write it. One question for each of them works better than one reader for all. If you only moved a few passages, the first of these is enough.

- One compares the two editions, passage by passage, and looks for changed meaning.
- One tries the new page on a dozen real cases before seeing the old one.
- One looks at what else speaks of the page, such as the project record.

[Review](handbook:methods/review.md) says how to send them. Give the owner the page to read, the list of what could leave, and anything that readers now owe or may do that they did not before.
