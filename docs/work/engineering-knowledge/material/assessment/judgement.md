# Closing review of the owner judgement guidance and Assessment repairs

This review covers the changes after 94ee2e582 up to 12ce95627. Paths start
at the repository root and line numbers refer to 12ce95627. Q numbers refer
to the owner discussion. I compared the committed result with a supplied
extract of the exchange from the end of Q1438 through Q1444.

A further commit, 66df5f6f6, reached the branch while I was reading. It adds
an account of how approvals become constraints and lies outside this review.
I read its difference only to check that the findings below still apply.
They do, because it changes neither the published guidance nor the passages
cited here. Its own content still needs independent reading.

## Conclusion

The work is faithful to what the owner agreed, and I found nothing that
requires withdrawing it. One qualification agreed at Q1444 is missing from
the guidance on approvals. I recommend repairing it before integration,
because a sentence would do. Two smaller gaps concern the record of intent.

## Findings

### 1. The guidance says approval is not binding but omits what a departure requires

**Kind.** Demonstrated omission of an agreed qualification. The harm to a
reader is a credible risk that I have not observed.

**What was agreed.** Q1444 had two parts. The duty of judgement applies
throughout development, including to an implementer who finds an approved
design needlessly complicated. Consequential departures still warrant owner
participation. The owner answered yes and stressed that the duty applies
everywhere.

**What was published.** The first part is present. The second is not stated
where approval is explained.

- AGENTS.md:137 says approval alone does not make the solution binding. It
  asks the reader to build on the shared understanding. It says nothing
  about telling the owner when the result will differ.
- The essential responsibility at AGENTS.md:280-284 ends on the same point.
- `.knowledge-architect/handbook/methods/design.md:150-153` says that even
  after an approval “you could still find a better one”. The next paragraph
  returns to the owner only when evidence undermines the agreed approach.

**Case.** The owner approves an export layout. During implementation the
agent finds a simpler layout. Every premise behind the approval still holds.
One reader brings the alternative back. Another substitutes it and mentions
it in the final report, since the approval was not binding and no mistaken
premise was found. The owner then learns of the choice too late to shape it.

**What limits the finding.** Other passages point the right way. The next
responsibility at AGENTS.md:285 asks for owner involvement in consequential
design choices. Implementation says to revisit the choice in Design when
materially different solutions emerge
(`crates/knowledge/methodology/src/handbook/bundle/implement.md`, under
“Adapt the design to the real code”). A reader who combines them reaches the
intended result. The table is meant to work before anyone opens a method, so
the connection matters most there.

**Possible repair, assessed separately.** Add to the approval row or the
essential responsibility that a consequential departure goes back to the
owner while they can still shape it. Keep the word consequential. Without
it, routine details could become a queue of approvals, which Design warns
against.

### 2. The exchange that settled Q1442 to Q1444 has no committed copy

**Kind.** Demonstrated gap in preservation, easily repaired.

`docs/plans/engineering-knowledge/foundations.md:27-36` says this exchange
follows the archived selection through Q1441. It gives no place to find it.
The retrieval instructions in `docs/plans/engineering-knowledge/README.md`
also stop at Q1441. The Recording method asks contributors to save a
substantial discussion while they still have access and to include enough of
the question to interpret a short answer.

The working document also leaves out both parts of Q1444 described above. It
mentions advice without a project change, but omits the application to
implementation and the qualification about departures. The exchange is
therefore the only source that would reveal finding 1 to a later reader.

The earlier archive correctly covers the range the owner requested. The gap
arose because the discussion resumed afterwards. A short supplementary
selection, or a copy in the plan's `material/` directory, would close it.

### 3. The account of Q1441 omits the owner's own reason

**Kind.** Minor imprecision in attribution. The goal itself is correct.

`docs/plans/engineering-knowledge/foundations.md:16-21` says the owner agreed
to make the benefit explicit without limiting it to a list of activities.
Avoiding a restrictive list was the agent's argument. The owner accepted the
wording and added a reason of their own, that this statement need not be
associated with the methods. That reason is absent. Someone could later
reattach the sentence to the methods and believe they were respecting the
decision. One clause would preserve it.

## What withstood examination

- **Delivery.** The complete table and its explanation appear unchanged in
  AGENTS.md and all eleven worker briefs. The fuller responsibility appears
  only in AGENTS.md. The working document says so, and the message to the
  owner claimed only the table for workers. The shared review guidance
  separately asks reviewers to challenge the grounds of a result.
- **Placement.** The owner asked at Q1443 for the table in AGENTS.md, because
  a session may need it long before reading Design. The result does this and
  the design subject `design@methodology@fork-choice-in-weak-form` explains why.
- **Advice without a contribution.** Both the shared section and the essential
  responsibility cover it explicitly.
- **Explicit rulings.** Design no longer says simply to apply a ruling. It
  still requires respect for a ruling until the owner revises it, and the
  table asks for evidence against its grounds to be raised. I found no
  permission to override one.
- **Short answers.** The two contrasting examples lead a reader to the question
  that was asked. No special formula is required for a ruling.
- **The export example in Design.** The owner in that dialogue does require an
  investigation before the file changes, so the new reference to it is accurate.
- **Mistaken premises.** The advice that a correction may leave a choice sound
  matches the recorded case in the same design subject.
- **Goal wording.** docs/goals.md:35-38 matches the text agreed at Q1441. The
  previous wording shown to the owner matches the text at dc693974e.
- **The directory rename.** `issue@knowledge@working-documents` keeps the
  separate scope, the free internal organisation, the possible later
  distinction between kinds of document and the concern about the citation
  forms. The roadmap places it before the next release, as proposed.
- **Assessment repairs.** The method again compares another pass with other
  uses of time. Setting material aside is distinct from removing it. A caller
  is told to identify earlier findings that a fresh reader should leave until
  later. Recurring problems are again a cue in the catalogue. The stale Audit
  directions named in the earlier reviews were corrected, as was the checker
  addition. The cost of starting an audit and the fear of drift towards
  compulsory procedure are now in the maintained design.

## Coverage and limits

I read the changes to sources, design subjects, goals, issues, roadmap and
working documents in this range, both earlier Assessment reports, and the
complete Design and Review methods. I read the relevant passages of
Implementation, Planning, Recording and Assessment and searched the other
handbook sources for approvals, rulings and departures. I compared the table
in the generated files with its source by exact text.

I ran no builds, tests or `klarch` commands. Saved output reports passing
checks for the final commit and passing readiness gates. I did not repeat
them. I did not verify the archive as a whole, as requested, and consulted
it only to confirm its closing exchange and the owner's remarks on naming.
The extract cannot show what the interface displayed. Nobody has yet
observed agents using the new guidance, so its effect on their behaviour
remains unknown.
