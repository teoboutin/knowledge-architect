# Instructions review of the staged handbook changes

**I found one contradiction in reading order and two credible risks in how the instructions role is delivered. None makes a role unusable.** The move of techniques from the review method into the role is otherwise sound. I haven't observed any agent misreading these texts, so the consequences below are reasoned.

## Findings

### 1. The correctness role gives two answers on when to look at the author's tests
**Type:** contradiction demonstrated in the text; its effect on reviewers is a risk.

- **New opening:** `roles/correctness.md:7-12` says "Use the claims and checks you find to choose an investigation." It gives deriving failures before reading the tests as what to do "if the assignment calls for independent derivation".
- **Shared section, same brief:** "Preserve the value of your starting point" says to "derive cases from a requirement before looking at which cases the author tested", with no such condition. It also says "Follow the reading order for your role", which points back to the opening.

**Concrete case:** the review method's own example assignment is "Can a reader still open documents written before the upgrade?" It doesn't request derivation.
- One reviewer opens the author's tests first, as the role suggests.
- Another lists the old document forms first, as the shared section suggests.
- If the tests omit one old form, the first reviewer is more likely to inherit that omission.

**What changed:** the shared passage was already at `HEAD`. The old opening put choosing a failure before examining existing verification, so the two agreed. The new opening reverses that.

**Uncertainty:**
- The staged design supports derivation as a selective technique, so making it optional looks deliberate. The unconditional shared example is what conflicts with that.
- The "What looks convincing" table still prompts reviewers to look beyond the tests, which reduces the harm.

### 2. The role asks for the worker's "actual brief" without saying how to get it
**Type:** credible risk.

`roles/instructions.md:4-5` tells the reviewer to examine "the actual brief with its assignment and available tools". The obvious sources are incomplete:

| Source | What is missing |
| --- | --- |
| Published role file | Assignment, report contract and working conditions |
| `operation start` preview (`operation.rs:420-470`) | Everything `WorkerRequest::prompt()` adds (`agents/src/lib.rs:118`): the question protocol, the authority rules, disposable checkout and cleanup, and environment paths. The journal directions added in `drive.rs` are missing too. |

**Concrete case:** a reviewer asks whether a worker knows its edits will be discarded, or how to ask the main session a question.
- The preview mentions a disposable checkout but not the cleanup terms or the question protocol.
- A reviewer relying on it could report a false gap, or miss a real conflict with the omitted text.

**Who is affected:** here a reviewer can read the Rust source. A project that only consumes the handbook may not have it, and the plan intends this role for those projects.

**Partial routes:**
- A managed reviewer can inspect its own prompt.
- The journal stores past prompts, but the role mentions neither route.
- The plan already notes that the preview is incomplete, but that warning doesn't reach the reviewer.

### 3. A managed reviewer can mistake its own context for a contributor's entry point
**Type:** credible risk.

For contributor instructions, the role says to start "from the project entry point" without naming `AGENTS.md`. The worker's brief embeds a similar project introduction, and its prompt sends it to `AGENTS.md` only if that context is absent.

I compared the two. The embedded version lacks these `AGENTS.md` sections:
- "Before changing the project"
- "Before editing"
- "Essential responsibilities across activities"

**Concrete case:** the reviewer checks whether a contributor would know to read the design method before a documentation edit.
- The embedded catalogue still says "Use before any change".
- The explicit direction covering documentation edits and review repairs is absent.
- The reviewer could report a discovery gap that contributors don't have, or miss a conflict in the omitted sections.

**What would settle it:** one real managed assignment on a contributor-facing change, checking whether the worker opens `AGENTS.md`.

## Lower-priority observations

- **When to use the role:** `methods/review.md:122` says to use it when a change "could affect how someone discovers, understands or applies instructions". That covers almost any instruction edit. Read as a requirement, it conflicts with choosing assignments by risk and using one reader for a small fix. The surrounding text favours discretion, so I consider this minor ambiguity.
- **Size of the author method:** it grew from 29,942 to 30,774 bytes, past its own "around 30 KB" prompt to look for a split. My direct read returned it whole. This is a cue to check other readers' tools, not a defect.

## Challenges the work withstood

- **Moved techniques:** the passage-reading questions, competing readings, incompatible requirements, removal test and burden test all survive in the role. The review and author methods both link to it. The old workaround of pointing a worker at sections of the review method is no longer needed.
- **Authority:** the role doesn't let reviewed text command the reviewer. The shared section and worker prompt agree on this. Trying an instruction also stays within the prompt's limits on pushing, shared Git state and paid launches.
- **Assignment arriving with the role:** the prompt puts the role before the scope, so its reading order comes first. An assignment that explains the author's case can still spoil a first impression, and the shared section asks the reviewer to disclose that.
- **Findings without a remedy:** this agrees with the report contract, which asks for consequences and locations but no fix.
- **Knowledge role:** it still covers every affected design subject and makes the search for untouched consumers more concrete. "Misplaced commitments" is no longer named. The recording method it now cites covers placement, so I don't count that as a loss.
- **Correctness mutation advice:** it asks for wider test coverage before claiming a gap. The shared section still requires finding a safe place to experiment.

## Coverage and limits

- I read the instructions role in full as published, the author and review methods in full, and the changed parts of the correctness and knowledge roles. I checked the prompt assembly in source and compared against `HEAD`. I only skimmed part of the historical role study.
- I formed my first view before opening the plan and design record. However, your assignment named worker delivery as a concern, so I can't claim to have found that area unaided.
- **The index changed during the review.** `investigation-and-review.md` was newly staged, and the plan and the bundled `author.md` source also changed. I read the new design text, but not the later plan and `author.md` source edits. Recheck the findings if the generated files have changed since.
- I launched no worker and ran no gates, generation or preview. My account of the preview comes from its source.
- The managed command reads roles from a commit, so it can't use this staged role until it is committed, unless given explicit instructions.
