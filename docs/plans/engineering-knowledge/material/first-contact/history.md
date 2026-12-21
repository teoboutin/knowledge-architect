# What did the earlier primer give a newcomer that the current guidance does not?

Subject: `fd1a226df`, compared with `25a993f02` for the first-contact changes
and with `v0.12.0` for the earlier primer.

## Conclusion

The current introduction is a better first encounter with the project record than the
primer was. It explains why the record matters, how to read a citation, where to start
and what a passing check does not prove. Keep that direction.

Four needs the primer met have no adequate replacement. A competent newcomer is
unlikely to suspect the first two.

| # | Need | Severity | Confidence | When lost |
| --- | --- | --- | --- | --- |
| 1 | Create a feature worktree before the first edit | High | High on the loss, medium on frequency | Before this range |
| 2 | Search existing issues across components before diagnosing | Medium to high | High on the loss | Before this range |
| 3 | Know what binds, and which side holds when code and design differ | Medium | High on the textual gap, medium on effect | Before this range, retained by it |
| 4 | Treat existing practice as evidence rather than authority | Medium | High on the loss, medium on effect | Before this range. New sibling advice makes it more relevant |

One small defect comes from this range: a pointer to a table the range removed (finding 5).

Findings 1 to 4 were not introduced by these commits. They matter here because the
undertaking sets out to recover what the primer solved
(`docs/plans/engineering-knowledge/first-contact.md`, "What to recover from the primer").
That list names reading the record, working prose, the checker model, where knowledge
goes and coined terms. It omits the sections behind findings 1, 3 and 4.

## How the text changed

| Revision | What a session received |
| --- | --- |
| `v0.12.0` | `crates/agent-skills/content/PRIMER.md`, imported by the root CLAUDE.md |
| From `caf69475b` | `crates/methodology/src/guidance/session.txt`, a condensed version that kept most of these needs, though of the precedent rule only "an implementation accident confers no authority" |
| `34f0dd3dc` | The first handbook introduction, added beside session.txt, with investigation, discussion, verification, preservation and scrutiny as opening bullets |
| `5f883f650` | "Retire Work and seeded dispatch" removed session.txt. The handbook became the entry route, without the worktree step, the search for prior issues or "Goals bind" |
| `e4fadd213`, `ed4d02f30` | Explicit method triggers, then a separate class of essential responsibilities |
| `7277929f0` to `fd1a226df` | The current introduction |

The session.txt stage is useful evidence. Someone shortening the primer still judged these
instructions worth keeping two days before they disappeared. I found no recorded decision to
drop any of the four. The messages of `34f0dd3dc` and `5f883f650` mention none of them being
retired. The first says it keeps participation, verification, preservation and scrutiny visible.

## Findings

### 1. Nothing tells a session to create a feature worktree before editing

**What the primer solved.** `v0.12.0:crates/agent-skills/content/PRIMER.md:599-627` required
each session to work in its own feature worktree, and gave the command and the moment,
"Before its first edit". The reason is in
`v0.12.0:crates/agent-skills/docs/design/where-a-session-works.md:5`. The owner reported two to
five sessions started from one checkout as expected use. Sessions sharing a tree see each other's
uncommitted changes and commit on whichever branch another session checked out. That design chose
the primer deliberately, because every session needs the step and no later method delivers it.

`5f883f650^:crates/methodology/src/guidance/session.txt:39` still said "Keep main clean" and
"before editing run worktree feature BRANCH".

**What a reader gets now.**

- `AGENTS.md:9` says to use `cargo klarch` "from the active feature checkout". This presupposes one.
- `.knowledge-architect/guide.md:203` says to keep durable work in a feature worktree, inside a
  bullet about testing an earlier state of the project.
- `.knowledge-architect/guide.md:284` explains how to remove the finished worktree.
- No text in AGENTS.md, the guide, development.md or the handbook contains `worktree feature`.
  The machine-local file does not either. The command appears in `crates/cli/README.md:90` and in
  `cargo klarch worktree --help`.
- A project I initialised from this build had no mention of feature worktrees at all.

**Consequence.** A session started in the principal checkout can follow every instruction it was
given, edit there or run `git checkout -b`, and collide with another session. The current designs
still rely on the step. For example `crates/worktree-pool/docs/design/general.md:653-657` says a
session enters its worktree "per session guidance", which no longer exists.

