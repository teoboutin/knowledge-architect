# First reading of the shipped methodology, as an adopter's session meets it

Examined at fd6543d22 (slot 3), 24 December 2026.

## The question

Read as a whole, in the order a session in an adopting project meets it, does the shipped methodology hold
together? What would I cut, merge or move, and what is best as it is?

## Answer

Yes, for its reasoning and for what it says about the tools. I found no contradiction between two essential
responsibilities, and every documented example and command I ran did what the text says, with one exception (finding 6).
Three things stand between the text and our goals.

1. The design method tells an agent to *develop* alternatives. It never says plainly to *show* them to the owner with
   their costs. The owner's second suspicion is right about the text. The first is half right.
2. The reading asked for before any change does not depend on its size. A typo costs as much as a feature's design.
3. Transcript review has three different triggers, and the one in the table is the broadest.

Each can be repaired by changing a passage. Paths below are relative to `.knowledge-architect/handbook/` in the trial,
unless they name AGENTS.md. Lines are those of the generated pages.

## How I worked

- `klarch init trial --docs-only --vcs git --name fieldlog --component crates/importer "..."` in this directory. The full
  Rust scaffold was refused here (finding 6), so I used `--docs-only`. From the sources I expect the Rust edition to differ
  in the command (`cargo klarch`) and the xtask component. I did not generate it to compare.
- I read in full AGENTS.md, the nine methods, all references, the general, transcript and investigator roles, and
  the part of each other role that is its own. The remaining 1,297 words are identical in the ten reviewer roles
  (same checksum). I compared three installed agent definitions with their role page. They differ only in header and links.
- AGENTS.md is quoted as first generated, before I added a goal and a register to the trial. See `git show ebe562d:AGENTS.md`
  in `trial/`.
- I formed these findings before opening issues or design records. Afterwards I read four methodology issues and
  most of `participation/` in the design record.
- "Observed" means that I ran it or that it is in the text. "Expected" means a prediction about agents. I read no sessions.

## What a session must read

Words are counted with `wc -w`. Tokens are estimated at 4 bytes each.

| Task | What it must read | Words | Tokens, about |
| --- | --- | --- | --- |
| A typo in a document | AGENTS.md, investigate, design, record | 20,951 | 33,000 |
| A one-line code fix, integrated | the above, implement, review, contribute | 30,911 | 48,000 |
| A medium feature with a plan | the above and plan | 34,956 | 55,000 |
| A design discussion, no code | AGENTS.md, investigate, design, record, review | 25,249 | 40,000 |

Goals, principles, assumptions, references and the project's own record come on top. So does each reviewer, who reads
AGENTS.md (3,089), a role (about 1,500 to 2,700) and the methods that govern what it judges.

For the feature and the discussion I find this defensible. The text is read once and shapes hours of work. For the
first two rows it is not.

The whole edition is 39,277 words of methods, 18,260 of references and 20,018 of roles.

## Findings, in order of consequence

### 1. Nothing tells the agent to put the alternatives and their costs before the owner. Holds the release

**Observed.** The word "alternative" is in design.md 17 times, and one section is called "Develop the
alternatives" (149). What it asks for is work the agent can do alone:

> Bring alternatives of your own when they could serve the purpose better. Compare them with each other and with
> leaving things as they are, using the same cases and criteria. (design.md:185-187)

Around it stand three cautions, and they are more concrete than the request:

- "There is no need to manufacture an objection." (198-199)
- "Avoid inventing competitors just to fill a list." (227-228)
- "A form listing alternatives can suggest that you already know all the choices." (545-546)

What a proposal to the owner should contain is spread over six places: 18-19, 189-196, 233-234, 449-458, 546-549 and 655.
The nearest to an instruction is "Explain what favours the strongest alternative and what would change your
recommendation" (233), at the end of a paragraph on reframing a problem.

- AGENTS.md:266-270 makes "explore alternatives" essential. The matching bullet in design.md:31-33 drops the word.
- design.md never says to tell the owner which goals or assumptions bear on a proposal. It asks once "how the project
  delivers the goal at stake" (52). The instruction to read goals, principles and assumptions is in investigate.md:92-104.
