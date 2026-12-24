# What removing `legacy-records` before 0.13 would change

Base: 767ec17aa (record-migration). Tried on 24 December 2026, Linux, debug builds.
"Setting" is that commit unchanged. "Patch" is `removal.patch` applied to it.

## The question I was given

What would removing the setting before 0.13 change for us and for projects upgrading from 0.12 (Q1480)?
Make the removal as an experiment, upgrade a realistic project of 0.12 with and without it, squash and run
`commits`, say what `check` tells someone who skips the changelog, what it should say about old
rejected.md and tripwires.md, and what `klarch migration` can still do.

## Answer

**The removal works, provided `check` changes with it.** I recommend it before 0.13, in the form of the patch.

- Deleting the setting alone would make upgrades worse. Each old rejected or tripwire entry stops `check` in phase 3,
  which hides every broken citation, and `generate` refuses. In the trial 40 entries did that until the last was gone.
- The patch reports each old home as one finding that hides nothing. One run then lists the homes,
  the citations into them, old issues, missing headings and everything else. `generate` and `show` work.
- `commits` on the squashed commit behaves the same with and without the setting. The worry in the issue
  about the parent does not hold (section 3).
- No release has the setting. It is absent from v0.12.0. Removing it now costs adopters nothing. Removing it after 0.13 means
  another breaking change for whoever turned it on.

**What is lost:** a project can no longer pass `check` with its old record still there. With the setting the trial
project passed after the layout had changed, with 40 rejected and tripwire entries, their citations and 95 subjects without a heading left to do.
Without it main stays on 0.12, or its CI is red, until the whole record is done. That fits the long branch the owner recommends.
It is a real cost for a project that cannot keep such a branch open.

## 1. What to decide

| Choice | For upgrading projects | For us |
| --- | --- | --- |
| **Remove now, with the patch** (recommended) | One format. `check` is the work list. No green stop halfway. | About 1,000 fewer lines of Rust source. The changelog text on migration has to be right, since no mode softens it. |
| Remove now, without changing `check` | Old entries hide all citation problems and block `generate`. | Do not do this. |
| Keep it in 0.13, remove later | A green stop halfway. The changelog has to explain a mode we do not recommend. | A second migration entry. A manifest that still has the key fails to parse in the version that drops it. |

Question for the owner: **is it acceptable that a project cannot merge a half-migrated record with a green `check`?** The rest follows.

## 2. The removal, tried

`removal.patch` applies to 767ec17aa. The slot holds the same change, staged and not committed.
With it the workspace tests pass (1785), clippy and rustdoc are clean with warnings denied, and `check` on this repository gives
169 findings, all missing headings, the number it gives at HEAD without the patch.

Lines added and removed: Rust source 209 / 1210 (some tests inside source files counted there), test files 399 / 1553,
documents 160 / 376. 28 tests go and 2 come.

### What disappears

- The key, its reading in the manifest and `Manifest::parse_upgrade_parent`.
- The registers `rejected` and `tripwire`, the older issue kinds, and the check of Summary and Details with its subsections.
- The finding on a rejected entry nobody cites. A home that is still there is now a finding as a whole.
- `klarch migration` without a subcommand, with its inventory and `--staged`.
- `klarch tripwires`. It could never list anything again.
- Two issues, on retiring the setting and on whether a pass should mention it.

### What must stay

- **The names `rejected` and `tripwire` stay reserved**, or an old citation becomes silent or finds something unrelated.
- `klarch migration registers`. It never depended on the setting.
- The reserved path of a register's index.md, now always reported.
- The reader for Claude files installed by 0.12. It is separate, and I left it alone. The issue asked
  whether any adopter keeps that installation after converting the layout. I did not settle that.

### What depended on it unexpectedly

- `audit_inventory` in Query had no caller but its tests, and half of it read the two old registers. The patch deletes it with
  its design page. Its record called keeping it an open question, so mention this to the owner.
- `Record::guards`, `Record::guarding` and `cited_within` served only these registers. They are public, so the
  changelogs of `model`, `check` and `query` need the entries that the patch drafts.
