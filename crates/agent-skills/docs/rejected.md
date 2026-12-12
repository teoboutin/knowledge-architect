# Rejected designs — agent-skills

The designs the Component agent-skills did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@agent-skills@design` whose argument covers it. An entry stays `live` while its
reason holds, and is marked `void` when it no longer does.

### Asking at the pin move's merge whether to run each owed audit next, with a default to run it `##owed-audit-offered-with-a-default`

`live`. A default put to the owner is built unless the owner stops it, so an owner who does not
answer gets the owed audit run next, while when an adopting project needs it is the owner's to
weigh, as the owner reported that adopting projects hold it in an issue run at their discretion.

### Recording every losing thread of a design discussion `##every-losing-thread-recorded`

`live`. The rejected alternatives would grow by every thread of every discussion, including
proposals nobody would raise again, and a reader would search through them to find the few whose
refutation cannot be derived again in one round. It is kept here because a doubt remains: the owner
reported the filter still a little imperfect, and `goal@design-is-recorded-with-its-arguments` asks
for the alternatives that lost and why, which the filter records only in part.

### A spec plus a separate detailed implementation plan, each step written out with its code `##spec-plus-detailed-plan`

`live`. Both documents carry the same decisions and the second drifts from the first. Its refutation
also rests on the owner's account of real sessions, quoted in
`design@agent-skills@no-untested-snippet-is-authority`: implementers force such a plan's untested
snippets into the code at any cost and copy their comments verbatim. That observation cannot be
derived again in one discussion round, and workflows that write such plans are in common use, so the
alternative will be proposed again.

### Reporting a finding met outside the task without recording it ("finish the task, then say what you found") `##finding-reported-not-recorded`

`live`. The owner reported, from real sessions, that an agent left a small defect neither fixed nor
recorded, as a one-line mention inside a long report, where it is easy to miss. That observation
cannot be derived again in one discussion round, and the rule it defeats is the common one.

### Every design thread closing on its argument, the owner's word only overruling `##every-thread-closed-by-argument`

`live`. The agent closing every choice leaves the owner no proposal to make or challenge, against
`goal@design-with-agents-as-counterparts`; the owner reported that the owner's rough designs most
of the time, though not always, end up the better direction, and that the exchange drives a
design's quality. The fork rule keeps that exchange where two shapes survive. A doubt remains on the
cost of keeping forks with the owner's word, the owner's time, which no goal bounds, and this is the
candidate if forks put to the owner prove to be what keeps the owner answering what the record could
settle.

### Quoting the owner's words verbatim in a head whose ground is the owner's `##owner-words-quoted-in-head`

`live`. Two sessions bent such a quotation to get it past the checker, one by turning spans of
reference kinds still to come into placeholders, in the agent-configuration-entities milestone, one
by writing a reference form bare beside no issue entry, in the session that wrote
the spec of the path quick fixes; an intake of three retrospective files found both. A doubt remains that an
attribution keeps the scope a quotation showed, and this is the candidate if a misstated
attribution recurs.

### Putting an owner's answer on a reading back to the owner, with the source's reading as the default, when the source contradicts it `##owner-reading-answer-put-back`

`live`. thaum, a project that implements a published rules text, built this first, as a local
addition to the premise procedure. Two of its reviewers found that it still contradicted the rules'
authority: it put to the owner a question the text answers, and the question offered, as one option,
a behaviour the text forbids. That review evidence cost a review pass to obtain.

### Writing the design skill so that weaker models can follow it `##design-skill-for-weaker-models`

`live`. Rejected as a design goal: the workflow uses weaker models as implementers conducted by a
frontier model, not as the owner's counterpart in a discussion. The scripted comparison that entry
cites, which cannot be derived again in one discussion round, showed a smaller model reproducing the
format without the discipline. Simplifying for a cheaper model is a change that will be proposed
again.

### A delegated state, under which the owner hands a decision to the agent within a stated boundary, or a note recording that judgement was handed over `##delegated-decision-state`

`live`. A word that hands judgement over is an approval like any other, as is approving every
default on a quick read. A session decides what the record and its sources settle by the rule of
`primer@question-authority`, which every session applies, per
`design@agent-skills@questions-go-to-their-authority`, never by a grant, and `goal@the-owner-decides` keeps an action that cannot be undone with the owner. The state was decided and reversed in one revision of
designing-together, after five of that revision's eight blocking review findings fell on it: inside
a grant, a correction whose own action could not be undone ran with no word from the owner.

### Writing the discussion's ledger to a file during the discussion, so it survives compaction or a new session `##ledger-written-during-discussion`

`live`. An artifact an agent must update every round is one it forgets to update, and a stale ledger
stated with confidence is worse than none. Written with the least effort, as a draft, it answers the
first reason only. A survey of agent systems that keep state files found two properties a thread
ledger lacks: the state is corroborated against something outside the model, such as git, and every
system that lets a model overwrite its state caps it hard. A thread ledger's only corroborant is the
conversation, which is what compaction removes. In the runs of the designing-together skill, thread
states were correct without a file.

### No roadmap, with known undesigned work listed only as issues `##no-roadmap`

`live`. It held that a roadmap file would be a second schedule beside the issue register, and two
schedules drift; it accepted as its cost that the order of future work had no home. Two facts
defeated it. thaum, the first project to use the workflow, kept a file of its next milestones as an
exception to the installed skill: a need for order observed in real use, which cannot be derived
again in one discussion round. And a roadmap whose rows are only checked references is no second
schedule: the work stays in the issue register, and a row dangles, reported by the check, when its
work closes.

### A separate installed file holding the expectation sets, read only by those who judge findings `##separate-expectation-sets-file`

`live`. It would keep the sets out of every skill's text and out of the retrospective, at the cost
of a change to the install layout. The texts that read the sets, the retrospective, the intake and
the admission standard of the agent-configuration skill, would all reach them by a pointer to the
file, where today the two others point to the retrospective's section: the file adds one pointer and
removes none. A pointer to the section loads the section alone, so no reader of the sets loads the
rest of the retrospective through it, the admission standard included. It wins if a reader is shown
to need the sets where the retrospective's section cannot be reached, as a text read outside the
installed set would.

### A project's kept retrospective finding turned straight into an issue entry, with no analysis `##retrospective-finding-straight-to-issue`

`live`. The first use of this repository's intake, on five received files holding 40 findings, found
4 already repaired, 3 already recorded, 2 resting on a false premise, since a checked form already
existed, 2 whose report credited a repair the history places earlier, and 3 whose proposed fix would
have reversed a recorded head: 14 that the direct path would have recorded as open work or applied
against the record. Those files held mostly findings on the workflow; the rate on a project's own
file is not measured. The figures are those of the issue the intake's shipping closed, read with
`git log --diff-filter=D -- crates/agent-skills/docs/open-issues/a-received-retrospective-file-has-no-installed-analysis.md`.

### A transcript reviewer that reports every clause added inside a ruling, as the agent's addition for the owner to contest `##transcript-reviewer-reports-every-clause`

`live`. It protected the owner's rulings down to their wording, at the cost of a list of additions
in every review. The owner reported having meant the reviewer to check durability from the start,
that its reports in real sessions focused more on the wrong side, on the small deviations from what
the owner approved, and that an acceptance of the owner is rarely
about the exact wording, so that a detail or a better wording inside a ruling needs no report.

### A milestone document holding the design of every slice, with slice specs holding only their entry `##milestone-holds-every-slice-design`

`live`. It kept the whole design in one place to read. It lost to a measurement: the first milestone
written that way, structured-plans, had a README of 1,624 lines when it left, read whole at the
grounding of every slice. That cannot be derived again in one discussion round.

### Every decision that earns durable text goes through the design skill `##every-decision-through-design-skill`

`live`. It sends a member a head's argument covers, and a relocation that adds or removes no
decision, to a full discussion whose outcome the head already records, though such a change decides
nothing and the review judges whether it is one; and every new member through the design skill cost
a reversal for an ordinary extension, per `design@agent-skills@title-states-the-rule`. It is kept
here because a doubt remains: sessions have added to a head members its argument did not cover, with
no deliberation, which
`issue@agent-skills@a-member-recorded-directly-lies-beyond-its-head-s-argument` records, and this
alternative is a candidate where that recurs.

### One agent reading every issue and tripwire of the project for a piece of work `##one-agent-reads-every-standing-entry`

`live`. One agent's load grows linearly with the project: the standing entries of thaum at its
commit ef21314 hold 318,947 bytes. One agent reads every entry whole only while its context holds
them, and cannot judge so many entries reliably. It is kept here because a doubt remains: no
measurement shows that agents given a bounded load judge better, and one agent sees every entry
beside every other, where a group sees only its own.

### A second entry test that admits a decision because it constrains work not yet built `##entry-test-for-unbuilt-work`

`live`. Read against the 178 heads the design homes held at commit ca83444, which replaced it, by
four subagents, it admitted nearly every head under a wide reading, "governs future work", and
almost none under a narrow one, two of them reporting on their own that it does not discriminate.
Designed work that is not built has its home in a plan document, per
`design@agent-skills@design-home-is-built-intent`, so the test's narrow reading had nothing left to
admit but a policy, which the test that replaced it admits as a decision that no code and no text of
the project states.