- prose.md is listed for "comparing alternatives". It has one table row on that (42).
- No reviewer checks it. The transcript role looks for "consequential actions the owner should have heard about or
  decided" (roles/transcript.md:32-34). A discussion in which the owner approved the only option shown would pass.

**Who is hurt.** The owner, in an ordinary discussion. The agent compared three ways, reports one with its reasons
and asks for agreement. It has followed the method. `goal@design-with-agents-as-counterparts` and
`goal@owner-participation-in-design` ask for more. Sure about the text. That it causes what the owner sees is expected.

**Against the suspicion.** The material is good and there is a lot of it. design.md:18-19, on showing what all the
alternatives take for granted, is the best sentence on the subject. The rounding dialogue (125-141) does show an
alternative with its cost, in one sentence.

**What I would do.** Gather it in one short section in place of 183-187 and 198-199, and drop the caution at 227.

> ### Show the owner what they are choosing between
>
> Before you ask for a choice that matters, explain how your proposal would work in a real use. Show the other serious
> ways you considered, with leaving things as they are among them, and what each would cost or lose. Say which goals
> and assumptions bear on the choice, and what would change your mind. If you found no other serious way, say so and
> say where you looked. An alternative nobody would choose only costs the owner attention.

"If you found none, say so" is what keeps an agent from manufacturing one. Add "Show the owner the serious alternatives and
what each costs" to the third essential responsibility. Give the transcript role one question: what did the owner get to
weigh before agreeing? About 60 words net.

### 2. Questioning the owner's words has a strong rule and little method. Holds the release, with finding 1

**Observed.** The rule is strong and arrives early: AGENTS.md:103-119, with its table of proposal, approval and ruling, and
266-270. That is evidence against the first suspicion. The technique is one paragraph:

> Separate the **intention** (what to accomplish), **preference** (what someone values independently) and **premise**
> (what they expect to be true). Ask what would still matter if the proposed solution were unnecessary. Check technical
> premises. (design.md:152-155)

- "Check technical premises" leaves out the others. An owner can also be wrong about who uses something or what
  the software does today.
- In the only dialogue (125-141) the *owner* discovers the flaw. The agent asks a good open question. No example shows an
  agent finding that something the owner said is not so, and saying it.
- The passages on the owner's words that are concrete teach finding and keeping them: design.md:71-77 and record.md:502-547.
  "If one covers your case, act on it and say so in your report" (73) does not ask whether the answer still holds. Our
  design record names that risk ("It gets old", in `design@methodology@autonomy-builds-on-recorded-answers`).

**Expected.** Agents will treat the owner's statements mainly as facts to file.

**What I would do.** Change the dialogue rather than add to it. Let the owner say that the small values are only noise, and
let the designer answer that they looked, and the laboratory's importer counts them. Write "Check their premises, technical
or not, before you build on them." At line 73 add "unless something suggests it no longer holds". About 20 words net.

### 3. A typo needs three methods, 17,900 words. Holds the release

**Observed.**

> Read the investigation, design and recording methods below before any change, including documentation edits and
> repairs during review. (AGENTS.md:164-166)

The same page says that correcting a typo "needs no reader" (286-287), and design.md:26-27 that "an ordinary correction can
need none" of the discussion. So the text knows small corrections, but not here. It is also unclear whether the sentence
is mandatory. It is an imperative outside the essential responsibilities, and AGENTS.md:90 says to look for those "and
explicit requirements".

**Who is hurt.** The owner, who pays about 27,000 tokens of methods for a one-word correction, against
`goal@lifetime-economy`. Or the agent learns to skip the sentence, which costs more when the change matters. Sure
about the cost. Which of the two happens is expected, and the readers of sessions can tell.

**What I would do.** Use the boundary that review already has. "Before any change beyond a trivial correction, such as a
typo, read ..." The essential responsibilities in AGENTS.md still apply to the typo. Ten words.

### 4. Three triggers for transcript review. Holds the release, small edit

**Observed.**

