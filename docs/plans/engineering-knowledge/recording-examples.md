# Trying the recording method on actual explanations

These trials informed the handbook. Compare them with the current
method before reusing a proposed instruction. For the later decision
to keep ordinary recording guidance in the method see Q1035–1043
in [the second trial](recording-tools.md). For trials and autonomous
work see [Planning](planning.md).

## What must survive when work proceeds by iteration?

Q860. Identifying what a future contributor should understand belongs
in design. Investigation can uncover costly knowledge even when nobody
asks for a change. Keep an independently readable account of how to
write and maintain records. Decide where shared passages help once we
know what each reader needs. See [authoring](authoring.md).

### Two ways a plan can support the work

| Situation | How to use the plan | What makes scrutiny timely |
| --- | --- | --- |
| The next choice depends on what we learn by trying the present one | Keep a working document in the plans home. Take notes freely during discussion. Distinguish open questions, trials and settled conclusions. Update durable knowledge as it emerges. | Review the result and record frequently. Occasionally compare the discussion with both the plan and work in progress while omissions can still influence the next choice. |
| The design can be settled before implementation and agents will carry it out without the owner present | Finish a plan that another contributor can act on independently. Explain the choices, reasons and what to do when a premise fails. | Review the plan thoroughly before handing it over. Implementation and its record still need scrutiny. |

Neither arrangement is compulsory. This branch is an example of the
first. Trying a game mechanic can change the owner's view of the
desired behaviour. Exploring project foundations can reopen a goal.
Repairing one design subject can expose a problem in the classification
of several others. Insisting on individually mergeable steps decided in
advance can force a commitment before the decisive observation exists.

Try investigation and design with the foundations reference for work
on project foundations. Consider iteration for audits and repairs too.
When recovering planning, distinguish how work proceeds from what a
reader can trust in the document at any given time.

### Before retirement

A working document can be incomplete or mistaken along the way.
Correct it before retirement so a later reader can recover what was
settled by the end, including what was abandoned or left open. It
need not mirror the implementation. Check the maintained account
against what actually holds. Preserve useful supplementary material,
including selected discussion transcripts. Tool calls can be omitted
when the purpose is to archive the discussion. A reviewer checking
what happened may still need the underlying evidence.

Remember work with no plan. The present recording chapter places
comparison with the built result amid advice on maintaining links.
Find an occasion to prompt that comparison during the work that
actually concludes the change.

## From noticing a discovery to maintaining the account

Q864 through Q868. We tried separate teaching with a shared case
of a failed import. Investigation asks how to tell whether this run
left partial results. Design asks what a contributor changing cleanup
needs to understand. The explanation is different at each point.
For now, readers use the two chapters together without a shared
fragment. Keep the example coherent when revisiting either chapter.

The six contributions help a writer find what a future reader could
gain. We have no useful mechanical selection by those contributions.
See `design@knowledge@kinds-of-account` for the different uses of
working documents, maintained accounts and historical material. Read
the investigation and recording tables together. One helps a reader
choose where to search, the other helps a writer choose where to leave
what they learned.

### Questions raised before the recording method was revised

- How should a writer organise a subject around the problem, including
  where in the subject a reader can find the rationale and qualifications?
- How much help should someone writing an issue, a source comment or a
  plan need from the same reference? Which examples of syntax will let
  them write a correct record without inspecting the implementation?
- Who takes responsibility for reconciling proposals with results and
  preserving a useful history when a piece of work ends without a plan?

The first proposals anticipated replacing the whole chapter with
a reference. The later split keeps the method alongside specialised
references. Revisit the links and catalogue when moving teaching.

## Exposition trials for discussion

Q869 through Q871 agreed to examine three real cases before settling
how to teach exposition. These are working examples. The maintained
accounts in the components remain in place.

### When a failed checkout leaves work behind

A request for a slot can fail because the checkout hook failed.
A second attempt may then report that the directory already exists.
A maintainer who only sees the second message might repair the retry
and still let an incomplete checkout reach a worker.

The distinction that changes the response is what the failed operation
left behind. Git can register the worktree before running the hook.
Once that happens the pool must account for the checkout and preserve
the first diagnostic. A newly created checkout has never been released
by a lease holder. The permission to reclaim a released slot cannot
settle whether it is safe to remove a checkout the hook may have changed.

Compare 1a88eac7c (removal after creation) with 1e0271968 (protect
unexpected changes), `design@worktree-pool@take-resets-slot` and
the rollback in `path@worktree-pool@src/unrecorded.rs`. The current
procedure checks for hidden entries and unexpected HEAD before asking
Git for ordinary removal. The explanation above leaves the exact checks
to the implementation account. What should the next designer recognise
if the slot mechanism itself changes?

### When the report no longer has a relation field

