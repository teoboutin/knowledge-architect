# Instructions review: 9a78468f9..7940725fb, with the wording of e87c34b93

Question: can the reader act on what reaches them? Files: introduction.md, project.md,
review.md, investigate.md in the bundle. Read from slot 2 with `git show`/`git diff`.

## Conclusion

Both changes can be acted on where a session meets them. e87c34b93 resolves a real
contradiction. One passage elsewhere still states the old permission (1), and the
integration checklist does not carry the new minimum of one reader (2).

## Findings

### 1. Planning still limits unapproved spending to mandatory reviews
Demonstrated inconsistency. bundle/plan.md:88: "An agreement on the design alone
leaves open whether someone can spend quota beyond the mandatory reviews … Check
standing permissions and settle any gaps." project.md now lets a session launch any
of its harness's agents "when a method calls for them, such as a reviewer or an
investigator", and investigate.md says "You need no permission for this". An
autonomous contributor who wants an investigator reads one page that allows it and
one that says to settle it with the owner first. AGENTS.md is itself a standing
permission, so a careful reader can reconcile them, but may stop needlessly. Still
present at e87c34b93.

### 2. The integration checklist omits the minimum of one reader
Credible gap. contribute.md asks to confirm "that someone independent answered each
question the work raises". The minimum exists for work whose author sees no question.
For that work the checklist is satisfied with no reader. AGENTS.md and review.md do
state the rule, so this matters to someone who works from Contribute at the end,
which is where the rule applies. This project's integration.md points back to the
same responsibilities.

### 3. "When a method calls for them" can be read two ways
Risk, low. Most methods suggest agents ("consider", "can usually delegate"). One
reader takes "calls for" as "requires", another as "suggests". The two examples and
the sentences in review.md and investigate.md settle reviewers and investigators.
Other uses, such as several general agents for an assessment, stay open. The commit
message says "any of its harness's agents a method calls for", which does not settle it.

### 4. The exemption for an observation issue
At 7940725fb the text contradicted itself: such an issue is no trivial correction, so
it got a reader, yet it "raises none". e87c34b93 says "needs no reader" in AGENTS.md,
the body of review.md and the goal. That is clear. What remains is low:
- The essential responsibility at the top of review.md still says "Any work beyond a
  trivial correction gets at least one reader" with no exception, under a heading that
  says only the owner can make one. The exemption comes some thirty lines later.
- review.md also makes transcript review mandatory after weighing alternatives with
  the owner "even if the only result is an issue". The exemption now says without
  condition that the issue needs no reader. "Only records an observation" probably
  separates them, but a session closing such a discussion with an observation issue
  could pick either.
- "Opening" leaves out adding an observation to an existing issue.

## Permission compared

| Action | 9a78468f9 | 7940725fb |
| --- | --- | --- |
| Mandatory review by the harness's agent | Allowed | Allowed |
| Optional review, or an investigator | Needs permission | Allowed |
| Worker of another harness, or billed separately | Needs permission | Needs permission |
| Launch by an agent on assignment | Only if its assignment asks | Same, through its role |

The commit message says the owner agreed to the two review rules. It states the wider
launch permission without attributing it. I did not trace that approval in an exchange.

"Trivial correction" has one example, the typo. The sentence about testing the belief
that behaviour is unchanged gives enough to judge a refactor. A one-line correction of
a false statement stays a judgement, which seems intended.

## Limits

No agent was launched and no session observed choosing a reader under this text.