**What argues against this.** A session launched inside a feature worktree, as this review was,
never meets the gap. An agent may infer the step from "active feature checkout". The owner also
wants much of the Git procedure removed (first-contact.md, "Which Git precautions still solve a
problem?"). That discussion concerns content loss and history edits. It does not mention the
isolation of concurrent sessions, so it does not settle this.

**Recommendation.** Put one short instruction at entry here, with its reason and the command:
before the first edit, continue in this task's feature checkout if it exists, otherwise create one
with `cargo klarch worktree feature <branch>` and work there. Leave the exit procedure in the
guide. Decide separately, with the owner, whether adopters should receive it by default. The old
design made it mandatory for them partly because the known adopters were the owner's own projects.

### 2. The search for a known problem lost its trigger and its command

**What the primer solved.** PRIMER.md:184-190 said, before diagnosing or reporting a problem,
to check `{{command}} issues`, because an entry often holds measurements, ruled-out causes and the
reason work was left undone. The issue-tracking skill at `v0.12.0`, lines 54-60, required listing
the issues of *every* anchor. session.txt:31 kept "Look for prior issues and decisions before
diagnosing."

**What a reader gets now.**

- `AGENTS.md:86` gives `register@<anchor>@issue`, which requires knowing the component first.
  A symptom often appears in a different component from its cause.
- `investigate.md:85` ends a long paragraph with "Check issues for known limits." It gives no
  occasion and no command.
- `cargo klarch issues` appears in the delivered handbook only in the setup reference
  (`setup.md:20`), in a passage about retired listings.
- `.knowledge-architect/guide.md:66` says "Before diagnosing anything as a problem, **run also**"
  and lists only retrospective reports. "Also" used to extend the primer's rule. The rule is gone.
  `development.md:5` sends Rust contributors to these "diagnostic listings".

**Consequence.** A contributor searches the component they suspect, finds nothing and repeats an
investigation, or reports a deliberate limit as a new defect. The register is large enough for this
to matter: `cargo klarch issues` listed 229 entries here. The capability exists and works.
`cargo klarch issues citation` returned matches in check, query and history in one call.

**What argues against this.** The new table does make issues visible as a kind of knowledge, and
investigation is required before any change. A diligent reader could discover the command through
`--help`. The missing part is a cue at the moment it saves work.

**Recommendation.** In investigate.md, beside the diagnosis advice, say to search issues across the
project before treating a symptom as new, and show `cargo klarch issues <words from the symptom>`.
Mention that titles are what it filters, so a miss proves little. Name the same command in the
issue row of AGENTS.md. Then repair or remove the "run also" bullet in the guide.

### 3. The entry page no longer says what binds

There are two related gaps.

**The essential responsibilities look like a complete list of two.** `AGENTS.md:110-118` defines an
essential responsibility, tells the reader to look for "an essential responsibilities section and
explicit requirements", then lists independent review and reporting. The governing design,
`design@methodology@configured-workflow`, names five shared requirements: investigate, involve
owners, preserve knowledge, verify and obtain scrutiny. The first handbook introduction
(`34f0dd3dc`) and session.txt:4 both stated all five at entry.

Investigation, design and recording are the three methods a newcomer must read. None has an
essential responsibilities section. In the handbook only author.md has one. Two careful readers
could therefore disagree on this question: is "Preserve current commitments until the owner changes
them" (`design.md`, first table) a duty, or a row of guidance? The review method treats
exactly this kind of disagreement as a finding. The page does require reading the methods and says
to decide what needs discussion, so investigation and participation are partly covered. Verification
and preservation have no equivalent statement at entry.

**The status of recorded knowledge is hard to recover.** PRIMER.md:13-29 ranked goals, principles
and decisions. PRIMER.md:95-123 said a design prevails over diverging code until one of them is
deliberately changed. The reason, in
`v0.12.0:crates/agent-skills/docs/design/owner-and-intent.md:72`, was that a session would
otherwise build on whichever side it met first and close the divergence silently in the code's
favour.

Current guidance says that a goal binds because the owner requires it (`record.md:37`), to expose a
discrepancy while establishing which side is wrong (`record.md:57`), and to look for what
distinguishes a defect from a stale explanation (`investigate.md:125`). That is a better method of
inquiry than the old rule. It omits what to assume *while the question is open*. "An
implementation accident confers no authority" (session.txt:26) has no successor.

**Consequence.** Passing tests and existing code are the most tangible evidence a session has. Without
a stated status for design, it can update the explanation to match an accidental behaviour and
report a consistent record.

**Recommendation.** List the shared responsibilities at entry in one line each, or say
explicitly that the two listed add to those in the methods. Add two sentences near
`investigate.md:125`: treat a recorded design as the intended behaviour until its reasons are shown
to fail, and do not change it merely to match the code. Do not restore the full ranking or the
routing rules. A decision should remain open to a better argument, as design.md now teaches.

### 4. Nothing warns that existing practice may be wrong

**What the primer solved.** PRIMER.md:203-217, "Precedent is not authority", said that existing
examples show what was done and that copying an entry copies its defects. The rationale at
`v0.12.0:crates/agent-skills/docs/design/project-configuration.md:273-281` records two things. The
owner reported that the verification rules prevented many difficulties across several projects.
Precedent was one of five directives that no other installed text stated.

There is direct evidence that this happens, and that the rule did not always prevent it:

- `2026-11-12-knowledge-architect-new-crate-placeholder.md`, P3: a session copied the opening of
  two grounding files into a new one and produced an incomplete hand-written list.
- `2026-11-02-thaum-count-ceilings-slice-klarch-workflow.md`, line 114: a reviewer
  recommended a form because older documents used it, although the instructions forbade it. The
  session followed the advice.

**What a reader gets now.** I found no equivalent in AGENTS.md or the handbook. `investigate.md:118`
advises looking at "comparable operations" when adding something, and line 40, added in this
range, suggests comparing siblings. The importer example does warn against assuming that two
siblings share a convention. That concerns domain facts rather than whether an established pattern
is one to follow.

**Consequence.** This repository is part-way through changing how it records design. Many older
entries keep the earlier shape. A newcomer who writes by imitation will extend the form being
retired, and the checker will often accept it.

**Recommendation.** Add a sentence where comparison is taught, in investigate.md or record.md: use a
neighbour to discover a constraint, then check the current guidance and the reason before
copying its form. This does not need space in AGENTS.md.

### 5. A development step points to a table this range removed

`.knowledge-architect/development.md:52-53` tells someone adding a crate to check "the Component
table in the project guide". `ad4bc1b6a` replaced that table with the generated
map in AGENTS.md. Point the step to the manifest description and that map. Low severity, high
confidence.

## What was relocated well or retired for good reason

| Earlier primer content | Current state | Judgement |
| --- | --- | --- |
| Checker model and reference syntax | A short introduction with two citation forms, then `show` and `anchors` | Better at first contact. Other forms, such as `principle@<id>` and `path@...`, appear in the guide unexplained, but `show` accepts them and inventories print them. |
| Where knowledge goes | A table keyed by the reader's question, plus the companion table in investigation | Better for finding knowledge. Asking when to revisit avoids retirement rules for goals. |
| Enclosing component's design | Project map, map lead-in and investigation | Preserved, with a clearer reason. |
| Record of code before a change | Required methods, reverse lookup and the opening story | Preserved and better explained. |
| Limits of a passing check | Introduction, with a counterexample | New and valuable. |
| Outside skills never replace installed ones | "Personal instructions and outside skills can fill gaps", with conflicts surfaced | Preserved. |
| Questions for the owner | Opening direction and the first table in design.md | Preserved in substance, delivered through a method that must be read. |
| "Room to judge" | Responsibility, guidance and capability | Deliberately reversed, with reasons in `design@knowledge@value-of-guidance`. |
| Labels, "Decided" and "Met outside the task" sections, record gate, no-restatement rule, skill list, plan shapes, tripwire and rejected homes | Removed or replaced by judgement | Obsolete procedure. The underlying duty to report choices survives. |
| Checking claims in a commit message | No direct equivalent | Weakened, and known. `issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit` reports frequent lapses *while the primer stated it*. Restoring it at entry is poorly supported. A cue at commit time is the better candidate. |
| Working prose | The prose reference | Later material. Already open in the plan. |
| Dispatch and verification of worker claims | Investigation, review and roles | Later material. Not examined in depth. |

## Strongest reasons to think the current text works

- The first lookup works as written. `show register@goal` lists goals with citations and locations.
  An empty project returns zero entries without an error, as the text says.
- The three required methods are named before the reader has to judge a change's size, repairs during
  review included. This closes a real hole in earlier versions.
- The importer story shows why an apparently redundant check can matter. The primer asserted this
  and gave no example.
- Long delivery is no guarantee. The issue registers show primer rules being missed even though
  every session received them. This is why I recommend a few sentences near the relevant action
  and no return to the primer.

That last point limits my own findings too. Absence of an instruction shows that a reader has to
infer it. It does not show how often they will fail.

## Scope and gaps

**Examined.** AGENTS.md at `25a993f02` and `fd1a226df`, with selected earlier revisions. The
introduction source, the guide, development.md, the investigate, design, record, implement, author
and review methods, and the setup, foundations, handbook and prose references (foundations and
handbook in part). The first-contact plan. The shared knowledge designs and the methodology designs
on delivery, investigation and participation, in part. The v0.12.0 primer in full, the first part of
its companion CLAUDE.md, and the design entries behind the rules discussed.

**Tried.** Goal, plan, assumption, issue, design, area and path lookups with the release binary
already in `target/`, dated 21 December 02:00. I did not rebuild it or confirm its commit. I
initialised one scratch adopter project without `--rust` and removed it afterwards.

**Not done.** No gates, tests or worker dispatch. No observation of a fresh agent using the page.
I did not audit the crate relocation or the Rust changes, and read the diff of assembly code only
far enough to see the page order. I read the plan before finishing, so its account of the primer was
available to me. `discussion.txt` in this directory was left unread to keep this reading independent.
If it records a decision about worktrees or precedent, it could change findings 1 and 4.