### A manifest declaration in the published checker that reads only the `%%` lines of a path `##published-checker-reads-percent-lines`

`live`. It would have checked the comments while content/ stayed out of the walk, at the cost of a
key in the manifest format that every consumer's checker reads, built for this repository's use of
the workflow for its own text. It is particular to this repository's own use, and
`goal@every-target-project-can-adopt-it` has what knowledge-architect provides, the checker
included, hold nothing particular to one target project.
Taking content/ into the walk checks the comments with no new format. The reason is about a
declaration serving this repository alone: a declaration of paths that must cite no entry,
`[walk.citation-free]` at the level `entries`, per `design@check@citation-free-paths`, serves any
project that ships text, and is not covered by it.

### A checked form for a commit, resolved by its subject `##checked-commit-form-by-subject`

`live`. A commit of the branch is named by its subject, and nothing checks that a commit with that
subject exists. A checked form would read the history on every run, a cost that grows with the age
of the project, to check names that git itself does not make permanent. A check bounded to the range
`commits` judges fails too: a later branch's documents and messages cite, by subject, commits that
are no longer in its range, so the check must either load every commit or issue no finding on them,
and it then only confirms citations that are already correct. Its value is low, and a subject
written in prose escapes no check: it names history, not the tree.

### The rules on design heads in one section of the decision-recording skill `##head-rules-in-decision-recording`

`live`. The primer's own sections apply the reading of a head's ground at moments where no skill and
no agent is loaded: `primer@intent-and-claims` at a divergence between a head and the code,
`primer@question-authority` to tell an argued head from a fork's choice, and
`primer@owner-word-premise` at a choice at a fork that a new argument ranks. So the weak form and
what a ground means to a later session stay in the primer, in `primer@reading-heads`. It is kept by
test 3: the survey that found those moments is evidence that cost work, and
`design@agent-skills@one-home-for-head-rules` holds it with the command that takes it again.

### The entry tests kept in the primer beside the reading of a ground `##entry-tests-in-primer-beside-the-reading`

`live`. The entry tests are applied at a plan document's assembly, at a recording and while
implementing, each inside a skill that hosts them, so a copy in the primer loads them into every
session and subagent whose act does not apply them. It is kept by test 3: the survey of
`design@agent-skills@one-home-for-head-rules`, evidence that cost work, found no act that applies
them with only the primer loaded, the backstop's trigger aside.

### The rules on design heads whole in the primer, read again before a head is written or judged `##head-rules-whole-in-primer`

`live`. The primer is read once at the start of a session and can dilute in a long one, and a
reread is a pointer the session may skip, where a rule delivered in the text of its act reaches the
session at the act. `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
records the mechanism in real use for another rule of the primer. It is kept here, by test 1,
because choosing it would remove `skill@knowledge-architect-decision-recording@head-shape`, a
section of the installed text, an interface that a project's own text cites once it moves its pin.

### The rules on design heads as one fragment, hosted by the primer and by every text that writes or judges a head `##head-rules-one-fragment`

`live`. It keeps in every session's primer the shape rules that no act there applies, measured with
`wc -w` over `path@agent-skills@fragments/head-shape.md` but its `%%` lines, the size cost
`design@agent-skills@context-cost-of-agent-text` counts. It is kept here, by test 1, because
choosing it would remove `skill@knowledge-architect-decision-recording@head-shape`, a section of
the installed text, an interface that a project's own text cites once it moves its pin.

### A directive restated wherever it has to be delivered `##directive-restated-everywhere`

`live`. An inventory of the installed text at commit eee5176f found about ten texts restating parts
of the decision-recording skill, with nine inconsistencies between them and it; it is re-taken by a
fresh read-only subagent listing each statement of a rule on heads outside its home at that commit.
It is kept here by test 3: its refutation is that inventory, a measurement that cost work.

### A head's decision lined in the message of the commit that writes the head, judged row by row by the decision-record review `##decision-lined-in-the-commit-that-writes-its-head`

`live`. Each decision a commit wrote a head for, from no thread or cut otherwise than its closure
grouped it, took a line in the commit's message, its statements, its nearest rival and the fact that
defeated it, and the reviewer judged the lines row by row. Of 37 decision-record findings on such
lines in ten pull requests, 27 were repaired by a history edit of the branch, and 5 of the 11 that
depended on the rule were defects of a line whose head was correct: the lines added review rounds
over a record the head already held. The counts are those the commit "[plans] A milestone of two
slices: the rules on heads cut by act, and the session carries its own work" records.

### Splitting a head where its statements lose to different nearest rivals, or share no premise `##head-split-by-different-nearest-rivals`

`live`. Its words read two ways: seven disputes over whether a head is one decision, across pull
requests 106, 114, 117 and 118, each side citing its text, three over its exception clause, since
every parameter has a rival value, and one over a pair its two splitting clauses classed apart; the
commit "[plans] Repairs of the transcript review of the milestone on review rounds: the owner's R7
words kept to their scope, the seven disputes named, and Q4 applied whole" lists them with their
parties.

### Splitting a head where reversing one part leaves the other standing `##head-split-by-independent-reversal`

`live`. Four audits of the design heads, run apart, found that the test splits a rule from its own
exception, which always passes it, and that parts losing to different nearest rivals discriminate
better.

### A head citing every ruling of the owner as its ground `##head-cites-every-owner-ruling`

`live`. An audit of the heads added or rewritten in the week entry test 4 was added, up to commit
eee5176f, found about two in five of their citations of the owner to be an approval of the agent's
position, often a batch word, which made an approved default read as the owner's intent, and the
citation, deleted, took no argument with it. The figure is re-taken by a fresh read-only audit of
those heads at that commit, against the commits and plan documents that wrote each citation.

### A new member routed by the scope of the owner's approval, found in the history of each head `##member-routed-by-approval-scope`

`live`. It needs the word that approved a head found over the commits and plan documents that wrote
it, where the head's ground is read from the head itself. It is kept here because a doubt remains:
`issue@agent-skills@a-member-recorded-directly-lies-beyond-its-head-s-argument` reopens the routing
of a new member, with this alternative among the candidates.

### Conformance of the heads a harvest touches done in the harvest `##conformance-in-the-harvest`

`live`. The design-record review cannot judge fairly a head the harvest changed without conforming
it, and conforming it in the harvest brings into the harvest work nobody planned, often hard to do
properly there, on the owner's report. It is kept here because a doubt remains: a plan's list may
miss heads its work or its harvest touches, each of which then owes only what the change that
touches it writes, moves or makes false, as `design@agent-skills@existing-heads-on-touch` says, so
the conformance the list exists for reaches only the heads it names.

### A head's title stating the instance built, the members or the mechanism that exist `##title-states-built-instance`

`live`. It costs what `design@agent-skills@title-states-the-rule` measures, the instance stated as
the rule in a share of this repository's design heads, and rewrites of such heads, with their slugs
and tripwires renamed, that a member the argument already admitted forced.

### An audit method with no calibration and no re-check `##audit-without-calibration-or-recheck`

`live`. The re-check is `design@agent-skills@audit-passes-repeat-while-the-count-falls`, and the
calibration `design@agent-skills@design-record-axis-dispatch`. On the first audit of the
design-record axis on this repository, the re-check of each pass found violations the pass had
missed or made, and two agents read one shared sample entry two ways in two of the samples; a method
that trusted one reading per entry would have left both. The audit's commits, found with
`git log --grep='design-record axis'`, carry the counts.

### The repair of a head only when a change touches it `##head-repaired-only-when-touched`

`live`. A repair on touch never reaches a head no change touches, so a project's record stays under
the old rules after its migration. It costs the owner one proposal per head, at the moment a session
already edits it, where a project audit puts every item of its owner list to the owner at once: the
first audit on this repository put 72 items to the owner over three passes. It is kept because a
doubt remains on that cost to the owner's reading time, which no goal bounds, and it is the
candidate if a project's owner
finds an audit's lists too long to read.

### One generic auditor agent, briefed to read the axis's section of the skill `##one-generic-auditor-agent`

`live`. It puts the axis's standard behind a read the brief must ask for. The head-rules sweep that
preceded the audit skill ran that way, and the discussion that chose the agent recorded its result,
in its argument a16 of the deleted spec design-record-audit: "Today's sweep drafts came out uneven
where the brief was the only standard."

### A routing table in the project's root `CLAUDE.md`, one row per installed skill or agent a project skill or agent adds to `##root-routing-table`

`live`. Every project skill is already listed with its description each session, and a review's
added axes are owed through the dispatching activity's skill, so no row delivered anything those two
did not. Its "adds to" had to be widened for each new kind of link, and the first agentic-workflow
audit of this repository confirmed four findings that turned only on whether a row was owed.

### The agentic-workflow axis's corpus shared out among agents of one task, as the design-record axis shares out its entries `##workflow-corpus-shared-out`

`live`. The workflow functions as a whole, and the axis exists mainly to find two instructions in
different files that no single move satisfies; a contradiction across two files sent to different
agents is found by neither. It is kept here because a doubt remains: the corpus grows with every
skill and every repair, and may outgrow one agent's reading. `design@agent-skills@workflow-axis-corpus`
reopens how the corpus is shared out when an auditor's return says it did not read every file
whole, and this alternative is a candidate then.