| Passage | When it is due |
| --- | --- |
| review.md:41, the table | "You settled something with the owner" |
| review.md:331-335 | You and the owner "weigh alternatives or settle what the project should do". Mandatory "even if the only result is an issue or a small fix" |
| design.md:34-36, essential | "As a design discussion with the owner concludes" |

Contribute and the essential responsibilities point to the table, so the broadest wording is what an agent checks at the
end. An owner who answers "keep the old name" has settled something. AGENTS.md:286 adds that opening an observation issue
"needs no reader", while review.md:333 requires one if a discussion led to the issue. The exemption that limits the rule is
at 343-345, for a question about a sample file.

**Expected.** Over-application: an agent of about 10,000 words of reading for a short answer. Fairly sure.

**What I would do.** In the table write "You and the owner weighed a design choice or settled what the project should do".
Let design.md point to it.

### 5. The plan method gives the cold reader work that review forbids. Later

plan.md:326-327 says that the cold reader "can also check the standing record and challenge a technical premise".
review.md:60-61 gives each specialist one role and says to "always use a separate agent" for a cold reading, and 233 that
it "needs the document alone". Remove the sentence in plan.md. The section it is in (305-336) repeats review.

### 6. The one statement about the tools that failed. Later

setup.md:73-75 says that `init` refuses an ignored directory "such as one for trials inside another project" and to
pass `--vcs git`. I did that here and it was refused, because a Cargo.toml exists in a directory above. Any trial inside a
Cargo project meets this, and the scratch directories of the pool each hold a Cargo.toml. setup.md:84 does say "outside
existing Cargo workspaces". An agent that follows setup.md:101 or handbook.md:289 to create an example project from its
scratch directory is stopped. Say that such a trial needs `--docs-only`, or a directory outside any Cargo project.

### 7. A new project's AGENTS.md says it has no goals and stops there. Later, one sentence

AGENTS.md:39 is "The project has recorded no goals yet." That is the first session of every adopter, and the moment to talk
to the owner about users and purposes. The "Next" lines of `init` do not mention goals either. The route is far down, in
setup.md:226-238. Add "Use [foundations] to discover them with the owner before the first choice that depends on them."

### 8. Words used before they are explained. Later

| Word | First met | Explained |
| --- | --- | --- |
| principal checkout | AGENTS.md:222, as an instruction | Nowhere. The last line of the page tells how to find it. |
| main session, worker | AGENTS.md:97, 119, 149 | Nowhere in AGENTS.md |
| slot, pool | investigate.md:552 | review.md:216-219, in part |
| `tag:implementation-gap` | record.md:20-22, as an essential responsibility | record.md:303 |
| Action, Backend, Event | design.md:497-499 | references/architecture.md:144-150 |
| consequential | AGENTS.md, 7 times | design.md:52-56 and 89-93, by its questions |

"Consequential" appears about 48 times in the methods and decides most obligations. The questions in design.md are a
good explanation. One clause in AGENTS.md would carry it to those who read only that page, such as reviewers.

### 9. What an agent cannot tell is mandatory. Later

- Implement and Plan have no list of essential responsibilities. We have an issue on it
  (`issue@methodology@two-methods-list-no-essential-responsibilities`). One sentence in each is enough: "The
  responsibilities in AGENTS.md apply. The rest is guidance."
- Saving a discussion: "Normally preserve" (record.md:699), then "save the exchange" (707, design.md:694), about 500 words of
  procedure and two commits. "Substantial" is not explained. I expect it to be over-applied. Say what it is for first.

## What I would cut, merge or move

Two different savings. Moving helps every reader of a method and costs a pointer. Our own advice is to look for a
split "around 30 KB" (author.md:278). Record has 39 KB, design 37, author and investigate 34.

### Delete or merge, about 1,900 words