- The rules for heading registers at level 2 were tested only through `tripwire`. `goal` is now the only built-in
  heading register. The patch tests those rules on registers a project declares. Do not just delete these tests.
- Several fixtures carried an empty rejected.md or tripwires.md. **So do real projects**, since 0.12 required both homes in
  every component. The message must make sense for an empty file.
- The key on main. A tool without the setting cannot read a tree that has it. See section 4.

## 3. The upgrade, tried

**The project** (`old/`, built by `scripts/make-old.sh` and `scripts/prune.py`). It is a cut of this repository at v0.12.0: the root with
three components, 103 files walked, 95 decisions, 37 rejected designs, 3 tripwires, one principles file, goals, issues, grounding, a milestone and
Rust sources with citations. I added a location that carries `tripwire`. It passes `check` of 0.12.0.
Citations to parts I cut became words.

**The upgrade** (`scripts/upgrade.py`, `scripts/run.sh`) follows the changelog entries one at a time. It converts form by script and
judges no argument, so it says nothing about how long real recovery takes.
All three runs end in the same project content and pass. Only the generated handbook differs, where the patch changes its text.

| After this step | With the setting | Setting absent, today's code | Patch |
| --- | --- | --- | --- |
| Manifest, goals | stops in phase 2, 5 findings | same | same |
| Plans | phase 2, 3 | same | same |
| Design | phase 3, 29 | phase 3, 68 | phase 3, 28 |
| Principles | phase 3, 20 | phase 3, 59 | phase 3, 19 |
| Grounding | phase 3, 1 (a slug in CLAUDE.md) | phase 3, 40 | **complete run**, 195 |
| Handbook and leftovers | **passes** | phase 3, 40 | complete, 166 |
| Old pointers and headings | passes | phase 3, 40, `generate` refuses | complete, 50 |
| Rejected designs and tripwires moved | passes | passes | passes |

The setting gives nothing before the layout is converted. In all three columns the layout has to come first.
The 166 findings are 95 missing headings, 41 citations of retired entries, 21 old instruction pointers and 9 old homes.

### Squash, then `commits`

I made one commit of the final tree on top of the 0.12 commit (`scripts/squash.sh`, `scripts/parents.sh`).

| The message | With the setting | Patch |
| --- | --- | --- |
| Plain words | passes | passes |
| Cites a decision or a principle that survives | passes | passes |
| Cites a rejected design or a tripwire | fails | fails |
| Cites a decision the migration dropped | fails | fails |
| Cites an issue the migration closed | fails here, see below | fails here |

**Why the setting does not help.** `commits` reads the parent with old definitions only if the judged commit has the setting on
(crates/knowledge/check/src/commands/history.rs:423). The squashed commit has it off. When I turned it on in the final tree, `rejected` and `tripwire`
citations resolved, but a dropped decision still did not. The old `##slug` layout of design is never read, with or without the setting.

**The closed issue** fails because the parent's manifest is invalid today (its location names `tripwire`), so the parent
counts as none, silently. Without that location the citation resolves, in both versions. Another project on 0.12 has `[history] base`, which today's
parser refuses, so its parent would be unreadable too.

So the changelog has to say: **describe in words what the migration retired.** The patch does.
A project's recommended gates include `commits`, so its CI is red on the branch until the squash.

## 4. For our own branch

- `commits origin/main..HEAD` prints the same 26 failures and 6045 findings with both programs, apart from timing. Nothing on the branch uses the setting.
- main still has the key. If the first commit of the final series removes the key and also cites a subject it removes, the citation
  resolves today and fails after the removal. If the key leaves in an earlier commit, it resolves. I tried both on the trial project.
  566328a29 already removes the key alone. **Keep it as a separate first commit.**
- One commit per part (Q1492) means each commit but the last fails `check` on headings of parts not yet done. That is so with the setting off,
  whether or not it is removed. Our gates leave out `commits` (tools/xtask/src/gates.rs), so CI does not stop it. The plan's "run it on the
  final commits" cannot pass for them.