The issue opened at 2295bd4d1 reports that 13 of 45 searchers across
three searches supplied at least one inadmissible relation. A report
could require another exchange or interpretation of the searcher's
intention. The permitted vocabulary differed by entry kind. The report
form gave no local cue. This is a plausible contributor to the errors.
The count alone cannot identify what each searcher misunderstood.

The subject named skeleton-names-the-admitted-verdicts in Query at
the parent of 5f883f650 explains the response. Print the choices on
each line. That commit retired the worksheet. The investigator role
now asks for an explanation with evidence and scope. No relation field
remains to constrain. Keep the case available when considering structured
answers. Recovering a risk of losing context across many repeated
judgements need not restore the worksheet or its repairs.

### Which tree is about to be committed?

A working tree can pass while a partial commit would fail. In a hook,
even the ordinary index can describe the wrong tree. The measurements
reported at 9be9bdb00 for Git 2.53.0 identify a temporary index for
some commit forms. The hook needs that index. Meanwhile a repository
selected by the caller's environment can lead the check outside the
project. This explains why the invocation layer treats the two kinds
of variables differently. A worktree operation unrelated to that commit
has a different reason to refuse an alternate index.

Compare `design@check@staged-tree-source`,
`design@git@repository-variables-dropped` and
`design@git@index-file-variable-kept`. The commit message reports an
owner ruling to support the hook and gives the session's interpretation
of it. That is a lead for
`issue@check@no-head-argues-that-the-checker-runs-from-a-pre-commit-hook`.
It leaves open why hook support itself matters beyond checking staged
content. Explain the common question without manufacturing that reason
or merging every local consequence into a single entry.

### What the exposition examples teach

Q872 through Q876. The recording chapter now separates the material
that might help a reader from the choice of where to begin. See
`design@methodology@explaining-design`. The two Git cases give
contributors a familiar operation to reason about. A hypothetical
comparison of experimental runs shows how to start with a desired
capability and explain two choices through different uses. The Git passages are
excerpts. The experiment example shows the Markdown too. In a temporary
index we placed that subject in the project knowledge area. With legacy
records off it added no findings. Removing its internal heading added
one finding. Keep a complete example when teaching register syntax.

The Git examples were checked in a temporary repository under Git
2.53.0. With one tracked file changed but unstaged, a pre-commit hook
of `git commit -a` read the new content with `git show :tracked`
and the old content when it dropped GIT_INDEX_FILE. HEAD then held
the new content. In the same repository a post-checkout hook exiting
with status 1 left a detached addition listed by `git worktree list`.
A second add at that path reported that it already existed. These
observations cover Git's behaviour in those trials. The pool's policy
comes from the project record and implementation.

Revisit `design@knowledge@experience-into-guidance` when recovering
other methods. A discarded reporting requirement can take the specific
mistake with it while leaving a useful observation about how readers
apply instructions. Preserve enough context to question the inference.

### Trying subject boundaries against real readers

After Q877 and Q878. The cases below test a proposal. They leave the
registers in place. We already call a subject an independently useful
explanation. What does independence mean when a reader can enter through
a citation?

Try to write the sentence in which a contributor would send someone
to the proposed subject. Read the result as they would receive it.
A direct lookup supplies area and group introductions and a route to
the map. It omits neighbouring subjects. What can this reader now
decide, explain or challenge? Which missing qualification might lead
them to the wrong conclusion? Then try the combined account. What
would a second reader have to work through to get their answer?

| Reader's need | Possible treatment |
| --- | --- |
| Find one case while judging a rule with its limits | A descriptive heading within the explanation |
| Approach several questions with the same starting knowledge | An area or group introduction and separately addressable subjects |
| Understand why the pieces must work together | Explain the interaction where the reader needs it. Give it its own subject if people need to consult that reasoning in its own right. |

#### What keeps a commit reachable after cleanup?

At e9be11990 the definition of a holder came out of the account of
when cleanup drops a backup. At f0b9e729c a review split the definition
again because three choices defeated different alternatives. The
commit message identifies one caller that still needed the whole set.
The earlier rejection of splitting by independent reversal at v0.12.0
had already identified the danger of separating a rule and its exception.

Consider a detached worktree. Counting only ordinary refs misses a
commit its HEAD keeps alive. Counting every HEAD can admit a prunable
worktree or a symbolic chain ending at the very backup being removed.
At the time a-holder-reaches-the-commits-through-no-backup-ref
and a-worktree-head-holds-a-backup-ref-s-commits, both since retired from the design of `history`
sent readers to each other. A reflog can expire. Two backups cannot
vouch for one another when both may disappear in one run.

Try keeping the cleanup policy and the meaning of a holder separately
addressable. Within the latter, give each case its own heading and
keep the evidence for each. The old review identified different
arguments worth examining. Examining each separately during design
does not settle how many explanations to deliver.

#### How should a new Git operation treat its environment?