### One workflow auditor agent per lens `##workflow-auditor-per-lens`

`live`. Each agent would repeat the axis's shared standard, the corpus, the finding standard, the
tags and the draft's shape, which is about half of any one of them, and it publishes one more agent
per lens into every installing project's agent directory. The concern it answers, one agent holding
every lens drafting mostly under lenses other than its brief's, was counted over the drafts of the
first agentic-workflow audit of this repository: more than a third of one agent's drafts named
another lens at passes 1 to 3 and 6, passes 4 and 5 not counted. After the first, one agent was
kept: a finding that several agents report is stronger proof of a problem. That count
measures what the workflow auditor is told to do, since a finding of another lens met on the way is
drafted under that lens, so no tripwire watches it.

### One repair per finding, at its site `##one-repair-per-finding`

`live`. It lost to a measurement on the first agentic-workflow audit of this repository: passes 1
and 2 repaired at their sites, 63 findings applied and 57 ruled by the owner, and the auditors'
returns of pass 3 put about 25 of its findings in the interactions of the rules those repairs added,
by the message of the pass-3 commit, "Pass 3 of the agentic-workflow axis stops the run: the count
did not fall, the repairs move to a method by cause".
`design@agent-skills@capabilities-not-structure` records the same effect from an earlier run.

### No bound on how much a pass's repairs add `##unbounded-repair-growth`

`live`. Passes 1 and 2 of the first agentic-workflow audit of this repository turned most of their
findings into added rules, which the auditors of pass 3 then found interacting, about 25 findings by
their returns, per the pass-3 commit named in the entry on one repair per finding,
`rejected@agent-skills@one-repair-per-finding`.

### Three runs of the audit's saved workflow per pass, the session reading the drafts, the groupings and the proposals between them `##three-runs-per-pass`

`live`. It lost to a measurement over the files of pass 4 of the first agentic-workflow audit of
this repository, `wc -l` over each set: the sort read 63 drafts, 3,738 lines, confirmed 36 findings
and refuted 3, each refutation one a verifier given the audit's commit messages can make; the merge
read two groupings, 1,074 lines, and made two choices of boundary; the confirmation read 23
proposals, 4,030 lines, and sent none back, by the session's own account, which no file records; the
diff read before the commit, 1,290 lines, changed three wrapped lines and one claim. The readings
changed little and took the bulk of the session's context.

### The session reading every draft again after the run `##session-rereads-every-draft`

`live`. In the sort of pass 4 of the first agentic-workflow audit of this repository, the session
refuted 3 of 63 drafts: 2 mechanically, a kept item and a pair of texts one move satisfies, and 1 on
the history of the audit, a pointer an earlier ruling had judged. An adversarial verifier given the
kept list and the audit's commit messages makes all three. It is kept here because a doubt remains:
`tripwire@agent-skills@verifier-refutes-a-true-finding` watches whether a verifier refutes a true
finding the session's sample of refuted drafts does not meet, and this alternative is the candidate
if it does.

### One markdown file per audit axis holding the steps of the manual fallback `##manual-fallback-file-per-axis`

`live`. It is a second home for the steps the saved workflow already holds, and pass 4 of the first
agentic-workflow audit of this repository confirmed such a drift between the skill's prose and the
script: the script's repair prompt had narrowed "the homes merged into one" to "the section of the
skill that owns the moment", which F81 of the pass-4 commit, "Pass 4 of the agentic-workflow axis,
run through the saved workflow: 36 findings confirmed, 23 causes repaired", repaired.

### The audit's workflow script kept in a fenced block of the skill, passed to the Workflow tool inline `##workflow-script-inline-in-skill`

`live`. Probes of Claude Code's Workflow tool, three files under the harness's workflows directory
after a reload, recorded in the message of the commit "The agentic-workflow axis's script ships as a
saved workflow in the installer's namespace", showed a saved workflow run by the name its `meta`
declares, its `args` passed through, and a file one directory deeper not found. A saved workflow is
run by name with nothing to copy, where an inline block lives in the skill as text no session needs
to read.

### The plain count of confirmed findings, its fall judged pass by pass over its context `##plain-confirmed-findings-count`

`live`. It lost to a measurement: each of pass 5's 38 findings of the first agentic-workflow audit
of this repository was classified by the commit that last wrote the words carrying its defect, with
`git blame -w -C` and a check that the words are absent at the earlier commit. 8 sat on text the
main branch held before the audit's branch, 16 on text the repairs of passes 1 to 4 and the commits
of the method by cause wrote, and 14 on text the method's one-run rewrite wrote. The counts of two
passes are taken over two different corpora, and each firing of the plain count, at passes 1 to 3
and at 5, was explained by the same churn, argued by hand.

### Fewer auditors on the two-readings lens, or a narrower scope for it `##narrower-two-readings-lens`

`live`. At pass 5 of the first agentic-workflow audit of this repository, the verifiers and the
session confirmed 37 of 38 findings, each lens with more than one agent produced findings no other
agent of that lens reported, and 14 of the 15 findings of the two-readings class were confirmed, the
session rejecting one, while 9 of the 15 sat on text the audit's own branch had just written.

### Defects in the text a repair writes, left for the next pass to find `##repair-defects-left-to-next-pass`

`live`. By the classification of pass 5 of the first agentic-workflow audit of this repository,
given in the entry on the plain count of confirmed findings,
`rejected@agent-skills@plain-confirmed-findings-count`, 16 of its 38 findings sat on text the
repairs of the earlier passes and the method's commits had written, and each such finding cost a
whole pass to surface.

### A confirmed finding of two readings left to judgement where no text rules either act out `##two-readings-left-to-judgement`

`live`. It lost to `design@agent-skills@no-two-installed-instructions-contradict`, under which
each installed instruction says what it requires plainly enough to follow without guessing what it
means. An instruction a reading confirms is read two ways is covered by an instruction, so it is
no case left to judgement. Its own rivals, such a finding dropped at admission and the session leaving it
alone, fall with it. It is kept here because a doubt remains on the cost: every repair is new text,
and new text is where the next pass finds defects, as
`design@agent-skills@capabilities-not-structure` records. Applied to pass 5 of the first
agentic-workflow audit of this repository, the test it rested on, whether another instruction, a
design head or a goal rules one of the two acts out, would have left 6 of the 14 two-readings
findings the session kept to judgement. It is the candidate if that head is reopened, under
`skill@knowledge-architect-design`, so that an instruction whose readings all lead to
acceptable acts meets it.

### The check of a repair against the design heads, the goals and the rejected alternatives left to the session at the application `##repair-check-left-to-session`

`live`. The application comes after the owner's ruling on the owner list, so the owner would rule on
a repair without knowing it reverses a head. It is kept here because a doubt remains:
`tripwire@agent-skills@record-check-misses-a-head` watches whether the check, whose search for the
heads that describe a behaviour is a judgement, misses one in the reviews of two separate audits'
branches, and where the check runs is then reopened.

### The commit messages alone as the record of an audit's passes `##commit-messages-as-audit-record`

`live`. A message holds the outcomes, not the evidence: the classification of pass 5's findings in
the first agentic-workflow audit of this repository needed that run's confirmed-findings file and
drafts, which only a scratch directory held. And a record carried by a message alone is lost when
its commit changes no file, which the rebase merge drops, as
`design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file` records from a probe
repository.

### Divergent verdicts between a review and an audit as a finding class with no lens of its own `##divergent-verdicts-without-lens`

`live`. Over the drafts of passes 1 to 4 of the first agentic-workflow audit of this repository, the
eight whose titles pair a review with an audit are about which axes review an audit's branch and
when the transcript review runs; none compares what the two count as a finding. A deliberate
comparison, made on the owner's request before that audit, had found the design-record auditor and
the decision-record reviewer judging rejected alternatives by two restatements of one rule, which
the commit "The decision-record reviewer and the design-record auditor judge the record by the same
rules" aligned.

### The session settling each calibration reading of the design-record axis, and reading again the drafts it bears on `##session-settles-calibration`

`live`. It puts a reading across every group back into the session, against
`design@agent-skills@one-run-pass`. It is kept here because a doubt remains:
`tripwire@agent-skills@calibration-reading-rejected` watches whether the session keeps rejecting the
readings an agent proposes, and this alternative is the candidate if it does.

### The agentic-workflow axis's cluster, merge and repair steps reused in the design-record axis's run `##workflow-repair-steps-reused`

`live`. An edit of a head adds no instruction, so two edits interact only where they touch one
paragraph or one slug, which the cross-check maps. It is kept here because a doubt remains:
`tripwire@agent-skills@rule-misread-across-groups` watches whether one rule is misread across groups
beyond the calibration sample, and this alternative is a candidate if it is.

### The outcome "a head in the wrong Component" removed from the design-record axis, instead of the auditor judging it `##wrong-component-outcome-removed`

`live`. It leaves a misfiled head unread until a change touches it. It is kept here because a doubt
remains that the auditors' judgements of a head's Component are mostly right. Each such finding goes
to the owner list, per `design@agent-skills@audit-outcomes`, so the owner rules every one and
sees whether they are mostly rejected, and this alternative is the candidate if they are.

