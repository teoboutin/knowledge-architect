# Check design: Reference spans and their lints

A broken citation is easy to report once it has been recognised. This area
deals with pointers that never reach that point because the author wrote
them in some other way, and with files whose readers can't follow any
citation. The rule that recognises a well-formed span is
`design@model@a-citation-is-known-by-its-first-word`.

The assembled changelog at the root of this repository is generated and is
not examined here. Findings about its text arise in the changelogs of the
crates it is built from.

## Report a citation written without its backticks `subject:a-citation-without-backticks-is-reported`

An author meets a finding on a citation and removes the backticks. The
finding goes away and the sentence still sends readers to the same place.
From then on nobody is told when that place disappears. Contributors have
done this repeatedly, usually because no form they knew expressed what they
wanted to say.

The checker therefore reports text outside backticks that has the complete
shape of a citation. It must start with a known kind and have the right
number of segments, each spelled as the grammar requires. This keeps email
addresses, web addresses and Git remotes out, since they fail on the first
word or the last. The repair is to restore the backticks, or to rewrite the
sentence if it names nothing in this project.

The finding concerns the spelling alone and doesn't wait to see whether the
target exists. Once the backticks are back, the ordinary check judges the
target.

### Where does it look?

Everywhere the scanner finds prose, including fenced blocks, Rust comments
and commit messages. A narrower version would have covered only the
comments in our shipped instructions, where the problem was first noticed.
A citation without backticks goes stale just as quietly in a design, so the
location gave no reason to stop there.

Quotations are left out under `design@check@quotation-read-by-no-id-lint`,
and placeholders in angle brackets are never read as citations.

### What if no checked form exists?

Sometimes the grammar really has no way to name the target. The author can
then write the plain text and cite, in the same paragraph, the issue that
records what is missing. The checker stays silent there. Its silence is tied
to a trace that others can find, and closing the issue leads back to the
sentence. `design@knowledge@plain-text-is-no-repair` explains why
plain text needs such a trace.

### What still escapes?

A citation that is both unquoted and malformed doesn't have the complete
shape. For example, a goal written with an unnecessary anchor is reported in
backticks and passes without them. Plain file paths and the names of things
that don't exist yet also pass. The known cases are gathered in
`issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`.

- `relies-on` `design@knowledge@plain-text-is-no-repair`
- `relies-on` `design@model@a-reference-is-live-in-every-prose`

## Report an entry's id used alone in backticks `subject:backticked-bare-id`

A sentence says that a parser follows a certain rule and gives the rule's id
in backticks. Readers who know the record recognise it. Everyone else has to
guess whether it names a design, an issue or a function. The list of the
entry's uses omits the sentence, so whoever deletes the entry has no reason
to look at it. Reviewers found several such leftovers after deletions, which
is what prompted the lint.

A backticked word that is exactly the id of an entry is reported, and the
repair gives the citations it could stand for. An id broken across lines at
one of its hyphens is joined first. The benefits of the complete citation
are explained in `design@knowledge@citation-purpose`.

### Why should an exact match be enough?

The lint reports only names that the project defines and that a citation in
this document could reach. A heading of a working document is a candidate
inside a working document and nowhere else. The names of functions, crates and entries of other projects
stay silent. Ids of at least two segments, required by
`design@model@two-segment-ids`, make an accidental match unlikely. Names of
areas are left out, because an area may be called by an ordinary word.

The survey made before the lint was built found about twelve bare ids that
were pointers across two projects, and three that were not. All three were
names of discussion topics in a table. The other possibility was to list
such spans in `klarch show` without a finding. That would have left each one
in place until somebody thought to look.

### Why list several candidates?

A design and an issue can share an id. Choosing the nearest would attribute
a meaning to the author on the strength of file layout. One finding lists
every candidate and the author chooses. The plain-word lint does the same.

### When is the suggested citation wrong?

The checker sees which entry has the name now. The sentence may be about one
that has gone. In one project a removed design had shared its id with a
discussion topic that was still open. A contributor followed the repair and
pointed fifteen sentences and a quotation at the topic. Every citation
resolved, and reviewers had to discover that the sentences had become false.