The example above teaches several choices together. Someone protecting
repository selection from the caller's environment can use
`design@git@repository-variables-dropped` across operations. Someone
deciding whether an operation can run with an alternate index needs
both sides of `design@git@index-file-variable-kept`. A hook may need
that exact index. An unrelated worktree operation could affect the
wrong commit. Try two subjects with a common introduction. Keep the
separate question of where history commands enforce refusal with
history, as in 61631efe7. The teaching example can cross all these
boundaries.

#### What do callers mean by navigation?

In `design@knowledge@design-navigation` the query callers need to know
which premises accompany a selection. The model callers need to know
which landmarks have identities and why area and group names share
a namespace. Try separate subjects for context on entry and stable
addresses. Test the map ordering rules with the first question before
giving them a third address. A distinct implementation site alone
would make a poor reason to split. Existing citations give us examples
of readers. A new subject can have a recognisable use before anyone
has cited it.

### Which changes should reach both explanations?

Q879 through Q882. Adopt the four concepts and the imagined citation
exercise in recording. Separate the scrutiny of each choice from the
organisation of its explanation. Revisit this when designing reviews.
The owner recalls discussion threads turning into individual decisions
which reviews then asked to split. Other problems also contributed.

The earlier discussion around Q35 traced 3d1080101, 4eb69e1f1 and
345057b43. The goal tried to reduce both the cost of reading material
where unnecessary and the danger of separately maintained copies.
An exception for instructions enabled timely delivery to people who
might enter through different activities. The distinction between
authorship and delivery applies more broadly.

| | Delivered once to a reader | Delivered repeatedly |
| --- | --- | --- |
| One maintained source | Consult the original | Assemble a shared instruction at several points of use |
| Several maintained texts | Each audience gets its own account | Several overlapping explanations reach one reader |

Selection, teaching, applying a rule and reaching a reader at the
right moment can each justify another presentation. A paraphrase
that readers must always verify against the original can cost them
both readings without helping them do either. At Q255 we recognised
that the local consequence can itself be valuable knowledge.

The historical inventory at eee5176f reported nine inconsistencies
across about ten texts. One writer was asked for a measurement while
the reviewer expected the reproducing command too. See “Partial
explanations and shared wording” in
`path@methodology@docs/grounding/workflow-experience.md`. The issue on
reversal repairs before 1c50685b4 counted ten lines reporting missed
repairs in an intake of 79 retrospective files. These are historical
examples of drift, with no estimate of its frequency today.

Q666 distinguished exposing a dependency from creating one. A reviewer
needs to save a reproducer before a disposable checkout is released.
A change of disposal policy already warrants revisiting that advice.
Adding the exact pool layout could make a relocation silently invalidate
otherwise sound advice. Even a checked quotation can miss a newly added
exception outside the quoted passage.

Open after Q880. Suppose two subjects both use the observation that
reflog entries can expire. Changing how one operation preserves commits
can remove its need for that observation while leaving the other
argument intact. Correcting a mistake about expiry could affect both.
Try changing the solution and correcting the premise separately.
Where the observation needs a maintained account, both explanations
can point there. Making either application the authority for the other
merely because it was written first risks losing the observation when
that application disappears.

Try the same distinction with introductions. A convention for reading
an entire collection belongs at the entrance. A disputed explanation
people need to find and challenge independently may warrant its own
subject even if the introduction still supplies the conclusion.

### Preserve reliable explanations at each point of use

Q883 through Q886 settled the questions above. Use
`design@knowledge@shared-premises` for the two changes to try and
`design@methodology@partition-by-argument` for why the handbook
teaches them. Keep introductions useful to readers entering the
collection. Decide whether an investigation deserves a separate
account by what future readers would gain even at a single use.