- After the removal `commits` cannot load the old commits of main that have the key.
- The parts still to migrate barely overlap with the patch: mainly crates/cli/README.md, its changelog and the tests in `testing`.

## 5. What `check` tells someone who skipped the changelog

| Situation | Today | With the patch |
| --- | --- | --- |
| Pin not moved | Refuses and gives the `klarch changelog` command. Good. | same |
| Pin moved, location names `tripwire` | "Remove this opt-in after migration, or enable legacy-records during the transition" | "remove `tripwire` from its registers. The next run says what to do with the entries, which have to be read before they are deleted" |
| Old rejected.md with entries | One finding per entry: "a slug is defined at the end of a heading ... move it there, or delete it". At the root it suggests the goals. | One finding per file, below |
| The same file once the ids are gone | **Passes.** The reasoning stays in a file nobody is sent to. | Still reported until the file is gone |
| Citation of an old entry | Hidden until the entries are gone, then "this register has retired" | Reported in the same run |

The messages in the patch:

> `docs/rejected.md` belongs to the `rejected` register, which has retired
> → read what it holds before you delete it. Where somebody could propose the design again, explain in the design subject it competed
> with why it was set aside, and keep the evidence. Drop an argument nobody can support. Then delete the file

> `docs/tripwires.md` belongs to the `tripwire` register, which has retired
> → read what it holds before you delete it. Where what it watches for could still happen, say in the design subject it guards what
> would show it and what to reconsider. Open an issue if somebody has to act. Then delete the file

It looks at docs/ of each component and at each location, for the file or the directory. A project that keeps
an unrelated docs/rejected.md would have to rename it.

Three messages mislead today and do not depend on the setting. The patch leaves them.

- Old plans: "`milestones` is no anchor ... rename the directory". I followed it. All milestones became one plan called `old-milestones`, and
  `check` then asked only about four .txt files. It should say to move each plan to its own directory.
- `[history] base`: a bare TOML error, "unknown field `base`, there are no fields". Nothing says it moved to `[project]`.
- Once the pin has moved, nothing in `check` points to the changelog.

## 6. What `klarch migration` can still do

`klarch migration registers [--apply]` still removes the committed generated indexes. It removed all five of the open-issues listings in every run.

The inventory goes. With the patch `check` gives homes, citations, issues, pointers and headings with their lines. Two things are lost:

- pointers grouped by target. `check` gives one finding per use.
- links to an old home before the file is deleted. Afterwards `check` reports them as broken.

**Version 0.12 has a better list than either.** Before the pin moves, `klarch tripwires` prints each tripwire with what it guards, and
`klarch show rejected@<component>@<id>` prints an entry with every place that cites it. I ran both. The drafted changelog starts with them.

## 7. Carrying it out

1. Apply `removal.patch`. Review the code and the deleted tests as usual. No one but me has read it.
2. Read the drafted entry "rejected designs and tripwires have no register of their own any more" in crates/cli/CHANGELOG.md. It holds the
   order of work, the branch, the squash and the plain message. Revise it with the lessons on invented arguments, and give it to the cold reader planned.
3. Edit the record with judgement. I rewrote `design@model@record-migration-window` and shortened the pages that cited it. Its id no longer fits its text.
4. Settle Q1480 in docs/plans/record-migration/README.md. The patch only redirects one citation there and two in the older plan.
5. Decide separately on the three messages of section 5.

## What I did not establish

- How a person or an agent fares with the changelog text. I wrote the script knowing the format.
- A project with an extension, one of several hundred files, Windows, an upgrade from 0.11 or earlier.
- The owner's own words on Q1480. I read the plan and the issue, not the discussion.

## Files, in this directory

`removal.patch`, `scripts/` (scripts named above, and the steps that made the patch), `logs/{plain,window,removed}/` (output after each step),
`logs/tests-full.txt`, `bin/` (0.12, setting, removed), `old/`, `plain/`, `window/`, `removed/`.
In `plain/`, `window/` and `removed/` I also closed one issue and dropped one decision by hand, to have something for a message to cite.
