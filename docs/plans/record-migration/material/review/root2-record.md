# Record review of 8671f5ae1: how the code is divided, what users may rely on

Examined in slot 21 against HEAD~1. The owner's messages to the coordinating session were copied into my context.
No source file was changed and nothing was committed.

Questions: (1) knowledge lost, (2) false or overstated statements, (3) redirected citations,
(4) the five closed issues, (5) whether titles answer the eight questions of crates-today.md.

Verdict: the two pages are sound in the main and nearly every quotation is exact. Finding 1 is a demonstrated
falsehood that could lead to a harmful change. Findings 2 to 5 should be repaired before others rely on the text.

## Findings, by consequence

### 1. The rule for a closed stdout is false for `mutate` and `gates` (demonstrated)
Where: components.md, `output-nobody-reads`. The table says of output, for "we" in general: "Write through a function that
ends the run with code 2". The two exceptions in the old text are gone.
- `crates/mutate/src/print.rs` ignores a failed write on purpose: ending "between the mutation and the restore" would leave
  the target mutated. `crates/gates/src/process.rs:99-113` ignores it too, so that `gates | head` keeps its verdict.
- Tried: `klarch mutate run --file a.txt --replace hello --with bye --no-baseline -- false > /dev/full` exits 0 and restores
  the file. The same into `| true` also gives 0.
- Old text: `stderr-written-with-its-error-ignored` listed both contracts and gave the reason for `mutate`.
Consequence: someone aligning `mutate` with the page would make `klarch mutate ... | head` leave a mutated source file.
`mutate` is now a command of `klarch`, so the page appears to cover it. The local comment and the gates design still hold the reason.
Also unsaid: only stderr has a lint. `println!` passes clippy (crates-today.md section 5).

### 2. A condition nobody set is attributed to the owner (Model and Check)
Where: components.md, `model-crate`: "Whoever builds [an explorer] will learn whether the boundary helps. Until then the two
stay as they are, by the owner's choice of December 2026."
Source: c751a0e2 L10439, "yes I think that makes sense / The other splits are a bit more justified now I think, only model and check
remains doubtful to me I think." The proposal answered said to leave them apart "until your smoke tests are done", and the repeated
question only "leave the other crates as they are". Nobody tied it to an explorer.
Consequence: a contributor would think the question closed until a program exists that may never be built.

### 3. "A second reason to change is no ground" drops the owner's qualification
Where: components.md, `when-to-make-a-crate`.
Source: a47600b3 L15 continues: "The idea that a second reason to change is ground for splitting is not wrong though. Instead, I
think what should be weighed is whether to split in modules inside the same crate, or split in a new component/crate." The thread then
settled that on its own it argues for a module.
Consequence: the page loses the useful half, that such code may deserve a module, and quotes the owner for more than they said.

### 4. A citation now leads to the opposite of what it supported
Where: methodology, discovering-valuable-knowledge.md, `grounds-for-a-choice` (about line 151). The example says that "knowing that
callers can bypass command-line parsing explains why invalid inputs need attention beyond the parser", then cites
`a-value-alone-is-checked-while-parsing`. That subject now says we stopped judging them again, since we know of no such program.
Consequence: the example reads as current reasoning and its destination rejects the premise. Tell it as past, or drop the citation.

### 5. "Every path we promise" covers one of the promised libraries
Where: naming-and-packaging.md, `this-repository-s-consumer-interface`: `public_paths.rs` of `cli` "names every path we promise ...
A public item that is missing there is not promised." The table above it promises the libraries of `testing`, `gates` and `mutate`.
`testing` has its own list in crates/testing/tests/public_paths.rs. I found none for `gates` or `mutate`.
Consequence: read literally, `knowledge_architect_gates::run` is not promised. Limit the sentence to `knowledge-architect`, and say what
holds for the others.

### 6. Reasons of an agent are presented as the owner's
- `one-program-for-the-tools`: "These are the owner's reasons" opens a section whose second paragraph (the pin move, the refusals made
  in one place) came from an agent (c2ce8874 L1028). The owner answered "nothing to contest".
- `component-without-a-crate`: the owner "agreed to keep" `harnesses`. Their words: "Yes it could make sense to keep that component just to
  store such knowledge, tell me if you conclude this is worth it." (c751a0e2 L3205). They left the conclusion to the agent. The old
  text had this right.
- `when-to-make-a-crate`: seven crates, "all approved". The evidence I found is one "q598 yes" on proposed boundaries. Not disproved.