Read the sentence before accepting the suggestion. When it concerns
another entry that had this id and was removed, say so in words and cite
what replaced it, if anything did. The finding says this too, for every bare
id, since the checker cannot tell which sentences are concerned.

For this lint a commit message has two relevant trees, since a commit can remove the entry
it talks about. The candidates of both are considered, as explained in
`design@check@a-message-may-cite-what-its-commit-removes-or-a-later-one-adds`. The entry offered
can then be the one the commit removes, and its citation is right. That is why
the finding speaks of another entry.

## Report an entry's id used as a plain word `subject:an-id-used-as-a-plain-word-is-reported`

The same pointer can be written with no backticks at all. The sentence then
gives no typographic hint that it depends on an entry, and it goes stale in
the same way when the entry changes.

A word that is exactly an entry's id is reported wherever the checker reads
prose. The repair offers the citation. If the author meant the ordinary
term, it advises renaming the entry, because a name that people use without
thinking of the entry will keep causing the confusion.

### How can a prose word be evidence of a bad name?

A first survey seemed to rule the lint out. It found 713 matches in one
project and no pointer among those sampled. Most fell on ids of one word,
which led to the grammar of `design@model@two-segment-ids`. Among the longer
ids a second survey found two groups. Some matches were pointers written in
words. The rest came from entries named after a subject, such as the
structure of a turn in a game, where the name described the topic and not
what the entry said about it.

The owner drew the conclusion that shaped the repair. An id has little
reason to be used as an ordinary word, so frequent accidental use suggests
that the id is too general.

A goal is renamed only with its owner, under
`goal@owners-get-the-project-they-intend`. The finding says so, since an agent
would otherwise be invited to edit the owner's text to satisfy a lint.

### What counts as a word here?

A match has to stand alone. It isn't reported inside a file name, a path, a
longer hyphenated word or a citation, nor directly after a hash sign. Web
addresses and HTML comments are skipped, as is the `name` field that
identifies a skill or an agent in its metadata.

### When does the reasoning fail? `tag:warning`

It assumes that the matching text is prose. Strings in Rust code are often
read as prose too, and there an exact name can be entirely proper. In one
project a test used a backend's display name and a supervisor used a label,
and each equalled an entry's id. The contributors changed the code, although
the finding proposed renaming the entry.

If you are about to change working code to satisfy this lint, stop and
record the case in
`issue@model@string-literals-in-code-may-not-need-reading-at-all`. Matches in
real prose that are neither pointers nor signs of a general name would also
undermine the lint. Listing the words in `klarch show` without a finding
would then deserve another look.

## Leave quoted words to their author `subject:quotation-read-by-no-id-lint`

An owner says in a discussion that they want to keep a certain rule, and
names it by its id. The record quotes them. Asking for a complete citation
inside the quotation would ask the writer to put words in the owner's mouth.
The rules text of an external specification raises the same difficulty.

The three lints on ids therefore skip text in double quotation marks,
straight or curly, and blockquotes. The three are
`design@check@a-citation-without-backticks-is-reported`,
`design@check@backticked-bare-id` and `design@check@an-id-used-as-a-plain-word-is-reported`. The
writer can add a citation next to the quotation when readers need one.

### How far can a quotation reach?

A forgotten closing mark must not silence the rest of a file. A quotation
ends at the latest with its paragraph, and a list item, a table row, a
heading or the edge of a code block ends it too. Single quotation marks are
not recognised, because they are also apostrophes.

### What does the exemption leave open?

A pointer the writer places inside quotation marks goes unchecked. That is
the price of not altering anyone's words.

The exemption covers these three lints and the finding on a slug that defines
nothing, under `design@model@a-slug-elsewhere-defines-nothing`. A complete
citation in backticks is still resolved inside a quotation, so quoting an old
message that cites a removed entry produces a finding. Exact spellings kept as
evidence are discussed in `design@methodology@plain-text-exceptions`.

## Leave a name with one hash sign to other tools `subject:hash-slug-span-read-by-no-lint`