### The standard on agent-facing text held in the primer `##admission-standard-in-primer`

`live`. Writing agent-facing text is not every session's work, and the agent-configuration skill's
trigger delivers the standard when it is, per `design@agent-skills@primer-limit`; the session that
wrote the statement its owner reported useless had loaded that skill. It is kept here because a
doubt remains: a session that edits agent-facing text inside another task may not load the skill
whole. `issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`
holds the instance seen and the discussion of where such a load is delivered; no addition that fails
the standard was reported from that instance.

### The checker's model printed by the binary, the primer pointing to the command `##checker-model-printed-by-binary`

`live`. A command reaches a session only if it thinks of running it, while the harness puts the
primer in every session's context. It would have added a command line, an interface others consume.

### A `rejected` entry naming the decision it lost to `##entry-names-the-decision-it-lost-to`

`live`. Each entry would name its winner, and `show` on a head would list its losers as a file and a
line. The head is what a design session reads, so the link
belongs there; written in both directions it is an inbound list kept by hand, which goes stale at
the next citation; and the framing assumes that every design not kept lost to one winner, which
does not always hold.

### Both directions of the link between a head and its `rejected` entries written by hand `##both-directions-written-by-hand`

`live`. Each side would name the other. An entry never lists what references it, since a list kept
by hand is stale at the next reference written elsewhere, per
`design@agent-skills@a-reference-claims-a-revisit`; the entry's side is `show`'s to compute.

### Both directions written, with a check that they agree `##both-directions-checked-for-symmetry`

`live`. It would keep both directions and catch their drift. The check needs to tell a citation of
a winner from any other reference in an entry's body, and a heading register has no field for it,
so it needs a syntax of its own that the head-only direction does not.

### The design-conformance reviewer dispatched on a discussion's checkpoint `##conformance-reader-at-the-checkpoint`

`live`. It would read the proposals as they stand at convergence, with an existing agent, against
the homes of the Components the question touches. The design skill's search reads the draft the
shapes have settled into, against the selection its seeds give after a seed review of every title
of the record, with a verdict per entry the command checks, before any thread closes, per `design@agent-skills@search-runs-once-the-shapes-settle` and
`design@agent-skills@search-reads-the-draft`, and the design-conformance reviewer
reads the plan document once it is written, per `design@agent-skills@plan-read-against-the-record`,
so a reader at the checkpoint would read the same shapes against the same record a third time. A
doubt remains that a search at grounding misses what bears on a thread opened later, which
`issue@agent-skills@a-record-search-misses-what-is-added-after-it` records, as a fired tripwire's question; this is its candidate.

### A listing command of design entries, cut into groups of 60 rows `##design-listing-cut-in-groups-of-sixty`

`live`. It would give even groups. It cuts a subject between two agents, and the owner reported that
a grouping by quantity alone would most likely make an agent read unrelated entries and read a
subject in part, while a subject's kept and rejected entries have to be read together.

### Groups of whole subjects bounded at 60 design entries, a larger subject cut into consecutive heads `##subject-groups-bounded-at-sixty`

`live`. It applied to design entries a bound of 60 entries, measured on the size of standing
entries in thaum. Cutting along whole subjects alone over a numeric bound, which no goal ranks: the
owner's ranking; and the owner reported that a subject of more than 60 entries is probably not divided enough, which an agent
should probably report; the
record searcher reports a subject whose size strained its reading, and the notice of
`design@query@clusters-packed-under-a-word-bound` names a cluster above its bound in words. A doubt
remains whether one agent reads a large subject reliably; this is the candidate if reports of large
subjects come with missed entries.

### A plan document deleted in the commit that completes its last harvest `##plan-document-deleted-with-its-harvest`

`live`. The review before the merge reads the tip, and four of its acts need the document there:
the transcript reviewer's search, the standing-state reviewer's criteria, the spec-conformity and
fidelity-of-relocation axes, and `git log -G` on a pair the harvest row states, which a row edited
in the deleting commit leaves in no tree. A branch that deleted its spec this way had every brief
name the deleting commit's parent, and a history edit then left those briefs naming a commit the
branch no longer held.

### The owner rules on each premortem cause, whether it is recorded as a tripwire `##owner-rules-each-tripwire`

`live`. Whether a risk is worth watching was held a fork no goal or decision ranks, the cost of
watching against the risk, so the owner ruled on each cause put under a label. The tripwire
standard ranks a cause by named conditions, so no fork remains, and the measured cost of the
ruling stood: the owner dropped 23 of 66 ruled causes of this repository, and about 45 of the 64
tripwires it then held watched a failure caught anyway, by a review, a test, the checker or the
owner, a subagent's reading of each entry, whose count the spec of the tripwire standard keeps,
deleted at its landing and found with `git log --diff-filter=D --name-only -- docs/plans/`; the owner also spent rulings on the wording and scope of tripwires.

### A recurrence of slips in separate pieces of work fires a tripwire `##recurrence-of-slips-fires`

`live`. Each slip shows the review or the check of its own work doing its job, so a count of slips
fires on that procedure working, which condition 3 of the tripwire standard excludes, and the cost
it would measure, the reviews' findings, is reported by the reviews themselves, which condition 1
excludes, per `design@agent-skills@slip-is-no-firing`. Kept on a doubt: it admitted the firing of
the tripwire on a member beyond a head's argument, which the counterfactual over 49 firings of the
deleted spec on the tripwire standard judged to need the tripwire, and the rule kept fires only once
a later procedure reads the text.

### A head's title held to two more tests, stating no more than its argument argues and aligned with the full scope of the decision `##title-tests-of-reach-and-full-scope`

`live`. The test of the full scope asks a title to cover its body, so each gap a review finds adds
a clause: two heads' titles reached 51 and 54 words under it and the test of a title false of its
nearest rival, both binding, counted over the `###` lines that
`git show c811787e --format= -- '*docs/design*'` adds, the slug removed. The defect the test of the
argument's reach catches, a title stating a rule its body does not argue, is caught by the test of
a title that misleads, per `design@agent-skills@title-misleads-bar`. Kept on a doubt: reviewers may
read "misleads" more narrowly than the two tests, so that a title wider than its argument reaches
the main branch, which `tripwire@agent-skills@misleading-title-found-on-main` watches.

### Two searchers, one for the design entries of a Component and one for the issues and tripwires `##searches-split-by-kind`

`live`. A cluster holds a head beside the `rejected` entries it cites and the issues and tripwires
that cite it, per `design@query@cluster-rooted-at-a-subject`, so a searcher per kind reads half of
every cluster; and a searcher that derives its own group by hand can drop an entry, where the work
list of `design@query@worklist-writes-and-verifies-the-reports` gives every agent its entries whole.

### A second search at convergence, of the entries changed since the first `##delta-search-at-convergence`

`live`. The five entries two pieces of work missed before their review were each recorded days
before the search ran, dated with `git log -S"##<slug>"` and `--diff-filter=A`, so a search of what
changed since would have met none of them.

### A standing question of the retrospective on transcript lines the command did not recognise `##retrospective-asks-for-unrecognised-lines`

`live`. The route through the command's header and the transcript reviewer's report over this
question: the owner ranked a question loaded and answered by every retrospective of every project
above the risk that a session does not carry the header's line into its retrospective, which no
goal ranks, per `design@agent-skills@unrecognised-entries-reach-upstream`; the route costs nothing
in a session that never runs the command. It is kept because a
doubt remains: the chosen route relies on the session carrying the header's line into its
retrospective, and this question would not.

### A `may-bear` grade on any entry the searcher cannot rule out, with a doubt that names nothing `##may-bear-on-a-doubt-naming-nothing`

`live`. In the search that grounded the discussion that first named the doubt, over this
repository, 80 of the 137 entries graded `may-bear` alone gave as reason that no bearing was
established or that the entry shared the subject, as the message of the commit "[harvest] The graded
entries' assembly, `klarch id`, the narrower grounding and the retrospective's new question
recorded" states, so their reasons gave the session nothing to choose its reading by.

### A goal among the seeds of the record search at a design grounding `##goal-seeds`

`live`. In the search that grounded the discussion that decided it, 29 of its 137 entries graded
`may-bear` alone carried the mark of one goal seed, each forced to a doubt because it cited the goal,
while every agent already held the goal, which every cluster agent holds by its title line and a goal
agent grades.

### A glossary in the primer of every term the workflow coins `##primer-glossary`

`live`. It adds to every session's load a second definition of each coined term the primer does
not use: 19 of the 39 coined terms that two or more installed texts used, and every term only one
text uses, when it was weighed, by the count and the command of
`design@agent-skills@term-defined-at-first-load`.

### The primer's terms section holding every coined term two or more installed texts use `##terms-used-by-two-installed-texts`

`live`. Of the 39 coined terms two or more installed texts used when it was weighed, 19 were not
used by the primer, each of them a second definition in every session's load that no sentence of
the primer needs; the count and its command are in `design@agent-skills@term-defined-at-first-load`.

### A trigger that sends a requested change to the design skill when the session judges its design not settled `##trigger-judges-settled-design`

