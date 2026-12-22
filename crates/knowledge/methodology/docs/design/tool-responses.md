# What reaches the reader of a tool response

A tool can compute a complete answer while the harness delivers only
part of it. A size budget makes that less likely. Naming the range each
page carries lets a reader notice a gap and resume the same answer when
the budget proves too generous.

These subjects cover the pages our MCP server returns for operations
and the journal. Published methods reach their readers as files. For what
a file reader or a shell delivers, see `grounding@methodology@handbook-file-reads`.

## Identify every range of a frozen answer `subject:bounded-answer`

### Both ends can arrive without the middle

In our transport trials Codex kept the beginning and the end of an
oversized result and dropped the lines between them. Claude Code
returned the first lines of a large shell result and none of the
original lines of an MCP result of the same size. See
`grounding@methodology@workflow-probes`. A completion marker at the end
would have reassured the first reader wrongly. An instruction at the
beginning would never have reached the last one.

The renderer gives each part its ordinal, the total count, its byte
interval and its original length. It repeats the span, the sizes and what
comes next at both ends of the page. A reader who receives a passage
labelled as the second of three can ask for the others. A page that
ends a longer answer says it is the final part. Only a page holding
everything calls itself complete.

### What do the markers establish?

They help someone notice a loss and name the range to fetch again. An
agent reading the page can see a missing ending or a skipped part. It
has no practical way to count bytes or recompute a digest. A program
holding the received text can do better. It can check the declared
length, or compare the text with the original page and also catch a
substitution of equal length. The library offers both comparisons. Our
MCP server sends the page without learning what the model received, so
a successful send leaves receipt unknown.

### Continue the answer you started

Another worker can finish between two page requests. If a position
were a page number alone, the second request could join the end of a new
answer to the beginning of an old one. The cursor therefore names the
document by a digest of its content along with the position. A changed
document refuses the old cursor. The digest identifies content. Two
calls to the same tool that return the same text share it, so it cannot
tell the calls apart.

The server keeps the latest document for operations and the latest for
the journal. Reading a page looks there and runs nothing. Repeating the
original call to see its next page could launch another paid worker.
After a newer result replaces the saved one, recover the old answer
through the operation or journal identifier. See
`design@cli@grounding-pages` for how a connection uses this.

### Where can a page break?

Someone reading half an explanation may act before its qualification
arrives. The renderer keeps whole parts together where they fit and
splits a part only when it cannot fit alone, always between characters.
A budget too small to carry one more character is refused with the
position and a size that fits that character. Larger offsets can
lengthen the labels and force another increase. A page that returned the same
position forever would look like progress.

MCP currently supplies each rendered response as a single part, so its
pages break wherever the budget runs out. Dividing a response where its
meaning divides would give the reader better pages. The caller
would have to supply those divisions, since the renderer cannot
infer them from text.

### Keep transport details out of the explanation `tag:implementation-gap`

When moving methods to files we agreed that a dynamic response should
end with a completion indicator or instructions for continuing. A
reader should be able to act without interpreting offsets or comparing
digests. The cursor can carry the identity needed to avoid joining
pages of different answers.

The current renderer still exposes transport details at both ends.
Before changing it, revisit the truncation trials above. An ending
alone can be lost, or survive alongside an incomplete middle. Which
warning would actually lead a reader to retrieve the missing text?

## Bound both text and token estimates `subject:delivery-budget`

### One limit cannot stand for the other

A harness may cut a result by its size in bytes, by an estimate of
tokens or by a rule of its own. A page of English and a page of Japanese
with the same number of bytes can differ in tokens. We count the whole
rendered page, labels included, against a limit of 14,800 UTF-8 bytes
and a limit of 5,000 estimated tokens. Whichever is reached first ends
the page.

The estimate charges one token for every three ASCII bytes, rounded up,
and one for every other byte. With these values the byte limit comes
first for plain ASCII, just before the token limit. Text in a script
that takes three bytes per character reaches the token limit at about
a third of the byte allowance. A tighter figure would need the
tokenizer of the particular model. We accept shorter pages for
multilingual text to avoid that dependency.

### The defaults are cautious choices

The byte figure began as a conservative allowance in a trial of how much
of the record to deliver. The token figure came from a provisional range
chosen to stay below the truncation we had seen. Neither marks a point
where delivery failed. In the transport trial, samples of 30 KB arrived
whole by every route we tried. Raising a limit would save round trips.
It would also bring the page closer to boundaries that vary between
harnesses and versions, as `grounding@methodology@handbook-file-reads`
shows for files and shells.

A caller of the library can choose other limits. The MCP server uses
the defaults and offers no setting. Revisit them if ordinary results
regularly take several pages, or if a harness truncates a page that
respected both limits.

### The budget covers the page alone

The MCP response carries the page as structured content and again as
text, for clients that ignore the structured form. See
`design@cli@workflow-interface`. Quoting and the surrounding fields add
more. A client that puts both copies in front of the model would spend
over twice the budget. Check what a new client actually shows the model
before treating the limit as a bound on its context.

Commands in a shell print their whole result. Someone listing every
issue can still receive only a preview from the harness. See
`issue@query@the-issue-listing-exceeds-one-tool-result`.