| What | Words saved |
| --- | --- |
| review.md asks four times what deserves scrutiny: 82-115, 117-152, 428-451 and 453-474 (1,093 words). Keep one section with the best questions. | 740 |
| What to notice and pass on: investigate.md:397-436 (559) and design.md:270-343 (601), again in record.md:54-79. Keep the table of occasions in investigate, and the test of a changed solution in record. | 500 |
| plan.md:305-336, on examining a plan. Point to review. | 200 |
| design.md:328-343 repeats record.md:303-362 | 130 |
| author.md repeats a table and an example of prose.md word for word (498-533) | 160 |
| design.md:507-529, on splitting a module, overlaps the architecture reference | 170 |

### Move out of the three methods read before every change, about 3,100 words

| What | To | Words |
| --- | --- | --- |
| record.md:364-464, organising subjects. Keep the table of heading levels. | references/knowledge/organisation | 650 |
| record.md:705-755, saving a discussion | a reference, with a pointer where the discussion ends | 400 |
| record.md:131-158, custom collections | references/handbook, which has the other half | 270 |
| record.md:160-198, writing a finding | references/knowledge/grounding | 270 |
| investigate.md:302-361, sources outside the project | a new reference | 550 |
| investigate.md:494-598, delegation. Keep when to delegate and the launch. | the same or another reference | 350 |
| design.md:466-505, separating responsibilities | references/architecture, same terms and example | 300 |
| design.md:611-661, the premortem. Keep the question and one paragraph. | a reference | 330 |

With both, the three methods go from 17,862 to about 13,900 words. Separately, review.md:266-295 (296 words on finding leftover
processes) can shrink. A branch now in progress, `rm-pool-prune`, makes `worktree release` name them. And recovery.md:130-220 is about records from before 0.13 and could leave with the
migration.

I would do findings 1 to 4 before the release and none of the moves. A move needs its own review, since a passage can lose
its readers on the way (author.md:188-191 says so itself).

## What is best as it is

- **The opening of AGENTS.md** (3-27). The empty field explains in 150 words why any of this exists, and it returns
  in the later examples.
- **Proposal, approval, ruling** (AGENTS.md:108-119), and "Which questions does the work raise?" (review.md:27-51).
  Both can be applied at once and leave judgement open.
- **What did the owner tell you** (record.md:502-529). Six kinds of remark, an example of each and where it helps.
- **Nobody seems to use it** (design.md:593-609) and the implementation gap example (record.md:303-335).
- **Agreement and its limits** in design.md:379-405, with two implementers who read `--attempt 42` differently.
- **"What else could a repair change?"** (implement.md:237-265) and the byte order test (350-361).
- **The advice on asking without asserting** (review.md:237-241).
- **The cautions against filling forms**, such as "You owe no written answer for each row". They should survive. In
  finding 1 the fault is that the request beside them is weaker than they are.
- **The examples of record formats.** Design area, subject, gap, `relies-on`, grounding with applicability, issue, working
  document with a heading citation, goal and custom register with discovery were copied into the trial. `generate` and
  `check` passed at the first attempt, and `show` displayed what the text promises, including the applicability title.

## Commands I ran in the trial

`show` for goals, principles, work, a goal, a design subject, a path and both tags, `issues missing`, `anchors`, `partition design
--bodies`, `generate`, `check`, `commits HEAD`, `worktree feature`, `take` with two agents, `list` and `release`, `history
backups`, and `init --docs-only` in a clone whose default branch is `develop`. `worktree` refuses without a first commit, as
setup says. I compared the options of `transcript`, `mutate run`, `history`, `changelog`, `setup` and `prune` with their help only.

Two improvements seen on the way. record.md:714-716 sends the reader through likely sessions when the owner answered in a
dialog, while `transcript search --role owner-answer` finds such answers. And `init` in the clone set `base = "develop"`
with the local integration procedure and did not say that a project that merges on a host has to replace it.

## What I did not examine

- Sessions, so nothing here shows how often an agent does what I expect.
- The Rust scaffold as generated, the gates, a mutation run, `setup --handbook`, a rewrite with `history` and Codex.
- Tables and long lines as a harness shows them.
- An existing project with goals and a large record, where the reading grows.
- The word counts of the cuts are estimates. I drafted none of the merged sections.
- Most of the methodology's design record and issues. Some of these passages may have reasons written there. Read them
  before cutting.