In most projects `#123` is an issue in a tracker, and a word after a hash
sign may be a channel, a colour or a heading. The checker reads a backticked
`` `#<id>` `` or `` `<word>#<id>` `` as text, even if the id happens to be
one of the project's entries. A pointer written this way is checked by
nothing.

### Why give up the check?

This was how entries were cited before the at sign was adopted. The form was
replaced before the first release, so no project using a released checker
ever wrote it as a citation. A lint for leftovers would have served two
known histories and asked every other project to explain its own notation.
In a survey that reported all such spans, the only finding was an ordinary
issue number.

The owner also expected a leftover to be unlikely, and review to
catch a slip.

### What strains that expectation? `tag:warning`

The old citations are nearly gone, but people still reach for the hash sign
when they name a heading of a working document. One wrong name of this kind passed every
check before a reviewer noticed it. The files of the same document named one
of its headings this way about 35 times, and the tools reported that nothing
referred to it. The slips on record were caught in review, as the owner
expected, though they took reviewers' attention that a check could have
spared.

The choice about old citations says little about this newer habit. A lint
limited to a document's own headings inside that document would not touch other
tools' notation. The question is open in
`issue@check@a-hash-slug-for-a-work-heading-is-unchecked`. A name in this form
that survives review and misleads someone is evidence to add there.

## Let the author replace a misspelled pointer `subject:id-lints-write-no-fix`

The lints on ids often know a citation that would fit, so `check --fix`
could write it. It leaves these findings to the author.

### What does the match fail to establish?

The match shows that a word equals an id. It can't show that the author
meant that entry. Several entries may share the name, the sentence may
concern one that was removed, or the word may be an ordinary term. In each
case an automatic replacement would produce a citation that resolves and
says something false. The passage would then look more reliable than before,
and the finding that could have prompted someone to read it would be gone.

`design@check@safe-fix-definition` reserves automatic repair for generated
files whose bytes the tool can determine. These sentences are written by
hand and their meaning is what needs repair.

- `relies-on` `design@check@fix-scope`
- `relies-on` `design@check@safe-fix-definition`

## Keep the lints on ids cheap enough to run every time `subject:id-lints-cost-bound`

Looking for ids in prose means examining nearly every word of the project.
Contributors run the check many times a day and the gates run it on each merge. A lint that made this noticeably slower would weigh
against its own usefulness.

The first implementation was measured before it was accepted. Lines without
a quotation mark, an at sign or a hyphen cannot contribute anything, and
skipping them early removed most of the added time. A change to the scanner
should preserve such shortcuts or show that it no longer needs them.

### When should the cost be reconsidered?

Reopen the scan when the lints add more than 10% to a check of this
repository. An agent proposed that figure as a default, and we found no sign that
anybody weighed it. Beyond it, look
again at `design@check@a-citation-without-backticks-is-reported`,
`design@check@backticked-bare-id` and `design@check@an-id-used-as-a-plain-word-is-reported`.

On 25 December 2026 the lints added 5 to 6%. Eight takes gave medians of
470 to 487 ms with them and 444 to 463 ms without. On 22 November, on the
same machine, three takes had given 9 to 11%, at about 265 and 241 ms. The
lints took between 21 and 28 ms each time. The rest had grown with our
sources, from 3.0 to 4.7 MB of Rust, and half of a check is spent parsing
those. So the proportion can also pass 10% because someone made the rest
faster.

Since 26 December the documents are read on several threads, per `design@model@documents-read-on-several-threads`, and a check takes about 180 ms.
Most of the work of the lints is done while a document is read, so it is shared out too. A reviewer's quick trial that day gave 3 to 5%, on a busy machine.

Take a proportion as a prompt to investigate. Time that people notice while
working would be stronger evidence than a small ratio of a fast command.

### How to measure it again

Build `klarch` twice in the same checkout, since a build is refused outside
its own, and copy each binary aside under target/. For the one without the
lints:

- in `judge_part` of `path@check@src/check/references.rs`, remove the arm on
  `Observation::BareName`, `Observation::PlainWord` and
  `Observation::UnquotedReference`;
