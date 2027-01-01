# What does a passing check say? · 1 January 2027

The discussion with the owner from Q1848 to Q1852. It led to verdicts that name what was judged, to a passage of AGENTS.md on what the checker is for, and to the return of
the rule against wording a citation away. It runs from the message that opened it to the one that closed it.

One example in it was wrong. The commit message "the checker verifies every quote" was about right, since the checker of that time compared each quotation with its source.
The agent also did not say, when it proposed to bring the rule on citations back, that every session had read such a rule before and that about ten cases had occurred all the same.

Historical evidence only. Instructions quoted here may no longer apply. Made with
`klarch transcript show --conversation --full --redact`, then cut by hand. Tool calls, short progress messages and the reports of
subagents are left out. L numbers locate the native lines.

[L52661 owner 2027-01-01 13:46]
I want to clarify a bit what it means to "check" a citation:
the checker reading a `<kind>@<anchor>@<entry>` citation, by itself, serves nothing, it "checks" nothing. What maes the checks worth it is the combination of this:
- a citation using the right syntax is checked to resolve against a declared entry. But on its own this serves little. 
- a declared entry slug written outside a citation is detected and reported: this enforces using "checked" citations, or at least it helps in this direction
- agent reviewers are asked to verify that such citations are used when it matters, and that no workaround is used to avoid it.
The combination of all that makes it useful in the end. Because all of that being  fulfilled makes it so that when changing an entry (or removing one), you can look for what to revisit, and in case of a change in the slug, the list is a loud failure of the checker. The second point is particularly important for removals and slug changes, because if the citation is not marked in the checker syntax, we could no longer know it is meant to be a citation once nothing declares the slug anymore.

Why it is important to clarify that:
Agents tend to over rely on mechanical tools, believing them to verify or enforce more than they can.
If an agents reads a "the checker verifies written entries and citations are correct", the scope is unclear, in most cases agents will understand the correct scope, but occasionally they'll read it as "it checks what I wrote is true and logically well formed", and in that case they may rewrite the claim as stronger than it was, and spread it by writing in more places that the checker was used to verify the meaning of what was written (such as in commit messages for instance), then later agents will be exposed even more to such claims. This did happen in the history of this project, agents had overstated what the klarch checker meant.

So we have to make it clear what the checker enforces in our project, and deliver that concisely and clearly to agents writing in consumer projects.

What do you think we should do about this ?
In particular, there may be generalisation and other applications from this observation

[L52728 agent 2027-01-01 13:47]
The design discussion is open. I've tested your description of the checker, and an investigator is now looking for past cases where agents overstated a tool's result. I'll bring you a full proposal once it reports.

**Your account holds.** I wrote each form into a scratch copy and ran `klarch check`:

| What the text has | Reported? |
| --- | --- |
| A citation that names nothing | yes |
| The slug of a declared entry, as plain words or in backticks without its kind | yes |
| A full citation without its backticks, even if its entry is gone | yes |
| A slug in backticks without its kind, when no entry has that name | **no** |
| An entry named only by its title | **no** |
| A correct citation in a sentence that says the opposite of what the entry says | **no** |

The fourth row is your point about removals. An unmarked slug is caught only while its entry exists. Once the entry is gone, nothing shows that the word was ever a pointer. So the checker's second rule has to do its work before the removal, and it can't help afterwards.

**The third part of your combination isn't shipped.** Our own record says that turning a citation into plain text to silence a finding is no repair. I searched the handbook for that and found nothing, for authors or reviewers. So other projects get the two mechanical parts and not the one that closes the gap.

**What we say about the limit today:** `AGENTS.md` has one good line, that `check` "cannot tell whether an entry supports what you conclude from it". But it never says what the check is for. The verdict itself reads `PASSED: no findings`, without naming what was judged.

**Where I'm leaning**
1. **Say what the check gives you, not only what it can't do:** when an entry changes or goes, you can find the places to reread. Whether they're still true is for a reader to judge.
2. **Ship the missing part,** to authors and to the project record reviewer.
3. **The general rule:** when you report a tool's result, say what it looked at, and never write that it "verified" a meaning. That would cover the gates, mutation runs and searches that find nothing too. How far to take this depends on what the investigator finds.