### 7. Smaller inaccuracies
- "`klarch` rebuilds in about a second" is the dev build. In release it took 1.7 to 10.2 s, and no merged version was measured, so
  "no argument" is an inference.
- `a-value-alone...`: "A test in main.rs tries each combination". `reword` and `worktree release` are in two other tests of that file, and
  I found none for `init --component` without a PATH. `cli::init` still refuses that and an odd list itself, with the comment
  "Library callers can construct InitArgs without passing through clap", against the new account.
- `api-facade`: "Each library crate now keeps its modules private". `gates` has `pub mod process`, documented for projects to use.
- crates/testing/tests/package_include.rs:6 cites "the first sentence" of `package-include-whitelist`, which is now another sentence.

## 1. What was lost

| Knowledge | Where it was | Why it matters |
| --- | --- | --- |
| Best-effort output of `mutate` and `gates` | old text | Finding 1 |
| Rules that nothing enforces: exact pins between crates, workspace lints, the direction of the Git tools, stdout through the writer | crates-today section 5 | A contributor will assume that a gate catches them. Three were broken at once and all tests passed. |
| Whether `check` should stay apart from `cli` | old `check-crate`, which said the cycle argument is gone and "nobody has compared the two again" | An open question became silent. The new text has only the owner's general remark on the other splits. |
| The owner would rather remove Rust extensions | crates-history section 4 | The page promises the extension library with no pointer to `issue@knowledge-architect@distribution-without-rust-extensions`. |
| `cargo x mutate` and `klarch mutate` start paths from different directories in a project below the repository root | crates-today section 8 | The code confirms it, and the README of `mutate` says to substitute one for the other. I found no issue. The new "`mutate` is both" is silent. |
| Stale crates.io pages | crates-today section 8 | The page of `cli` still presents tripwires and that of `mutate` omits `klarch mutate`. The new text reports one in the past tense. I found no issue. |

The last two may belong to parts still being written. They need a home either way.

## 3. Redirected citations
I read the design, issue and guide passages, and the code comments whose meaning could change. Apart from finding 4 they hold. Two are weak:
- what-the-tools-and-the-workflow-hold-to-together.md:221 cites `one-tested-way-to-use-git` for an interface that changes for reasons of
  its own. That subject does not say so.
- the-redaction.md:54 rejects a design because the module would be "more than a copy of the shared writer". The cited subject no longer
  says why the copies should stay plain, so the objection has no stated ground.

## 4. The five issues
All five can stay closed. The reason in the plan, that three concerned subjects now gone, is wrong for two:
- `heads-stand-on-heads...` named live subjects of model, check and git. The three pairs I checked now declare the reliance, which is the real reason.
- `four-leads...`: leads 3 and 4 are answered by `one-program-for-the-tools` and the Git principle. Leads 1 and 2 concern tests and are
  covered by `design@methodology@choosing-verification` and `testing-sensitivity`.
`component-heads...` is moot, `the-head-on-a-refused...` follows from Q1507, and the lint is now in `gates` and `mutate`.

## 5. The eight questions, from titles

| Question | Found? |
| --- | --- |
| 1 Where does a command go, which files? | First half yes. The files are in the published-crate reference, which neither page cites. |
| 2 When is a crate worth it? | Yes |
| 3 How do I add an option, why breaking? | Why: yes, no longer breaking. How: no. |
| 4 Which entry does an extension's binary use? | No. `Embedding::dispatch` is not mentioned, nor whether the older entries stay. |
| 5 What of a public item not listed? | Yes, subject to finding 5 |
| 6 Which rules will a gate catch? | No |
| 7 Why does the mutation exist twice? | Yes, under "Where does a new tool go?" |
| 8 Which words may a script read? | Yes |

## Challenges the text withstood
- Quotations compared with the transcripts: crates and domains, "far overkill", "easier to manage", "too large of a change", fusing check and
  model, "seems prone to failure", the consumer interface, "impossible to follow", "too harsh of a requirement", printed text, JSON, one
  changelog per crate, "lost a great deal of knowledge". All exact apart from the conditions above.
- 3 crates at 0.9 and 14 at 0.12 (tags). Package counts 1, 37, 38, 39. Four non-exhaustive types. `unreachable_pub` in all 13 libraries.
- `println!` into a closed pipe and /dev/full exits 101, also with the pinned Rust 1.98.
- `cargo klarch check` reports only the 131 expected findings. The nine unit tests of the binary pass.

## Not established
- Owner words from before late November exist only at second hand. I did not recheck "D9" beyond the old plan.
- I did not rerun the Cargo packaging findings, the whole test suite, or review the code change for correctness.
