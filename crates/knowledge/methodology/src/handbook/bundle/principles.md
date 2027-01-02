%% See `design@methodology@principles-are-instructions`.
# Write a principle or an operating assumption

Read this before you propose, reword or retire one. Both often come out of a design discussion.

Every agent reads all of them in full before it judges or decides anything, whatever its task. So a principle is an instruction to everyone who works on the project, and
[Author](handbook:methods/author.md) applies to it. It differs from a method in one way. It guides a judgement that recurs, and seldom gives steps.

## Is it one?

| What you have | What it is |
| --- | --- |
| Reasoning that guides several choices, also ones that nobody has met yet | A principle |
| A condition that several designs count on, or are likely to | An operating assumption |
| A reason or a condition behind one choice | Part of that design. Leave it there. |
| Something that the owner wants in its own right, even if a better solution did without it | A goal. Read [Foundations](handbook:references/foundations.md). Calling it a principle would let others revise what only the owner may change. |
| Advice that AGENTS.md or the handbook already gives | Neither. Agents would read it twice. If the handbook misses something that your project needs, [add to the method](handbook:references/handbook.md#add-to-the-handbook). |

Then ask two questions before you add one.

- **Would agents decide differently without it?** Try it on a second choice, and on a case where it would mislead. Everyone pays for reading it in every session.
- **Could someone use it who reads nothing else of the subject?** They meet it in the collection, among the others.

## What goes into it, and what stays beside it?

Declare it under a heading of the [design subject](handbook:methods/record.md#organise-subjects-for-readers) that explains why the project needs it. The collection takes that heading with everything under it. So what only
supports it goes under another heading of the same subject, where someone who doubts it will look.

| In the principle | Beside it, in the same subject |
| --- | --- |
| When it applies | The cases, counts and trials behind it |
| What to do or to ask then | Who proposed it, and in which words |
| Why, in general terms | The alternatives that lost |
| Where it stops, and what can outweigh it | What nobody has checked |

%% See `design@methodology@most-orders-go-without-a-reason` for why a story is a weak reason.
A story of what once happened does not tell the reader whether it says anything about their case. "The owner asked for this" gives them no reason either.

```markdown
### Say how complete a result is `principle:completeness-beside-the-result`

When readings can be missing, put their number beside what you compute from them. Whoever uses the
result cannot see the gap, and trusts an average that looks complete. If a format has no place for
the number, say in its documentation that the result can rest on fewer readings.

### Where this came from

In March a night lost 40 of 900 rows, and the weekly average was published without a remark. The
owner asked that this be visible. Stopping the import was the alternative, and would have lost the night.
```

An example that shows how to apply it can stay inside. Keep it short, and choose one that a reader of this project can place.

### What is different for an assumption?

It states a condition and orders nothing. Say what depends on it, how to recover from an exception and what would show that it no longer holds.

- **Keep its source inside,** in a few words, such as "the owner stated this" or "we saw it in most sessions". A reader has to know how far to trust it. Details stay beside it.
- **Separate what you expect from what you need.** That most sessions are short can justify a choice about the ordinary case. A condition without which a result is wrong deserves a stronger warning.

## How firmly does it bind?

Like a [plain instruction](handbook:methods/author.md#which-authority-does-the-instruction-need). Someone who finds a case where it is wrong departs from it and says why. Write it in that tone, and say what can
outweigh it. What nobody may depart from is a goal, or an instruction that the owner reserves in the project's introduction.
A rule that keeps someone's work from being lost binds too, wherever it stands. If a principle holds one, say so in it.
Say it too if the principle holds a priority or a choice of the owner, in a few words, since whoever wants to depart from it reads only the collection.

## When it no longer fits

- **One case with an exceptional cost:** explain the departure there, and leave the principle alone.
- **Exceptions that recur:** its scope is wrong. Narrow it, or find what the exceptions share.
- **Its reason or the condition has failed:** revise it, and look again at [what relied on it](handbook:methods/investigate.md#who-draws-a-conclusion-from-what-changes).
- **You reword it:** put both versions side by side. Would someone now act in a case that it used to leave alone, or the other way round?
- **It no longer earns its place among what everyone reads:** take the identifier off the heading and keep the explanation in its subject. Point the citations to that subject.

This is a design choice like others, so you can often make it yourself. Ask the owner first if the principle holds a priority or a choice of theirs, if they reserved the matter, or if
the change is [consequential](handbook:methods/design.md#decide-what-needs-discussion). Tell them in any case, since it changes how every later session decides.

## Read it as it arrives

Edit the design subject, run `{{command}} generate`, and read the result among the others in docs/principles.md or docs/assumptions.md. `{{command}} show principles` and
`{{command}} show assumptions` also print them, with the designs that declare their reliance on each.