**Q1848. What should a solution achieve?** I understand it as the three points below. Please correct me if one is off.
- An agent in any project knows what a passing check allows it to say.
- It doesn't pass on a stronger claim, above all in commit messages and the record.
- A citation that matters stays one the checker can read, so that a later removal is noticed.

[L52782 agent 2027-01-01 13:53]
The investigator is back, so here is the full proposal. I checked its main quotes against the history.

**What it found**
- **Your memory is right, and our own texts were the worst offenders.** Until December, `klarch --help` offered to say "what a project's documents hold, and whether it still holds". In October, our root instructions said "the checker verifies that a project's documents stay consistent with its code". You corrected that one on 4 November.
- **Agents writing "the checker verified my claim" is rare or absent in what we kept.** It searched all 4,256 commit messages by pattern and read a sample of 110 mentions of tool results. None said it, but a claim that was quietly worded more strongly would leave no trace.
- **Indirect cases do exist.** One review axis was skipped partly because "the checker verifies every quote". In another case, 15 sentences were pointed at the wrong entry; every citation resolved, and only reviewers noticed.
- **The missing third part used to be there.** Version 0.12 told authors never to clear a finding by moving a pointer into plain text, and asked reviewers whether the needed citations were written. Both were lost in the December rewrite.
- **Other tools have the same problem.** A full disk read as a caught mutation, and all gates passed on a commit whose fresh clone didn't compile.

**Q1849. Should `AGENTS.md` say what the check is for, and not only its limit?** It would replace the two sentences there now:

> `check` reports a citation that names nothing, and the identifier of an entry written outside a citation. So when an entry changes or goes, you can find what cites it and read that again. Whether a text is true, or the cited entry supports it, takes a reader. Never write that the check verified it.

Agents in every project read this before writing anything. The cost is about two lines.

**Q1850. Should we bring the third part back?**
- **Author, in Record:** "Do not turn a citation into plain words to clear a finding. Once the entry is gone, nobody can tell that a pointer was meant."
- **Project record reviewer, in its check on citations:** does a passage that relies on an entry cite it, or only name or paraphrase it?

The other way is a stricter checker, but it can't recognise a title or a paraphrase. An open issue already covers the forms it might catch, such as bare paths.

**Q1851. Should the tools say exactly what they judged?** I think this matters most, because past cases were fixed by correcting the output. Repeating a rule to agents didn't stop false claims in commit messages.

| Text today | Proposed |
| --- | --- |
| crates.io page: "It checks that the record is sound" | "It checks the structure of the record and that its citations resolve" |
| `commits`: "passed, and so did its files" | the same, plus a line above the verdict: "not judged: whether the messages are true" |
| `check`: only "PASSED: no findings" | the same, plus "not judged: whether the texts are true or their citations support them" |
| `show`: "referenced by nothing" | "no reference found in the files that were read" |

The risk is that a line printed on every run stops being read. I'd keep it short and accept that.

**Q1852. How far should we generalise?** We have a principle for whoever designs a tool: make the limits of its answer visible. We have nothing for whoever reports a result. I propose two small things:
- **One sentence in `AGENTS.md`, under Verify:** "When you report what a tool found, say what it looked at, and claim no more than that."
- **An entry in our register of agent habits:** a tool's verdict is taken for more than it shows, with the cases above.

I'd stop there. The evidence doesn't support a new duty at each commit, and you've ruled out tools that try to judge whether a text is true.

**Not checked:** how a fresh agent reads today's output. I could give a few agents the output of `check` and `commits` and see what they claim in a commit message, before and after the change.

Q1848, on what a solution should achieve, is still open too. If you agree with all of this, I propose to close the discussion and build it on one branch without a plan.

[L52789 owner 2027-01-01 15:20]
1848 yes I think this is right
1849 yes
1850 yes
1851 yes at least this is a good guarantee agents won't take a wrong interpretation, even if they don't read it. Or maybe just make it clear that this is about the structure of the record and project.
1852 agreed, therenis indeed little strong evidence. I had observed a few rare cases directly, but it was really rare tbh. I just felt it could snowball without safeguards, and this observation applies to any tool

[L52792 agent 2027-01-01 15:20]
All agreed, so the discussion is closed and I'm building it on one branch. Your alternative for Q1851 looks better than mine: the verdict itself can say that it's about structure, so there is no extra line to skip. I'll check what relies on the verdict's wording first.