`live`. The trigger asks a session to judge, before the load, what the skill's grounding finds out,
so it fires only in a session that already holds the skill's rule that an owner's proposal is a
claim to test. The two cloud sessions read for `design@agent-skills@settled-means-recorded` built
the owner's requests without loading the skill under this trigger; what they judged is not
observed, since their reasoning is mostly redacted in their transcripts.

### The design skill loaded before every change the owner asks for, with no exception `##design-load-unconditioned`

`live`. The work of a plan document was searched before it starts, at the grounding of the
discussion that converged on it or at its design audit, so the load pays a second record search for a design already recorded; one measurement of a search's cost:
at the grounding of the spec "The primer defines the terms it uses, and sends a session about to
change code to the record of that code", the search took 10 agents and about 1.07M subagent tokens,
summed from the agents' completion reports. It is
kept because a doubt remains: a session may read the exceptions of
`design@agent-skills@settled-means-recorded` too widely and build a proposal ungrounded, and this
alternative is a candidate if it does.

### The design skill's record search given the question alone as its work `##search-work-is-the-question`

`live`. A searcher gives `brings-back` against a shape, and a question gives it none, where the
retrospective intake and the design audit send theirs a shape. It is kept because a doubt remains:
a work statement holding the shapes may leave an entry that bears on the problem outside them graded
`unrelated`, which `issue@agent-skills@a-record-search-misses-what-is-added-after-it` records.

### The owner ruling on each acceptance criterion, at the premortem or when a later criterion is proposed `##owner-rules-each-criterion`

`live`. Without a standard that ranked a criterion, its application was a fork between the cost of
the check and the risk, so the owner ruled on each, and a criterion proposed after the premortem
waited for that ruling before the merge. Once conditions 1, 3 and 4 of the tripwire standard rank a
criterion, the ruling answers what the standard answers, and the owner's word bears on whether a
criterion's decision stands at the discussion its firing opens. Its argument was that a criterion
decides what the branch must build before it merges, and that the two criteria that had reached a
plan document of this repository against a goal had no ruling, one proposed at a premortem and one
while a slice's spec was written; its rival, no ruling and the design-conformance reviewer alone,
catches a conflict with the record, not a weighing, which the standard now ranks. It is kept
because a doubt remains: a criterion that costs real work enters a plan on the standard alone, and
the owner meets that cost only by reading the plan document.

### Acceptance criteria admitted on conditions 3 and 4 alone, a completeness check included `##criteria-as-they-stand`

`live`. A criterion named a built result under which it fails and gave its bound a basis, and any
check only the built code could apply was one. The census of the 61 criteria of the plan documents
deleted from docs/plans/ before 741f655e found about 49 completeness checks, which a review already
reports, and about 5 that failed the silence test; about one firing in ten tested a decision. A
criterion bound to pass, or one a review reports, holds the attention a criterion of a decision
should hold. Evidence that cost work to obtain refuted it.

### Acceptance criteria removed, each cause becoming a tripwire, a claim or nothing `##criteria-removed`

`live`. Removing criteria removes the duplicates the census found, and loses the 3 of the 61 past
criteria that took a measurement of the built result in use, which no test, gate, review or
tripwire takes, such as the falling count of an audit's passes that showed a decision wrong and led
to its redesign. The census that found them cost work to obtain.

### A choice at a fork reversed only by the owner `##fork-choice-reversed-only-by-the-owner`

`live`. A head whose ground was the owner's choice at a fork could be reversed by the owner alone,
an argument against it going to the owner as a question about their intent. It protected a
weighing the owner made and did not state; a weighing the owner states is an argument or a goal,
which the record keeps, and a choice no argument made has nothing a later argument would have to
defeat. It is kept because a doubt remains: a choice that reopens on a new argument could be
reversed back and forth by sessions, which a guard, a reopening only on what the fork's record does
not hold, is meant to stop.

### A fourth entry test, the owner's own intent confirmed when asked `##owner-intent-entry-test`

`live`. A decision earned a head when the owner, asked under a label, confirmed that a ruling an
agent could reverse as a small fix, or an argument the owner wanted kept, recorded the owner's
intent. An intent that states a purpose of the project, a scope that bounds one or a ranking
between two is a goal, which a goal-setting draft puts to the owner as the test's question did,
and any other intent, a preference about a mechanism included, is an argument or a choice at a
fork, so the test admitted nothing a goal, an argument or a fork does not hold. It is kept because
a doubt remains that an intent of the owner which is none of the three kinds, and which no argument
carries, is recorded nowhere.

### A goal's body bound to two to four sentences `##goal-body-in-two-to-four-sentences`

`live`. The bound did not keep goals short: on the drafts of this repository's 31 goals brought to
the goal standard under it, 9 goals broke it, and 51 of their 129 sentences ran over 40 words,
carrying the sets and the measures the standard asks for in long sentences that read two ways. A
session that argues from a goal applies it whole, so a longer goal costs it nothing.

### A goal judged only in use measured by the evidence from its use, where that evidence can be gathered `##goal-measured-by-evidence-from-use`

`live`. As a rule of the goal standard it puts a measure in the goal, which
`design@agent-skills@what-shows-a-goal-met-is-design` refuses; and a measure on use has limited
feasibility. It is kept because a doubt remains that goals
with no measure hold the work to them, and a head that says how a goal is shown met may take its
evidence from use where that evidence can be gathered.

### A goal carrying a measure, what the project builds that shows it met `##goal-measure-in-what-the-project-builds`

`live`. The measure is where a mechanism entered a goal, bound outright and argued against no
rival, as the two measures that `design@agent-skills@what-shows-a-goal-met-is-design` names show.
It is kept because a doubt
remains that goals with no measure hold the work to them.

### A goal carrying "for instance" cases of what it requires, admits and rules out `##goal-carries-reading-examples`

`live`. In the test that `design@agent-skills@a-goal-carries-an-example-only-for-its-direction`
holds, three goals rewritten without their cases, in the two that stayed goals every case either
repeated its goal's statement or closed a question of how much, which a design head closes on its argument. It is kept because
the test covered two purposes and no scope, so a doubt remains that a scope reads as intended without a case
of what it excludes.

### Every Component stating at least one goal `##a-goal-for-every-component`

`live`. A Component exists by a design choice, so a goal anchored in one names a part the goal
standard's skeleton test removes, and a redesign of the split moved goals only the owner may
change. Of this repository's 33 goals of a Component, 22 held a sentence naming a goal they
refined, which `git grep -c 'It refines' cb8d5a22 -- ':(glob)crates/*/docs/goals.md' ':(glob)tools/*/docs/goals.md'` counts per goals
home. In thaum, the checker's first user, 8 of 12 Components stated no goal, counted on its main
branch at its commit e98e296. It is kept because a doubt remains that a Component with no goal of
its own gives its design enough to be judged against.

### The review of the whole goal set as a fourth axis of the project audit, with a saved workflow of its own `##goal-set-review-as-an-audit-axis`

`live`. The owner rules on every goal before it merges, so the audit's split between repairs that
merge on the session's word and items put to the owner has nothing to split, and an activity is its
methodology, goal-setting's for goals. Its machinery is sized for hundreds of entries, while the
owner reported, unsure, that a project's root goals stay in the tens and that one agent reads at
least 100 goals. It stays the design to reach for if a goal set grows past what one agent reads.

### The owner's ruling owed on every finding of a retrospective intake `##owner-rules-each-intake-finding`

`live`. Refuted by measurement: at this repository's intakes, about 6 rulings in 7 approved the
session's default, by the count and the command `design@agent-skills@intake-outcome-authority`
holds.

### Every set of repairs that adds instructions held for the owner's word on its growth, an intake's and a review's included `##growth-held-in-every-activity`

`live`. A piece of work's findings are bounded by real use or by the texts it touches, where an
audit's lenses read the whole corpus. It is kept here because a doubt remains that the bound holds
without the hold, which `tripwire@agent-skills@intake-repairs-interact-unheld` watches; this design
is the candidate if it fires.

### A Rust project that runs the checker from a local install and builds its own gates `##rust-project-on-a-local-install`

`live`. The setup skill offered a Rust project that is one package with no workspace the choice of
installing the binary into a directory of its own, and building its
own gates command, so that its build gained no workspace. Such a project has no `cargo x`, so a
command of the installed text, such as the hand mutation `cargo x mutate`, has no name there, and
its gates run outside the published gates library the setup skill recommends. The cost it avoided is a workspace in a
one-package project, which `design@agent-skills@maintenance-crate-ask` accepts.

### The design skill's record search run right after the first challenge `##search-after-the-first-challenge`

`live`. The search ran at loop step 1 once the first shapes were drafted and challenged, before the
first round, so its grades were taken against those shapes alone. In the discussion that designed
the development skill and the component skill, the scope shifted and widened at least twice before the
search, on the owner's report, so a search at the first challenge would have graded the record
against shapes the discussion later replaced, and needed one search more for each new subject. A
doubt remains that a search held until the scope settles leaves the owner reading proposals that
the record would have changed, a cost to the owner's attention.

### A record search run before the design challenge and again after it `##search-before-and-after-the-challenge`