The local principle now uses the former principle *reliable-explanations* because
its earlier identifier suggested a single home in every case.
Compare the delivered recording guidance with the author and reviewer
routes before retiring it. The same evolving standard can matter to
both readers even when different examples help each apply it. Carry
the shared evidence case into
`issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.

Three independent reviews compared the delivered chapter with adopter
needs, earlier guidance and the durable rationale. The cleanup example
needed a clear distinction between hypothetical independent policies
and the actual dependency in our history register. The introductory
table still suggested moving any repeated fact into a group opening.
Align it with the collection's readership. Explain what makes even a
cheap fact worth connecting, and keep maintenance locality as a clue
to a useful boundary. A change to an exception can leave its rule
intact while readers still need to see the two together.

The partition inventory called the enclosing group a subject. Use
“under” for the enclosing heading across registers. Teach the levels
and the two ways of entering partway through a design before asking
an adopter to try them. Revisit terminology at session entry when
restoring the introduction to the handbook.

### What can someone discover from either end of a citation?

Q887 and Q888. Include implementation, tests and instructions in the
investigation. Keep additional relationship kinds for later. These
are trial cases and proposals for discussion.

At v0.12.0 the agent-skills account “a-reference-claims-a-revisit”
treated every citation as a claim of dependency. The useful promise
was that an editor could find affected sites without keeping a manual
inventory at the target. It also dismissed a link as decoration if a
change at the target would leave the source unaffected. That loses
navigation, comparisons and ways to find examples. A dependence can
also exist without any citation. See `design@knowledge@direct-reliance`
and the former principle *purpose-of-structure-and-citations*.

#### Try the route in the earlier checkout

Use the commit “Distinguish shared evidence from dependence on another solution”.

| Starting question | Try | What remains to judge |
| --- | --- | --- |
| Why does a register home require a different reference? | At `path@model@src/resolver.rs` follow `design@model@path-to-a-home-is-reported`. Its incoming references include a test in `path@check@src/check/references/tests/registers.rs`. | Does the distinction still matter? Which cases would that test protect? |
| Which old limitation could explain this caller's behaviour? | Follow `issue@git@rev-parse-answers-none-for-every-git-failure` from `path@git@src/snapshot.rs`. Inspect its incoming references with show. | They include the definition and the snapshot caller. The issue body and a search for calls also reach the first-parent lookup in `path@check@src/commands/history.rs`. No incoming citation from that caller appears. |
| Why teach combining methods here? | Follow the source comment above the section in `path@methodology@src/handbook/bundle/author.md` to `design@knowledge@methods-together`. Check the reverse lookup and compare the generated method. | The maintainer can recover the design in either direction. The person applying the method receives the explanation and examples without the maintenance comment. |
| Did the scanner see a comment that looks like a citation? | Compare `design@testing@binary-tests-in-testing` with the opening of worktree.rs under the testing component's tests. | The exclusion for fixture material also covers that comment. See the scan boundary in [the earlier investigation](model-recovery.md). |

The first case also distinguishes two directions often confused in
practice. Asking about the file itself finds issues naming the resolver.
Asking about the subject it cites reaches the test across components.
Neither result includes all the knowledge the other provides.

#### What should happen when the reason changes?

At 63b674506 the scanner gained limited support for parentheses.
The repair suggestion still used angle brackets. The comment that
had pointed to the closed issue now explained the remaining cases
and pointed to the scanner. Closing an issue can call for a new
explanation even when the code stays exactly as it was.

Try removing a proposed citation. Would a contributor lose a useful
route from this site, or would someone starting at the target be less
likely to discover a consequential application? Try the local text
without following the pointer too. A caller still needs the contract,
and a reader of a generated method still needs the guidance. Where a
future editor could mistake a condition for an incidental detail,
explain what it protects near the site. Keep a route to the wider
reasoning where it would help someone challenge or replace the solution.
For a new command or method there may be no local site yet. Retain the
wider search starting at design maps and comparable cases.

### Teach the connection at the point of use

Q889 through Q893. See `design@knowledge@citation-purpose`. Recording
gives six overlapping purposes and asks what either reader would lose.
Investigation starts with the line, the record or the file. Implementation
shows where a test can expose a consequential application. Authoring
gives particular weight to leaving the purpose of wording near it.

The primer at v0.12.0 asked for every entry cited in comments and every
entry citing the file before proposing a change. The recording guidance
at 0f0fe26db still asked for citations wherever a change requires a
revisit. Keep both ways in. A useful lead alone earns a citation, and
the existence of the pointer alone cannot make reading every related
entry worthwhile. A contributor designing a new operation may have no
existing site to start from.

The owner raised a tempting response to how easily a consequential
qualification can disappear. A test pinning the wording adds friction
to a justified edit while permitting the words to remain in a place
the intended reader never sees. See `design@methodology@instruction-rationale`.
Retain tests of what the generator does with sample text.

The checker treated invented references in a fenced example as real
targets in our sources. Use placeholders in the lesson. Substituting
the real recognition subject in the example comment outside the fence
in a temporary Markdown file under the local handbook sources made
that line discoverable with show. The generated example keeps the
comment visible inside its fence. The new actual maintenance comments
in investigation, implementation and recording appear together in
the incoming references of `design@methodology@code-change-reads-its-record`.

Review recovered the issue-to-design direction, the cost of dangling
pointers that carry no useful connection and the importance of naming
the built-in scan boundary. At the commit
“Trace citations in both directions through code, tests and instructions”,
a literal search could find
the checkout design in Cargo configuration where show could not.
Mention other files and uncited callers when teaching reverse lookup.
An issue can make a discrepancy visible from the promise it strains.

The first wording example invited a test for the right words in the
right file. Try adding a contradictory exception while preserving the
sentence in place. The owner emphasised how little protection a test
offers when changing the expected text is so easy. The exception is
an illustration of a separate limit on what such a test establishes.
