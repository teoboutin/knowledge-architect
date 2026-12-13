# knowledge-architect goals: The documentation model

The goals on the structure of a target project's documentation, on the model of it that tools read, and on what a target project writes for its developers and whom it reaches.

## A project's documentation has a defined structure, and a model of it that tools read `##documentation-has-a-structure-and-a-model`

knowledge-architect defines a structure for a target project's documentation, and a project
can declare kinds of entries of its own under it, to record the knowledge of its own domain that
the procedures of the workflow do not cover. Each recorded item
takes a name. A reference is written in a
readable form, the same in every project, in any text the checker reads, and it says what it
names, with one reading.

knowledge-architect provides a model of that documentation, which its tools read: what the project
declares, what its documents hold, the items they define and what each reference names. The model
reports no breach of a rule on what a document says. A tool of knowledge-architect can tell whether what it read is
complete and right,
and what is wrong where it is not.

## A project's documentation records the design its developers will need, with the intent and the arguments behind it `##design-is-recorded-with-its-arguments`

In a target project, the documentation records what was decided and why, each statement of it
where a developer will need it in later work, could not derive it again from the project's files
at a lower cost than reading it, and, for the reason of a choice, is likely to reverse that choice,
on purpose or without knowing it. Within that bound, each decision the project records in an entry
of its own carries its intent, its argument, and the alternatives that lost, with why they lost;
the reason of any other decision, where its code or its agent-facing text does not show it, is
recorded beside that code or that text; and what is outstanding is recorded, and so is the
evidence that would flip a recorded decision. The reason of a choice that a developer could not
derive again is recorded in the message of its commit in any case. A later session can then tell
what it may change, and what a change costs, without deriving again an argument it could not
derive cheaply, or reversing a decision blind.

## A target project writes for its developers only what they will need and could not derive again `##only-what-a-developer-needs-is-written`

In a target project, a statement written for its developers, in its documentation, in a comment of
its code or in its agent-facing text, is written only where a developer will need it in later work
and could not derive it again from the project's files at a lower cost than reading it. The reason
for a choice is written there only where, besides, a developer is likely to reverse that choice, on
purpose or without knowing it. A reason that fails any of these, such as the cost of renaming a
command its users type, where nothing but that cost argues for the name, or the reason for a choice
nobody is likely to reverse, is written in none
of these texts; the message of the commit that made the choice may still carry it. A statement no
developer needs any longer leaves, and its removal reverses nothing. A text written for the
project's users is not one of these texts, even where a developer reads it too. Each statement
written costs every session that reads it, and is one more to keep true when the project changes.

## A target project states each statement once for each of its developers `##each-statement-once-for-each-reader`

In a target project, two texts written for its developers, which reach the same developer in the
same work, do not both state the same statement, or a part of it: one states it, and the other at
most points to it. A text reaches a developer in a piece of work when that work loads it, or
requires the developer to read it. The message of a commit is not one of these texts, and neither
is a text written for the project's users, even where a developer reads it too.

## A recorded item reaches the work it bears on `##records-reach-their-reader`

In a target project, each recorded item keeps one home, and is cited at each
place where it bears on other work and where a project may write a reference the checker checks. A session working
at such a place meets the item, and a session changing the item can list what to read again.
