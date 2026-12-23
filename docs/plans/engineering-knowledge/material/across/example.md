# An example that cannot work, and a repair that adds a public command

Revision examined: `a39ecde7d`. `H/` stands for `.knowledge-architect/handbook/`.

## Conclusions

1. **The main session's route works.** AGENTS.md names "repairs during review" before any edit. It also tells the reader to re-check which methods apply when prose work turns into code. Review, Implementation and Design then cover the new command. I found no contradiction between them.
2. **An adopter can lose the edit before any of this starts (demonstrated defect).** If they edit a published chapter directly, the checker tells them to run `cargo klarch generate`, which silently discards the edit. `check --fix` does the same.
3. **The authoring method has one gap.** Neither it nor the instructions reviewer role says to run an example, or what to decide when it fails. Recording does say to try it. No method asks whether to change the example or the product.
4. **Reviewers are not asked to name the choice a suggested repair opens.** The main session is asked, so this is a small gap.
5. **Most of the repetition is useful.** The cost lies in reading whole chapters, and three of them already exceed the handbook's own size prompt.

I'd fix 2 first, then make the small authoring change for 3. I would not add another general reminder to investigate repairs.

## What I did

I traced the case before opening the plan's analyses. I had already read the published methods, and AGENTS.md itself names repairs during review, so this is not an unaided newcomer's reading.

I created a disposable adopter project with `klarch init` and added a project method containing this example:

    cargo run -p import -- check-units sample.csv

The program only offered `read`, and the unit check was a private function. The tempting repair is to add a public `check-units` command.

| Trial | Result |
| --- | --- |
| `klarch generate`, then `klarch check` | Both succeeded. The checker reported no findings. |
| The example's command | Exit 2, `usage: import read FILE` |
| Preview of an `instructions` review (nothing launched) | The brief contained the role, project map, catalogue and assignment. It lacked AGENTS.md's "Before changing the project" section. |
| The custom register, fragment and addition examples in `H/references/handbook.md` | They generated and passed the checker, and the register opened. |

The checker makes no promise to run examples. A person has to try them.

## Following the case

| Moment | What the reader receives | Assessment |
| --- | --- | --- |
| Starting the edit | AGENTS.md:151-156 requires Investigation, Design and Recording, "including documentation edits and repairs during review". The catalogue adds Author and the handbook reference. | In time. The generated-file problem below is the exception. |
| Checking the example | `H/methods/record.md:25-29`: "try the example from the reader's starting directory". | Present, but only in Recording. |
| Receiving the finding | `H/methods/review.md:251-261` separates problem, explanation and remedy. It then asks what new choice the repair introduces, using an exported library function. | Strong, and close to this case. |
| Judging the reviewer's fix | `H/methods/record.md:506-509`: a suggested fix "gains no authority". | Clear. |
| Moving from prose to code | AGENTS.md:163-169 and `record.md:41-46` lead to Implementation. | Clear. A new command changes executable behaviour. |
| Reopening the decision | `H/methods/implement.md:224-252` returns unsettled policy to Design. `H/methods/design.md:328-338` asks what future callers of a new command may rely on. | The main session reopens it. The owner takes part if it is consequential. |
| Finding callers | `implement.md:131-147` covers audience, compatibility and migration, and extends this to commands. | Good for existing interfaces. For a new command, Design carries the question. |
| Preserving the result | `record.md:363-366` says a deliberate absence can deserve its own subject. | Enough to record why the command was not added. |
| Reassessing | `review.md:274` asks for independent examination of new behaviour. `H/methods/contribute.md:17-20` repeats this before integration. | Clear. The earlier instructions review does not cover the command. |

### Entry through a worker brief

The four AGENTS.md passages I searched for appear in no worker role. They include the pre-change section and the direction to re-check methods when the work changes. This looks deliberate, because `H/roles/instructions.md:6-8` says so.

- **Reviewer:** the role leads to the failure through "Try the next action". It also says to assess a suggested repair separately (`instructions.md:218-219`). It does not ask whether the repair needs a new interface or an unsettled decision.
- **Investigator:** the role asks for discoveries that would change the caller's next decision and leaves the decision to the caller. Its method covers a changed solution at `H/methods/investigate.md:311-345`. My own brief delivered this role in full.
- **Implementing worker:** the handbook has no such role, and managed operations only search or review. Someone delegating a repair another way must supply the pre-change directions. I did not test what native subagents receive.

## Findings

### 1. Generating the handbook discards an adopter's direct edit

**Demonstrated defect. High consequence for this case; frequency unknown.**

I edited `H/methods/author.md` in the adopter project, as someone "editing a handbook chapter" might.

1. `klarch check` reported "the generated file is out of date → run `cargo klarch generate`".
2. `generate` printed only `rewritten`, and the edit was gone.
3. In a second trial, `check --fix` removed an uncommitted edit and reported `PASSED`.

A committed edit can be recovered from Git. An uncommitted one may not be.

**Why the reader may not know:**
- The published pages carry no generated-file notice.
- The adopter's AGENTS.md never says the handbook is generated.
- The ownership rule is in `H/references/handbook.md:7-9`. The catalogue offers that page for "editing handbook sources", which assumes the reader knows sources exist.

**What the record says:**
- `design@check@index-takes-no-dry-run` argues that "writing a generated file destroys nothing". The trial contradicts that for a hand edit.
- The assembled changelog is protected: writers refuse a file without the generated header.
- `design@check@finding-names-the-repair` lists a hand edit among the causes of a stale file, but treats one repair as correct for all of them. Here the author must first move the text to a source.
- An earlier review noted that such an edit "is silently lost" (`docs/plans/engineering-knowledge/material/authoring/combine-reader.md`, F1). It treated this as background. I found no open issue for it.

