# knowledge-architect principles

The rules every future design decision on their subject follows, and why. Each principle is a
level-three heading carrying a slug, in a subdocument this README links, cited as
`principle@<slug>` with no anchor, since the project's root alone carries the register. Each body
states the argument for the rule's future obligation and carries a `**Constrains:**` list naming
the Components whose design it constrains, or `*` for every Component. The goals they serve are
`register@goal`; each design a principle did not keep is a `rejected` entry it cites, in
`register@knowledge-architect@rejected`, or, where a head of a Component cites it as its own rival
too, in that Component's `rejected` home, cited by both.

The principles are grouped by subject, one subdocument per subject, listed below. A subject heading
carries no principle; each principle is one level-three heading below it.

- [The record and the workflow](the-record-and-the-workflow.md): where the record lives and how a finding is repaired, what the installed text needs of the project that installs it, what is asked of a target project and how a cost is argued, and the situations the workflow and the checker are designed for
- [The tools](the-tools.md): what a command answers, writes and prints, how the tools reach git and Cargo, and how code is tested
- [The checker](the-checker.md): what a check reads, what a finding says, and what a fix and a generated file hold
