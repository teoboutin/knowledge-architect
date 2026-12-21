**Cold review of 01f78b862 against its parent**

The procedure is usable. I found no route that would make a careful maintainer integrate through the wrong branch. An adopter on the defaults gets a coherent local procedure, and this project gets a complete hosted one. I would repair findings 1 to 3 before calling the subject finished, since each is a small text change.

I worked read-only from the historical tree. I ran no commands from the procedure, so behaviour claims come from reading source. I formed my view from AGENTS.md, the guide, Contribute, the handbook sources and the scaffold before opening the design entry and the plan. The commit's own diff did show me some rationale before I had finished tracing the routes.

## Findings

### 1. The documented replacement leaves a hosted adopter starting from stale main
**Demonstrated gap in the text, moderate consequence.**

- **Where:** `bundle/authoring.md`, "Replace a contribution procedure", published as `references/handbook.md`.
- **Case:** An adopter moves to a host and follows the worked example: "keep linked worktrees and change integration".
  - They supply everything the table asks for: receiving branch, checks, review conditions, integration and confirmation.
  - AGENTS.md still says `worktree feature <branch> --at main`. After a merge on the host, local main is behind.
  - The next session investigates old code, records and instructions, and only catches up at the rebase before final review.
- **Evidence that this matters:**
  - This project had to solve it for itself, with a refresh paragraph in its own `introduction.md`.
  - `docs/design/reaching-main.md` says a rebase before final review "would catch up too late to inform the investigation".
  - The adopter's reference passes on neither the paragraph nor the reason.
- **What limits it:** `setup.md` says to check "what starting revision a fresh task will see", but only under "Upgrade deliberately". Someone adding a host later is sent to the handbook reference. The suggested trial there, a second contributor arriving before the merge, does not expose the problem. A task started after the merge would.
- **Related omission:** The section does not mention that the generated gates compare against local main (`rust_project(checker, "main")`). With a stale local main, the `rebased` gate can pass a branch that is behind the host. Setup covers this under adopting an existing workspace.
- **Repair:** In the replacement section, ask how the next task obtains the host's current base, and point to the gates base. Building a fetch into the default worktree command would be worse, because local main can legitimately be ahead of a remote or have none.

### 2. The methods do not lead to Contribute before final review
**Demonstrated discoverability gap. The consequence is a risk.**

- **Where:** `implement.md` says "Run applicable project checks before independent review" and links only to Review. `review.md` ends with "Follow project integration requirements", with no link. In the bundle and this edition, no method links to Contribute. The routes are its AGENTS.md catalog line, `setup.md`, `handbook.md` and, here, the last line of the guide's Git section.
- **Case:** A maintainer follows Implement into Review and requests final review without checking the base. That is the ordering mistake Contribute's opening paragraph exists to prevent.
- **What limits it:** The catalog description names the right occasion, "preparing a contribution for independent review or integration". This project's guide also requires a rebase before review. Adopters on the defaults have only the catalog line at that moment.
- **Repair:** Link Contribute from the sentence in Implement, and from "Judge findings and readiness" in Review.

### 3. The reason for omitting `--delete-branch` was lost
**Demonstrated loss of knowledge, low to moderate consequence.**

- **Where:** The parent's guide annotated `gh pr merge <branch> --rebase` with "no `--delete-branch`". It explained that what `gh` does in a feature worktree while the main checkout holds main is unmeasured.
- **Now:** The new `integration.md` drops the comment. A search of the whole revision finds no other mention of `delete-branch`.
- **Consequence:** The new text says to keep cleanup separate so that the worktree stays available. That gives a general reason, but it does not warn against this specific and tempting flag. A maintainer could add it as a harmless shortcut.
- **Repair:** Restore one sentence beside the merge command, or in `design@knowledge-architect@rebase-merge-alone`.

### 4. The merge confirmation command breaks when copied
**Demonstrated by reading, low consequence.**

- **Where:** "Confirm the result and retire the branch" in this project's `integration.md`. The inline code is split across lines after `--json`, before `state,headRefOid,mergeCommit`.
- **Consequence:** Rendered Markdown joins the lines. An agent reading the raw file and copying it gets `--json` without its fields, then a second line the shell treats as a command. It fails visibly, so the cost is a retry.
- **Repair:** Put it in a fenced block on one line.

### 5. Material about the merge decision now sits under cleanup
**Readability defect, low consequence.**

- **Where:** The bullets closing the same section.
- **Problem:** The bullet explaining why the check `check` is read, and why a `platforms.yml` run is no merge verdict, now follows worktree and branch removal. It belongs with the merge predicate. The required post-merge read of `platforms.yml` also comes after the apparent end of the task, so a sequential reader could stop early.
- **Repair:** Move the first bullet beside the predicate, and give the post-merge read its own step before retirement.

### 6. An open issue still cites the removed guide points
**Demonstrated, low consequence.**

- **Where:** `tools/xtask/docs/open-issues/the-merge-predicate-has-no-command.md`.
- **Problem:** The commit updated the Context paragraph. The later paragraph still refers to "the root's points 4 and 5", "the watch of point 4" and "point 5's read". The opening still places the predicate in the root `CLAUDE.md`. Those points no longer exist in the guide.
- **Not affected:** `the-platforms-run-starts-only-once-the-review-is-done.md` uses similar numbers but ties them to an older revision, so it can stand.

## What an adopter gets from the defaults

- **Coherence:** The parts agree with each other. Worktrees start at local main, ancestry is checked against local main, the scaffolded gates use `main`, and integration is a fast-forward to a named verified revision.
- **Main moving during review:** This is handled. Ancestry is checked again, `--ff-only` refuses if main advances in between, and the text returns the reader to preparation and reassessment.
- **Multiple clones:** The limit is stated in AGENTS.md before editing, and again in Contribute and Setup.
- **Authority:** The defaults assume no permission to merge or publish. Contribute asks the reader to establish it.
- **Documentation-only installation:** The gates command is qualified by "With the standard Rust setup", and Setup says the gates are absent. An unignored `target/` makes the worktree command refuse, naming the rule to add. The adopter still has to choose a verification command. Suggesting `{{command}} check` as a minimum would help, but this is an improvement and not a defect.
- **CI:** I suspected a scaffolded pull-request workflow would contradict local integration. It does not, because `init` deliberately writes no CI workflow.

## What this project receives

- **Replacement:** The published Contribute contains the hosted text with none of the default local instructions. The shared responsibilities remain above it.
- **Move from the guide:** Review, pull request, CI watch, merge predicate and platform check all survived. The rule on empty commits and branch SHAs moved to point 1, where authors need it earlier. Finding 3 is the only substantive loss I found.
- **Starting point:** The refresh instruction precedes the worktree command in AGENTS.md. It stops for investigation if local and remote main differ.
- **Cleanup:** It checks the merged head before deletion and explains why `git branch -d` may refuse after a rebase merge.
- **Authority:** Standing permission to integrate is kept distinct from publication.

## Other challenges the work withstood

- **Misspelled replacement:** An unknown name is an error, so a typo cannot silently restore local integration. The new test covers replacing a private fragment, empty text and references across scopes.
- **Upgrades:** A hosted project that regenerates without a replacement would receive local integration instructions. The changelog and Setup both warn about this beforehand. No tool detects it, so it remains a disclosed risk.

## Gaps in coverage

I did not generate an edition, run the tests, create a sample project or exercise GitHub. I did not check the long `gh` watch commands beyond confirming that they were carried over, apart from the wording of the conflict message.
