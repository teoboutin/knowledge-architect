# Instructions review of 3b9514d82..5371f980d

Can contributors decide which scrutiny they owe before work and at integration, and recover an exchange to preserve? I began with AGENTS.md as supplied and compared it with the checkout in slot 6. I had the owner's workspace instructions and the assignment, without the discussion behind the work.

## Plan review has two competing cues

AGENTS.md:273–277 says “Have a plan examined before building on it.” This comes from crates/knowledge/methodology/src/handbook/bundle/introduction.md:91. Review:65–79 now expressly leaves the choice open. A contributor about to implement a short same-session plan could treat the initial imperative as requiring dispatch or an exception. Another could correctly read it as advice under AGENTS.md:116–118 and proceed. This is a risk of unnecessary work, weaker once the contributor reads Review in full. The design in independent-scrutiny.md around 640 and the change message attribute discretion to Q1478. I could not verify the original ruling independently.

There is a converse risk at integration. Plan:325–327 permits a separate plan contribution. A contributor about to merge a substantial plan for another session might read “Reviewing a plan is your decision” as allowing the merge without scrutiny. Review:14–18 and the cold reader row, Contribute:23–28 and the revised goal still cover this contribution. I would make the introduction a recommendation and scope Review's discretion to seeking scrutiny before carrying out the plan. Mention the separately integrated plan case. This would preserve the distinction Author asks for between an optional technique and a required outcome. If Q1478 also exempts plan-only contributions, the wider integration rule needs reconciliation.

The new reasons do help decide which plans merit early challenge. Reviewing a proposed representation alone clearly cannot cover its implemented importers. Review also retains separate transcript duties when a design discussion ends.

## Record overstates what a list establishes

Record:676–682 describes sessions where the owner took part. In crates/transcript/src/command.rs:283–318, unfiltered list also keeps sessions with unlabelled lines. The example's --containing requires a recognised owner line, even with --limit all. See reader.rs:115 and the places case in crates/testing/tests/transcript/discovery.rs:135–163. A contributor looking for “an owner's words” in 88888888 could miss the exchange even though plain list keeps that session. Seeing a session there cannot by itself establish participation. The CLI README around 649 also omits that qualification. This is a demonstrable distinction in selection and a risk of missed recovery. The text filter itself predates the change.

The ordinary recognised-message example now fits on one line and the options match the CLI. Keep it. Explain that the limit applies to matches. If attribution is uncertain, drop --containing, inspect candidate conversations and use --from-line in place of --from for uncertain text. Record's later attribution check helps once the exchange is found.

## Coverage

I compared both published chapters with bundle inputs, checked the project manifest for additions and followed related Plan and Contribute passages. Local additions target Assessment and Retrospective. I used the guide, Author, issue search and retrospective inventory. I traced selection and range handling through source and fixture expectations. I did not run a build, examine real sessions, measure actual reader behaviour or test other adopters' customisations.