`live`. It would grade the record against the question first and against the drafted shapes after,
which doubles the cost of the search: at the grounding of the spec "The primer defines the terms it
uses, and sends a session about to change code to the record of that code", one search took 10
agents and about 1.07M subagent tokens, summed from the agents' completion reports.

### A Component as a module directory inside a crate, where a crate of its own would force a publication or a dependency cycle `##module-directory-component`

`live`. A cycle that Cargo would refuse between a part and the rest of its crate marks a split the
signals against a split call probably cut in the wrong place, so this ground admitted as a module a split the
same skill advised against. A publication of a part the project would not publish alone is the cost
`design@agent-skills@split-cost-by-publication` weighs as low. Admitting the shape gave every
Component that holds Rust code two shapes to weigh in a split and to search for, and no Component of
this repository, of thaum or of rootpoint had the module shape: every Component their manifests
declare holds a Cargo.toml of its own, read in each project's knowledge-architect.toml beside its
directories. A split whose crate count the owner judges excessive under the remaining shape argues
it again.

### A stop on no blocking finding over all the wording of a goal review `##goal-review-stop-over-all-wording`

`live`. Each round's repairs write new wording, in which the next round finds defects at least as
readily as in old text, by the measurement `design@agent-skills@convergence-count-scope` records.

### A stop of the review of the whole goal set when its count of blocking and asking findings falls to a fifth of the first round's `##goal-review-stop-at-a-fifth`

`live`. In this repository's review of the whole goal set after the standard's revision, the count
of `blocks` and `asks` findings went from 136 over all wording at round 1 to 6 over old wording at
round 2, under the fifth, 27, while three `blocks` findings stood on old wording; a fifth of the first
round's count depends on the state of the set the review starts from, and so bounds nothing that
stays. The stop counts `blocks` findings on old wording instead.

### Every "every", "no", "all" and "not in scope" of a goal naming the set it ranges over, wherever it stands `##goal-universal-names-its-set`

`live`. Asking a goal's every universal to name its set added a scope at each repair, so the goals
narrowed round after round to the shape that admits the owner's intent and nothing more, on the
owner's report. It is kept because a doubt remains that a goal read for ambiguity alone can be too
wide to constrain the work toward it.

### Grades of how closely an entry bears, `bears` or `may-bear`, whose entries the session reads whole `##relevance-grades-read-by-the-session`

`live`. The entries the grades owed a whole reading grew past what one session holds: at the intake
of forty retrospective files of 2026-11-07, `bears.md` held 333 entries in 133,010 words and
`may-bear.md` 249 in 78,434, by `wc -w`, and every design audit of a slice of this repository from
2026-11-02 to 2026-11-07 graded more than one session's context holds, six of the seven splitting the
files among fresh readers, as the analyses of the commit "[intake] The analyses of forty received
retrospective files, three outcomes for the owner" record. A whole reading of every graded entry
changed few proposals for what it read: the search that grounded the discussion of the reading on
touch, over this repository, graded 202 entries `bears` or `may-bear`, 576 KB of `show` output read
in 12 reads, of which about 30 changed a proposal, 6 of them `may-bear`; the reading on touch, a
`may-bear` entry read whole only where a proposal touches it, would have read about 10 of the 137
entries graded `may-bear` alone, those 6 included, by the session's own judgement, as the message of
the commit "[harvest] The graded entries' assembly, `klarch id`, the narrower grounding and the
retrospective's new question recorded" states. The reading on touch still owed every `bears` entry
whole, which the intake of forty files above shows past one session. At an intake, a batch's search
returns the union of its files' neighbourhoods: one intake of nine files returned 169 distinct
entries, about 400 KB of `show` output, and its session read whole about 35, those its proposals
rested on; a later intake of 24 files did the same. The entries the reading left unread did bear:
at the two plan reviews of the goal standard's spec, the design-conformance reviewer found three,
then six, entries the grounding's reading on touch had left unread that the work bore on; and at the
audit of the slice that moved `git` out, which judged entries from their grade lines, the
design-conformance review at the merge read 266 of them whole and found five items among them. The
issues that recorded both left with the harvest of this design's successor;
`git log --diff-filter=D --name-only -- crates/agent-skills/docs/open-issues/` lists them.

### A slice's design audit seeded with every decision its milestone document lists `##slice-audit-seeded-by-the-milestone`

`live`. An entry citing a seed is never set aside, so every entry citing a decision another slice
built took a line it did not need: a slice of thaum, on 2026-11-02, graded about 110 of its 125
`may-bear` entries so for citing a seed with no element of the work meeting them, as the analyses of
the commit "[intake] The analyses of forty received retrospective files, three outcomes for the
owner" record; and the last slice of this repository's development milestone, on the same day, took
51 seeds, one searcher grading 11 entries `may-bear` only because each was a seed or cited one, as
the issue on that seeding recorded until it was deleted;
`git log --diff-filter=D --name-only -- crates/agent-skills/docs/open-issues/` lists it.

### A work statement written for the record search, apart from the document that carries the deliberation `##work-statement-written-for-the-search`

`live`. It is a second copy of the design, which `primer@where-knowledge-goes` refuses, and it
compresses the design it copies: in the first search of the discussion that made the draft the
search's work, its work statement said one goal searcher where the discussion meant a count the
bound decides, and three verdicts turned on that wording, as that discussion's spec records; once the
spec has left, `git log --diff-filter=D --name-only -- docs/plans/` finds it. That search was real use, per `design@agent-skills@synthetic-evidence-not-built`.

### The extracted transcript of the design discussion as the record search's work `##search-work-carries-the-deliberation`

`live`. It would give each searcher the reading the main session holds. The transcript of the
discussion that weighed it, extracted with `klarch transcript show`, held about 19,000 words of the
owner's and the session's lines, which beside 40,000 words of entries predicted a searcher's peak
above the 250,000 tokens of `design@query@worklist-bound-is-40000-words`, by the token fit of that
discussion's own searchers, or more agents at a lower bound; and a raw transcript holds positions
the discussion later dropped, which a searcher would have to tell apart. The draft of
`design@agent-skills@search-reads-the-draft` over the transcript as the search's work: the owner
ranked the transcript's cost above the reading it would give each searcher, judging the cost
somewhat too high and doubting that the reading is worth it, which no goal ranks.

### The work divided by a judgement between the session and the agents it dispatches, so that the main session's context stays for the design `##work-divided-by-judgement`

`live`. The main session judges, by how pieces of the work relate, which pieces it carries and which
it hands to agents, so that its context stays for the design, the decisions and the exchange with
the owner: that context holds the exchange with the owner, which no brief rebuilds, while an
agent's is rebuilt by dispatching it again. Its evidence of real use was the owner's report that the
main session nearly never dispatched where the owner believed it useful, on which the rival of no
text, `primer@room-to-judge` alone, lost. The goal it served was abandoned on the owner's word,
with no goal in its place. The owner then reported that unexpected and unintended behaviours were
seen under it, that a slice carried by its session went faster, and that, the owner thinks, a good
part of the time and tokens lost under the division went to briefs likely close to the work, in an
agent's second grounding, and in the verification a returned conclusion owes; work that needs the
design needs it in the context of whoever carries it. Kept because a doubt remains: a session that
carries its work grows its context, and each later turn costs more.
https://platform.claude.com/docs/en/build-with-claude/working-with-messages says "The Messages API
is stateless, which means that you always send the full conversational history to the API.", so each
request carries, and is billed for, the whole conversation, cached or not;
https://platform.claude.com/docs/en/build-with-claude/prompt-caching prices a cache read at "10
percent of base input token price", with per-model exceptions. A fresh agent first reloads about
36,000 tokens of instructions, per `rejected@query@one-search-agent-per-anchor`. Where long sessions
lose the design to compaction, this division is where a later design starts.

### "A check is not checked again", a ceiling on the verification of a returned conclusion `##a-check-is-not-checked-again`

`live`. As a ceiling, it contradicts every chain of verification a skill builds on purpose: the
record search of the discussion that weighed it, 18 agents, graded seven heads as in conflict with
it, among them the audit's verifiers followed by the session's own verification, the check step
before the session reads a repair proposal, and the design-conformance reviewer reading verdicts
the session already acted on; it would also bring back `rejected@agent-skills@repair-check-left-to-session`
and `rejected@agent-skills@repair-defects-left-to-next-pass`. Scoping it to dispatches no skill
names needed an exemption for each chain. A minimum, one independent verification, ends an
open-ended chain without forbidding any of them.

### The deliberation kept inside the plan document the record search reads `##deliberation-in-the-searched-document`

`live`. It kept a plan document whole in one file. It lost to a measurement over the plan documents
this repository deleted: the Threads, the Arguments and the copy of the search's outcomes made
about 80% of the bytes of the `goals-at-the-root` milestone's README in the parent of d687aa43,
which deleted it, each section's share re-taken by the command that
`design@agent-skills@discussion-record-apart` gives; and a slice audit of that milestone took 44
search agents where the slice's spec alone needed about 15, seven of its first 27 reports saying the
agent could not read the document whole, figures counted in the issue entry that 1beacf9d closed.

### The owner's words verbatim in a plan document's items `##owner-words-verbatim-in-plan-items`

