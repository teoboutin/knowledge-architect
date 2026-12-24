The Rust assembly change is sound, and the default local workflow works. I found no blocking defect in the default. The hosted side has two consequential gaps, one an omission and one caused by this change. There is also one broken knowledge route and two smaller points.

## Findings

**1. The hosted procedure never refreshes local main, but entry now starts every task from it. (Important)**
- **Where:** `AGENTS.md` ("Before editing") says to run `worktree feature <branch> --at main`. After the merge, `.knowledge-architect/handbook-src/integration.md` removes the worktree and the remote branch, but never updates local main.
- **Evidence:** I simulated a rebase merge landing on a remote in a scratch repository, then followed the text.
  - Local main stayed behind origin/main.
  - The next feature worktree started without the change that had just merged.
- **Consequence:** A contributor investigates, designs and edits against outdated code and records. They find out only at the rebase before final review.
- **Lost grounds:** The v0.12.0 primer ran `git pull --ff-only` in the main checkout both before starting a task and after a remote merge. The omission after the merge predates this diff, but the diff now names local main as the base. The plan says a hosted project "may choose to refresh its starting point", and this project's text makes no such choice.
- **Suggested fix:** Fast-forward local main after confirming the merge. That doesn't cover merges made by others, so also refresh before starting. That needs a `concurrent-work` replacement here or an instruction in the project introduction.

**2. The hosted procedure relies on a local branch cleanup it never describes. (Moderate, already missing at da8bec142)**
- **Where:** The merge block says there is no `--delete-branch` because "the exit deletes the local branch". No such exit exists in the delivered text.
- **Evidence:** In the same simulation:
  - The local branch survived.
  - Reusing its name for a new worktree failed with exit 2.
  - `git branch -d` refused with "not fully merged", because the rebase merge changed the commit IDs.
- **Why it matters here:** The plan (Q934) includes retiring the local branch. A reader who borrows `-d` from the default procedure will be stopped.
- **Suggested fix:** Confirm the merged head was the local head, then use `git branch -D`. Keep the reason with it, as v0.12.0 did.

**3. Commit-writing rules moved to a method read after the commits exist. (Moderate, caused by this change)**
- **Where:** Two rules left `guide.md` for Contribute:
  - Never cite the SHA of a commit on your own branch.
  - A record carried only by a commit message must ride on a commit that changes a file.
- **Consequence:** Contribute's trigger is "when preparing a contribution for independent review or integration". Reviewers are also affected, because the `standards` addition sends them to `guide.md` only.
- **Severity:** `cargo klarch commits` catches the SHA case. I found no obvious check for the empty commit in the checker source, and GitHub silently drops such a commit along with its record.
- **Suggested fix:** Put both rules back under point 1 of the guide. Alternatively, leave a cue there and add Contribute to the `standards` addition.

**4. Design and issue records point to guide sections that no longer exist. (Moderate)**
- `docs/design/reaching-main.md:231` and `:257` cite `guide.md` points 4 and 5, and line 17 cites its merge predicate. All three moved to Contribute.
- `tools/xtask/docs/open-issues/the-merge-predicate-has-no-command.md` and `.knowledge-architect/open-issues/the-root-git-section-restates-its-heads-in-more-than-one-sentence.md` have the same problem.
- The file citations still resolve, so the checker is unlikely to notice. Point them at `handbook-src/integration.md`, the editable source.

**5. Upgrading projects aren't prompted to check the new default. (Minor)**
- After upgrading, a project that merges through a host receives "fast-forward local main" in Contribute until it adds a replacement.
- "Check the contribution procedures" sits under "Choose a starting point" in setup, and "Upgrade deliberately" doesn't mention it. The changelog states the default but not this conflict.
- One sentence in each place would cover it.

**6. The replacement error names the wrong source. (Nit)**
- A misspelled key gives `bundled handbook: .knowledge-architect/handbook-src/methodology.toml: intergration is not a replaceable procedure`. The path is right, but the prefix blames the bundle.

## What held up
- **Default workflow, run in a scratch project:**
  - `init` created main even with Git's default branch set to `trunk`.
  - Two worktrees ran side by side. The second fast-forward was refused after the first landed, then succeeded after a rebase.
  - Worktree removal and `git branch -d` both worked.
- **Assembly:**
  - Replacing `integration` works, including the command and link substitutions.
  - Unknown keys, bad links and undeclared files are all rejected.
  - Reading the code, private fragments stay separate, and additions still apply after replacements.
- **Preservation:**
  - The old guide points 4 and 5 moved almost word for word, with only cross-references and headings changed.
  - The generated Contribute page matches its sources.
  - The conditional warning about separate clones correctly stays outside the replaceable text.
- **Documentation-only projects:** The worktree command refuses until `/target/` is ignored, as setup now explains.

## Not covered
- I ran no gates, tests or `klarch check`, as you asked, and did not run `x gates --merge-ready` in the scaffolded project.
- I used the existing release binary, which was built after the source edits and contains the new text.
- I did not run any real GitHub commands, the CI watch or a failed push.
- I did not test replacing `concurrent-work`, or how the methods behave with an actual agent.
- I removed the scratch repositories and did not edit the worktree.

**Before final review,** fix 1 to 4. Findings 1 and 2 can share one "after the merge" edit.