**Proposals, cheapest first:**
- Say in AGENTS.md, under "Using the handbook", that these pages are generated and where project text belongs.
- Have the finding add: "If you edited this page, move the change to handbook-src first."
- Consider a notice on each page, weighing its cost to every reader.
- Reopen the "destroys nothing" argument. Refusing to overwrite uncommitted differences is an option, but it could obstruct ordinary regeneration.

### 2. Authoring does not say what to do when an example fails

**Demonstrated gap in the text. The effect on authors is a prediction.**

`H/methods/author.md` asks authors to try cases and give usable examples. It never says to run a command shown in one. The instructions role judges against Author and does not mention Recording's check. An author who follows AGENTS.md does read Recording, so the check itself is reachable.

What no method supplies is the choice after the failure. A failed example has several possible causes, and adding the missing command is only one response. `implement.md:240-247` offers outcomes for a faulty message or a disputed policy, but none for an example that assumed a missing capability.

**A related failure has happened here.** A command was moved to the maintenance tool during a discussion, which introduced a library function exported for one caller. The earlier search had set aside a rejection of that approach. A later reviewer caught it and the export was reversed. See W2 of 2026-11-12 in `former issue a-record-search-misses-what-is-added-after-it (orchestration)`, and `design@methodology@record-searched-before-the-work`. That was a placement repair, not a broken example. It shows the risk is real and says nothing about how often it occurs.

### 3. A broken example in a shared chapter has no clear destination

**Demonstrated gap in the text, moderate.**

An adopter cannot remove shared text. An addition only follows it (`H/references/handbook.md:141`). I found no direction in the adopter's handbook for reporting a defect in a shared chapter. The retrospective reference mentions feedback for people maintaining shared tools, but gives no destination.

*Proposal:* add a sentence to the handbook reference. Correct the example locally through an addition, warn readers in the introduction if they could act on it first, and report it upstream. The owner would need to choose the reporting channel.

### 4. Reviewers could expose the new choice sooner

**Opportunity, low.**

The shared reviewer text says a suggested remedy could make "a more important use worse". A new public command may harm nothing today and still create a lasting promise.

*Proposal:* extend that bullet in `bundle/findings.md`: "Say if it would add an interface or settle a choice the project has left open." It reaches all ten reviewer roles.

## Repetition and cost

| Repeated idea | Judgement |
| --- | --- |
| A repair can introduce a new choice (AGENTS.md, Investigation, Design, Implementation, Review, Contribute) | Keep. Each meets the reader at a different moment. `design@methodology@repair-decisions` explains why entry alone is insufficient. |
| Try or verify examples (Recording, Implementation, Planning) | Keep. The readers differ. Author is the notable absence. |
| Presentation table and condition example, shared by Author and the prose reference | The one duplication I would question. Prose sends instruction authors to Author, so they read both twice. It is only about 1.2 KB, and the plan chose it deliberately. |

**Reading cost in the adopter project:**

| What is read | Size |
| --- | --- |
| The three methods required before any change | 90 KB |
| Those plus Author and Review | 139 KB |
| The whole case, with AGENTS.md, Implementation and two references | 203 KB |

Author, Design and Investigation each exceed the "around 30 KB" at which Author suggests looking for a split. My reader returned all three in full, so I saw no truncation. `issue@methodology@instruction-economy-across-the-installed-suite` already covers the wider question.

## Lesson for the authoring method

**When an example fails, recover what it was meant to teach before making it work.** Otherwise a teaching aid can commit the project to an interface nobody chose.

Suggested text for `author.md`, after "Match the help to the task":

> ### What if the example cannot work?
>
> Run it where the reader would start, with the tools they have. If it
> fails, ask what it was meant to help them do.
>
> | What you find | What to consider |
> | --- | --- |
> | Another supported route reaches the result. | Teach that route. Check that it still illustrates the point. |
> | The tool breaks a promise it already makes. | Repair the tool using [implementation](handbook:methods/implement.md). |
> | The example assumes a capability nobody has built. | Keep the idea as a proposal. Take a new command or wider interface to [design](handbook:methods/design.md). Who needs it beyond this example, and what would you have to keep supporting? |

This adds roughly 0.8 KB to a chapter already over its size prompt. Removing the shared condition example and linking to the prose reference would recover less than half of that. Check first that authors still meet the distinction in time.

To test the change, give a fresh reader the broken example and the suggested command. See whether they compare an existing route before designing the command. One success would show the text can work, not that it does so reliably.

## Earlier analyses

I read these after my own trace.

- `material/implementation/repairs.md` found the move from prose to code sound and led to clearer outcomes for unsettled policy. My trace agrees.
- `material/implementation/occasions.md` led to the current boundary between Recording and Implementation. It holds for this case.
- Neither covers a failed example as a choice between changing the text and changing the product.

## Limits

- No worker was launched and no agent was observed using these instructions. Claims about what readers would do are predictions.
- I ran the example and the overwrite trials on Linux with this revision's build. I did not implement the public command.
- I previewed one review brief and received one investigator brief. I read the continuation code but did not run a continuation.
- I read the eight methods, the handbook, architecture, prose, setup and retrospective references, and the opening technique of six other reviewer roles. I did not assess the remaining references in depth.
- My search for an existing issue about overwritten edits used titles and selected terms, so one worded differently could exist.
- The temporary projects are deleted, the checkout is unchanged and nothing I started is still running.