`live`. It kept the rulings as the owner made them where the items are read. It lost on the
owner's report that, out of the context they answered, the words have little value, once the
committed transcripts hold the words of the design discussions in context; and on the intake of forty received retrospective files,
thirteen of whose 23 workflow files report at least 24 slips against the attribution rules, five of
them, in three files, a quotation, the kind that bears on whether the two regimes, verbatim in plan documents
and attributed elsewhere, confuse sessions. It is kept here because a doubt remains that
attribution in the items keeps the scope and the hedges a quotation showed: this is the candidate
if a misstated ruling of the owner reaches the main branch or changes what was built.

### A record search's whole output committed beside its plan document `##search-output-committed-whole`

`live`. It kept every searcher's reason beside the plan document. Measured with `wc -c` over the
output of the search that grounded the discussion of plan documents as directories, in that
session's scratch space, the whole output held 8,193,395 bytes, the verdict files 1,922,848 of them,
holding 617 copied entry blocks for 301 entries, `shown.md` 2,051,313 and the 19 reports 413,365,
where the generated lines held 22,581; and a report's quotations go stale as the record changes,
where the outcome a plan document records carries every reason that changed something.

### A threshold of lines as the criterion of a module split `##module-split-at-a-size-threshold`

`live`. A count of lines says nothing of what a review of the module reads against. The one project
of the owner's that splits a module at a threshold of lines added the number with no measurement and
no argument, and its record holds a module that one item keeps above the threshold, which no move
can divide: the survey is `path@agent-skills@docs/grounding/module-split.md`.

### A cross-check stage of the record search's workflow that refutes the verdicts before the session reads them `##verdicts-verified-in-the-workflow`

`live`. A fixed step of the workflow, one agent per subject trying to refute each verdict, would
make the independent verification of the verdicts, and the session would act on the survivors
without checking them again. An output verified by a session other than its author is no property
on which an instruction fixes a dispatch, since every conclusion acted on is one. Run once, as real
use, in the search of the discussion that designed the workflow, the cross-checkers refuted 16 of
the 430 verdicts they read, counted as the lines marked `refuted` in their twelve files, as the
spec of that work records after the commit "[review] The plan review's repairs of the record search
workflow's spec: a step 0 that conforms its heads, the workflow's result and outputs specified, and
Q2 and D2 awaiting the owner"; the three
that changed the design lay in the searchers' own reasons, which a verdict file keeps, and the
session still reads every light line to keep the work within it.

### The alias `x` running the maintenance crate in the dev profile `##maintenance-crate-in-the-dev-profile`

`live`. It builds the maintenance crate faster after an edit, under the profile its tests use, with
debug assertions. Refuted by a run on GitHub's Windows runner: where the builds of the maintenance crate
by `cargo run` and by `cargo test --workspace` differ, as here, the gate `test` replaces the program that
runs the gates, and Windows refuses, "failed to remove file", "Access is denied. (os error 5)". On Linux
the replacement passes with no sign. The workflow of the run is in the message of the commit that
`design@agent-skills@release-maintenance-build` names.

### A cargo profile of its own for the maintenance crate `##maintenance-crate-in-a-profile-of-its-own`

`live`. It would keep a project's slow release settings out of that crate. It builds the maintenance crate's
dependencies once more than
`design@agent-skills@release-maintenance-build`, under which the alias `klarch` and the gates `check` and
`commits` build that crate in release already, in every project of that shape.

### A target directory of its own for the maintenance crate `##maintenance-crate-in-a-target-directory-of-its-own`

`live`. Cargo reads the path that `--target-dir` gives from the working directory, so an alias run from a
subdirectory builds elsewhere.

### A standing question that watches the primer's delivery `##primer-delivery-watched-by-a-question`

`live`. The retrospective asked whether the session or one of its subagents acted as if a rule of
the primer were absent, to watch the primer's delivery by an import line. Counted on 2026-11-30 over
the 92 workflow files of the owner's received retrospectives, archived and pending, 87 files answer
it, 86 of them open their answer with at least one lapse, and none reports the primer missing from a
context; the command that takes the count again is in the message of the commit "[agent-skills] The harvest of the spec on slips: the slip rule's head, two heads of absence, the tally's head, their rejected designs and two tripwires". Its
earlier wording, whether the primer reached the session and its subagents, lost because a session
sees a subagent's brief and its report, not its context, unless it reads the subagent's transcript,
which `klarch transcript show --subagents` prints: four received retrospectives answered that it
could not be observed, or was assumed, as the issue closed in commit 0a3c1a6 lists, read with
`git show 0a3c1a6^:crates/agent-skills/docs/open-issues/the-primer-question-cannot-be-answered-for-subagents.md`.
Asking what the session observed of the behaviour, over making the delivery observable by naming
the primer's path in the review skill's brief, which changes every brief, which no goal ranks: the
owner's ranking.

### A caught slip kept as a finding where the session names its cause in the text `##caught-slip-kept-as-finding-by-its-cause`

`live`. A slip caught before the merge stayed a finding where the session named its cause in the
text, an instruction read at one moment and needed at another. That cause admits nearly every lapse
of a rule of the primer, since the primer is read at the start of every session: the claim check of
a commit message, the largest family, was reported in twenty-one of the 23 workflow files of one
intake, as
`issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
counts, so the volume of findings each intake reads would fall by almost nothing.

### Caught slips named nowhere `##caught-slips-left-uncounted`

`live`. A slip caught before the merge was no finding, and the retrospective named it nowhere. It
lost on `goal@the-workflow-improves-through-real-use` as worded: a caught slip that recurs at one
instruction, the evidence on which the lapse rule moves where the instruction is delivered, would no
longer reach this repository, nor a project's own intake for its own instructions. Kept on a doubt:
should the answer on caught slips and its tallies bring no recurrence an intake acts on, this is the
candidate.

### A record search that reads the whole record, every search unit, whatever the work `##whole-record-search`

`live`. It gave no cluster, remainder or goals file a lighter reading because the work seemed not to
touch it. The owner reported the whole record the safer reading, and that the bearing is found only
from the search's results; a choice by the work needs the judgement the work list removes, and
rests on every pointer being a reference, which
`issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check` shows it is not. It cost
the same whatever the work: over the 45 searches the size measurement reports of the 49 searches this repository ran from 2026-11-10 to 2026-12-02 under the current verdict set, which sets three aside as abnormal and names no fourth, 1,127 entries and about 298,000 words on average, and 26
agents in one search of 2026-12, against 12 to 17% of the words for a selection by seeds, measured
by the scripts the message of the commit "[agent-skills, query, model, check, testing, knowledge-architect, plans] The harvest of the scoped record search: the selection, the seed review, the principles and the `**Relies on:**` list recorded" holds. It still missed: five standing
entries recorded days before the searches that missed them, and a head graded `unrelated` that then
decided a question of the work. It is kept here because a doubt remains: the selection misses
direction changes a title does not show, which the label "left out by the search" counts, and this
is the candidate should those labels recur.

### The left-out list of a record search committed as a file `##left-out-list-committed`

`live`. The lines a plan document or a commit message keeps cannot give the list, since a pull-in
graded `unrelated` has no line and the planned files are in no lines file, so a committed list would
be a file of its own beside the generated lines, a second record of one search in a plan document's
directory, whose layout admits the generated lines alone, against
`design@agent-skills@search-record-kept-per-occasion`; and it would go stale as the record changes,
while the snapshot of `klarch worklist --out` holds the selection as the search read it. It would
change a plan document's layout, a format every project's checker reads.

### Bounded work classed by three conditions: no recorded decision reversed, no decision that earns a head, no second defensible shape `##bounded-by-three-conditions`

`live`. The number of decisions does not measure the scope of a change. A count over the commit
messages of two main branches, taken on 2026-10-29, found two commits of rootpoint, 8bdeced and
d20eac7, whose messages say the proposal was "put to the owner as bounded work", and none in this
repository, by `git log main --oneline -i --grep='as bounded work'` in each; in the same state, 60
commits here and 7 in rootpoint named the in-change path, by
`git log main --oneline -i --grep='in-change path'`. A zero does not tell "bounded work never
occurred" from "a session built bounded work without loading the design skill": the cloud sessions
of this repository's pull requests 24 and 25 built the owner's requests without loading it, as
`design@agent-skills@settled-means-recorded` records.

Later uses were read at intakes. The branch that moved three value checks into the command-line
declaration handled one issue "as bounded work", per its workflow file; its commit names no
classification, and the file does not say whether the owner accepted it. The branch on the cleanup
of what the tests leave in the temporary directory was classed bounded, and its review before the
merge found three decisions that earned heads, per W1 of the retrospective file
`2026-11-25-knowledge-architect-tmp-cleanup-klarch-workflow`: of the three bounded uses that file
counts, the rootpoint branch, the value checks and that branch, two were classed on a false second
condition, each found only at the review before the merge. The owner reported that everything that
went wrong in that session, related to following the workflow, arose from the choice of the bounded
path, that the path may have intrinsic defects, and that a reviewed spec before the work would have
caught most of those issues. The branch that let the intake's items be divided among agents was
classed bounded, and its reviewers found no head owed and none contradicted, per W3 of the
retrospective file `2026-11-25-knowledge-architect-intake-items-divided-klarch-workflow`.