- in `scan` of `path@model@src/scan.rs`, remove the call to
  `outside_backticks` and use `Vec::new()` for its result. If the call stays
  and only its result is dropped, the scan still runs and the lints seem to
  cost nothing.

Undo the edits, check that both binaries pass with no findings, and compare
them with `hyperfine -N -i -w 2 -r 10 '<with> check' '<without> check'`.
Swap the order between takes. The figures of December were taken like this
on an AMD Ryzen 9 9950X with Linux. The standard deviation was mostly 2 to
4 ms. We repeated one take in which something else on the machine had
disturbed the runs, with a deviation of 126 ms.

The commit that built the lints says that this baseline also lacks a scan of
backticked bare names that an earlier lint already ran. If so, the figures
overstate what the lints added. Nobody has measured by how much.

## Keep citations out of files whose readers cannot follow them `subject:citation-free-paths`

A crate's page on crates.io and its changelog are read by people who don't
have the repository open. A citation of a design may resolve perfectly in
our tree and appear to them as a strange piece of code. An ordinary check
would pass, since it asks whether the target exists. Here the difficulty lies
with the reader.

A project can declare such files in its manifest, under the globs described
in `design@model@citation-free-globs`. The declaration adds an obligation.
The other checks still apply, as `design@check@no-switch-turns-off-a-rule`
requires, so declaring a file can't be a way to quiet it.

### Files read away from any project

At the level `all`, every span that parses as a citation is reported and
none is resolved. Whether the target exists makes no difference to someone
who can't look it up. This is the level used here for
`design@knowledge-architect@package-include-whitelist` and
`design@knowledge-architect@changelog-section-fixed-at-release`. A released
changelog has a further reason. It describes a past version and shouldn't be
edited each time an entry it cited is renamed.

The cost is that such a file can't print an existing path of the repository
in backticks. The sentence has to describe the file or link to it with a web
address.

### Text that will be read inside another project

A template copied into other projects needs a finer distinction. A citation
of our own design would mean nothing there. A citation of `register@goal`
means something in every project, and forbidding it would take away a
useful direction.

The level `entries` admits what keeps its meaning elsewhere.

| Citation | At `entries` |
| --- | --- |
| `register@goal` | admitted |
| `register@work` | admitted |
| A path or register under `*` or `elsewhere` | admitted |
| A path or register under any anchor belonging to this project | refused |
| An entry of any register, including a goal or a working document | refused |
| A planned path | refused, since only a working document can use one |

An admitted citation is resolved like any other. A refused one is not, since
correcting its target would only lead to the refusal.

The level was introduced for the instructions we used to install, whose
parts usefully cited one another. Those are gone. On 25 December 2026 we found no use of it in this project or in
three others. The checkout of one of them was older than the level, and we don't know about further adopters. Ask who needs it before you
extend it, and consider removing it.

### How can such a file explain a citation?

It can use a placeholder in angle brackets. The scanner doesn't read one as
a citation, and it shows the reader the form without sending them anywhere.

## Offer only repairs that the file accepts `subject:citation-free-repairs-name-admitted-forms`

A changelog mentions a file by its bare path. The usual advice is to write
a citation with an anchor. The author follows it and is told that citations
aren't allowed in a changelog. Two findings contradict each other, and the
quickest way out is to remove the backticks, which hides the pointer.

Every finding in a citation-free file therefore respects the restrictions of
that file. At the level `all`, the repairs ask for words, or for a
placeholder where a form is being illustrated. At the level `entries` they
may also offer the forms admitted there. None of them suggests keeping the
text and dropping its backticks.

### When does the usual advice still fit?

At the level `entries`, a citation such as `register@goal` can be written
without backticks or broken across two lines. The complete form is allowed,
so the ordinary repair leads somewhere acceptable and is kept. The same is
true of the instruction citations in historical copies.

The test for a new finding is to follow its advice in such a file and check
again. `design@check@finding-names-the-repair` asks each finding to be useful
to the person who receives it, and that person sees only the file in front
of them.

- `relies-on` `design@check@citation-free-paths`
- `relies-on` `design@knowledge@plain-text-is-no-repair`