### A short path chosen by whether the work began before the discussion opened `##in-change-path-by-timing`

`live`. Timing does not measure the scope of a change, and sessions misread which course applied.
In this repository, the discussion that made a plan document keep one transcript per discussion
opened with no change under way and took the in-change path to the implementation, though work
nobody had started owed the full path; and the discussion that settled the dev profile's opt-level
and how CI runs built the first on the in-change path, on the branch `deps-at-opt-level-1`, pull
request 96, before its second record search found both owed the full path. The owner reported a
session taking the in-change path for an issue whose fix needed a full-path discussion, its
examples, "an issue fix or a review repair already under way", read as kinds of work, and that
whether an issue is being solved is close to uncorrelated with the path; the owner also reported
having seen the in-change path chosen wrongly before, with dates and branches not established.

### Giving a design thread's slug to the entry of one of its decisions `##thread-slug-is-entry-id`

`live`. A thread's slug is minted when the thread opens, before its decided shape is known, and it
names a shape that can carry several decisions, so it names more than any one of them. Given to
one decision's entry, it pulls the writer toward one head for the whole shape, against the test of
one decision per head, or toward a slug broader than the decision its head takes. The review of the
plan document of the milestone of the consumer interface found both, before that plan's repair: a
head planned under the slug of a thread that carried three decisions, and the slug of a thread
given to a head that lists this repository's crates, a decision the slug does not name. The owner
reported having seen, in the reviews of other work on the same day, several findings of bundled
decisions in new heads and of misleading slugs; that this rule caused them is not traced.

### Semver for every public item, with documented exceptions `##semver-for-every-public-item`

`live`. Rust's shape, read in `path@agent-skills@docs/grounding/rust-compatibility-policy.md`: every
public item under semver, with the classes of breaking change a minor release may still make
declared in its RFCs. Not kept for a target project: a promise on items no goal needs costs
compatibility shims, deprecated aliases and changelog entries for code no intended consumer uses,
which the owner reported agents still keep in sessions in target projects, the workflow reducing
most of this behaviour but not all of it, and design heads: the owner reported thinking that, in
projects following the workflow, various interfaces gain design heads that might not be warranted;
in a project split into many crates, a refactor would make every public item it touches a promise to
keep; and Rust's exceptions are classes of change, never a class of items left outside the promise.
It is kept here because a doubt remains that the design kept serves
`goal@every-target-project-can-adopt-it`: a target project whose real consumers rely on items its
goals do not name, as one that serves many different users does, would see those items change with
no entry in a changelog.

### A check of the consumer scope in the review of the whole goal set `##consumer-scope-check-in-whole-set-goal-review`

`live`. A finding of the goal reviewer's whole-set mode on a goal set that does not say whom the
project serves, with what service and under which conditions, triggered at the pin move by a
Migration entry naming the whole-set review. Not kept: no session has been seen to argue a consumer
interface from a goal set too thin to support it, and the Migration entry would have every adopting
project review its whole goal set for one question. It is kept here because a doubt remains that
the design kept serves `goal@agents-work-without-drift`: writing a consumer interface head may not
read the goals closely enough, and a head argued on too thin a goal set, found after the work that
wrote it passed its review, would bring this design back.

### The documentation lints asked of the crates the heads record in the consumer interface alone `##documentation-lints-on-the-recorded-crates-alone`

`live`. A lint reports an undocumented item in the crate that defines it, never in a crate that
re-exports it, so an item of an internal crate that a crate of the consumer interface re-exports
would be left to no lint while the code-claims reviewer leaves its documentation's existence to the
lints. The measurement, with the workspace that re-takes it, is in
`design@agent-skills@documentation-lints-asked-where-the-review-relies`.

### The documentation lints asked of every crate a target project publishes `##documentation-lints-asked-of-every-published-crate`

`live`. A crate a target project publishes warned on the three lints, its clippy gate turning them
into failures, since the code-claims axis does not judge whether an item is documented and the
review relied on the lints for every public item it reads. Not kept: the question on what a
documentation leaves out reads the consumer interface alone, per
`design@agent-skills@documentation-completeness-read-on-the-consumer-interface-alone`, so outside the
crates of the consumer interface and the crates that define what they re-export, no instruction of
the installed text and no tool relies on whether an item is documented, since reading a doc
comment for truth asks nothing of an item that has none, and
`principle@ask-by-reliance` admits no ask that nothing relies on.

### The slice's spec alone as the work of the slice's design audit `##slice-spec-alone-as-audit-work`

`live`. It would halve the work every agent of the audit's search reads. Not kept: the design and the
criteria that cross slices live in the milestone's README, and cannot live in a slice's spec, which
is frozen once its slice lands, without a second home that drifts. It is kept here because a doubt
remains that the kept design keeps the audit's work small:
`issue@agent-skills@a-slice-audit-s-work-may-stay-above-half-the-worklist-bound`.

### A session that enters its feature worktree with the harness's `EnterWorktree` `##session-enters-by-enter-worktree`

`live`. A session would enter its feature worktree with `EnterWorktree` and its `path` argument, and
leave it with `ExitWorktree`. Not kept: measured with Claude Code 2.1.337, as
`path@agent-skills@docs/grounding/claude-code-worktrees.md` records, the tool isolates the session
and every subagent it dispatches to the worktree, so a reviewer is refused a `cd` into its slot, a
command naming it, or the write of its report by its file tool, as four reviewers were; the session
keeps the main checkout's skills and agents, as after a `cd`; the owner reported that the
`CLAUDE.md` it loads is the main checkout's, where the harness's documentation says the tool moves
the project configuration, and that the session already writes in the worktree; and it asks the owner's
approval at each entry outside the harness's own directory.

### The commands of `klarch worklist` run by agents of the record search's saved workflow `##worklist-commands-run-by-workflow-agents`

`live`. Each agent that runs one command starts from a context of its own, which it reads uncached,
to run a command whose output the session reads either way. Over the 38 runs of the record search's
saved workflow in this repository from 2026-12-04 to 2026-12-10, the agents that ran `--titles`,
`--out` and `--verify` cost about a fifteenth of each search's cost, counted in input-token
equivalents, each reading about 70,000 tokens uncached over its run; the
script that measures it is in the message of the commit "[agent-skills, query, cli] The record search is run by the session, with one seed reviewer and a workflow of one step".

### The title listing cut by search unit, one seed reviewer per part `##title-listing-cut-by-search-unit`

`live`. Each seed reviewer reads the work whole for its one judgement, so a listing cut into parts
sends the same work to each reviewer of a search, up to 17 in one search, and the seed review cost
about an eighth of each search's cost, in input-token equivalents, over the 38 runs of the record
search's saved workflow of 2026-12-04 to 2026-12-10. One
reviewer that read one whole listing peaked under 250,000 tokens of context in every search where
the listing was one file; the script that measures both is in the message of the commit "[agent-skills, query, cli] The record search is run by the session, with one seed reviewer and a workflow of one step".

### The entries the seed reviewer names read as seeds, with every entry that cites them or that they cite `##reviewer-additions-as-seeds`

`live`. Over 29 design searches of this repository, the neighbours of the reviewer's seeds added
1,569 entries and about 27% of the words read, for 11 of the 346 act verdicts; over 7 design
audits, about 35% of the words for 5 of 142. Of the 16 acts, six were real corrections and none
critical, in the session's reading of each: the session ranked their rework below the reading of
every neighbour, which no goal ranks.
The counts and the script are in the message of the commit "[agent-skills, query, cli] The record search is run by the session, with one seed reviewer and a workflow of one step".

### A plan document landed with its work or on a branch of its own, chosen per case `##plan-landed-with-its-work-or-alone`

`live`. The owner reported that sessions usually read the choice three ways: they built the work on the
spec's branch; they merged the spec alone after a second full review on top of its plan review; or
they merged it alone with the plan review read as the review before the merge. As far as the owner
recalled, sessions read it for a milestone document too, taking the second or the third. The second runs a
whole review that adds no axis the plan's review had not run. The choice also asked the session to
tell, before choosing, whether the work's first commit changes what the per-commit gate checks.

### The partition step run when the record of a design discussion's deliberation is written, on the bounded path at the commit `##partition-run-when-the-record-is-written`

`live`. On the bounded path the heads are written before the commit that completes the record, so
the writer of each head has no groups to apply when it writes.

### A text that judges a premortem's cause hosting the first fragment of the tripwire standard alone `##a-text-that-judges-a-cause-hosts-the-admission-alone`

`live`. Judging a cause applies the second fragment's rules on a doubt, which keeps a cause with a
short horizon, and on a slip, which is no firing; a text holding the four conditions alone leaves
the session to judge without them.

### The adversarial reviewer not told the operating conditions, the dispatcher alone sorting its failures `##reviewer-not-told-the-operating-conditions`

`live`. A reviewer that does not know the writer's operating conditions reports, as findings,
failures the writer's criteria exclude, and the next round raises them again, since the writer's
instructions give them no repair. A doubt remains on the design kept: a reviewer told the operating
conditions may stop attacking outside them, the one place a head drawn too narrowly shows.
