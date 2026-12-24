# How `klarch init` and `klarch new-component` came to do what they do

Question: how did the two commands come to do what they do? What did people adopting the tool struggle
with, and what did the owner want setup to decide or leave to an agent?

Checkout: slot 15 at 767ec17aa. Written 24 December 2026. I opened the current subjects last.

## 0. What to rely on

1. **The owner had one use in mind: create the project alone, before the first agent session.** "the main use for me was
   to create the project with the installed skills myself **before** starting an agentic session, which otherwise would not have
   access to the skills the standard way." It is the best reason for the command, and creating-projects.md does not give it.
2. **Following `cargo init` is the owner's reason, and they asked for it to be kept.** It is hedged ("as much as possible", "probably").
3. **Only one real project was ever started with `init`, ventus.** It showed two real difficulties. The Rust
   tools were missing, and the gates compared with an `origin/main` that did not exist. Both defaults changed three weeks later, for reasons
   argued without citing ventus.
4. **Most refusals come from reviewers' constructed cases.** I found no user behind them. One refusal is met often here, by our own agents, and
   its message leaves out the option that gets past it (section 5).
5. **The owner wants setup to teach rather than handle cases.** Requirements on the environment, conflicts with
   other files, CI and recovering old knowledge are left to the project and its agent.
6. The text on the reserved prefix describes a problem that is gone. The text on the extension hook omits an open issue in thaum.

## 1. Sources and their limits

- The conversation that designed `init` (20 or 21 October 2026) is no longer on this machine. The oldest Claude Code session kept starts on
  23 November. The owner's words survive as quotations in the deleted spec, docs/plans/specs/init-and-new-component.md.
  An agent selected them, and a transcript reviewer checked them against the session before the merge (7bbd6487b).
  Read the last version with `git show 32a0ab418^:docs/plans/specs/init-and-new-component.md`. I cite it as **spec**.
- Later words come from transcripts, cited by session and line. **codex** is codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42, **c751** is c751a0e2,
  **ventus** is 35b6d2b1.
- I also read the commits, the two retrospectives of 21 October, those of ventus and thaum on moving to a new version, the review reports under docs/plans, and
  the repositories thaum, rootpoint and ventus.
- uses.py, beside this report, counts invocations in Claude Code transcripts by pattern. Its numbers are approximate and leave out Codex.

## 2. Timeline

| Date | What happened | Evidence |
| --- | --- | --- |
| 2 October | thaum adopts 0.1.0 by replacing its own checker. The owner states what setup is for (section 7) | thaum c69b01d0, e316e15f2 |
| 4 October | Trial: an agent adopts 0.2.0 on rust-lang/log from the documentation alone and has to guess five times | d7b13a9ef and its parent |
| 20 October | rootpoint is set up by hand, 28 files besides the installed ones | rootpoint 0593d5f |
| 21 October | `init`, `new-component` and `init --rust` designed, built and merged as PR 14 | d3ec0432a to d89ba06b8 |
| 1 November | Released in 0.9.0. No Rust project may use a local install instead of the maintenance crate any more | tag, 5a53f951d |
| 30 November | ventus is started with `init`, version 0.10.0 | ventus ed6f184, session L6 to L756 |
| 1 December | The owner agrees to remove setup without Rust | fcf62d6f L2494, L2511 |
| 17 December | The installer goes. `init` writes AGENTS.md, and `setup --migrate` appears | df8bcd6f9, 477f2fbd4, a9dec4138 |
| 21 December | Rust by default, `--docs-only`, new repositories on `main`, gates against local `main`, components need a description | 3f8e66cf7, 19f491efc |
| 23 December | `setup --migrate` removed again after six days | db47cf250 |
| 24 December | The crate `create` moves into `cli` | 767ec17aa |

That rootpoint's setup by hand prompted the request of the next day is my inference. Nobody says so.

## 3. What the owner asked for, and why

The opening request (spec, arg-1): "it would create an empty project with a minimal knowledge-architect.toml, and the installed workflow, + a
CLAUDE.md holding the link to primer, + the mandatory content and directories under docs." "Maybe it should ask for confirmation before writing all these files".
They also proposed "a basic Cargo.toml, .cargo/config.toml, even tools/xtask possibly" and said "we could provide a command to create a component from scratch too".

On the use, after the passage quoted in section 0: "An agent could still need it to init another project from an existing one, but this is not really the point and
would rarely happen. I would run the init from a global user scope install of the klarch binary that I did myself." Repeated on 5 December: "I
already install klarch at user scope on my machines, because it is the only way that makes sense to use klarch init to start a new project that
follows it." (7a1532b1 L600)

**A request to record.** On 13 December the owner discussed which reasons deserve recording: "If the reason is that we chose a name to mimic how another tool names its command
(such as our klarch init mimicking cargo init iirc), then that reason is likely worth recording. This was just an example, the scope is more than just naming commands
obviously." (15b9dba3 L10694). Just before, they say that a command's name alone needs no reason.

## 4. Behaviour by behaviour

"Batch" means a short yes to a list of proposals.

| Behaviour | Whose reason | Who had the problem | Cost since |
| --- | --- | --- | --- |
| Named `init`, not `bootstrap` | Session proposed. Owner: "agreed that init is a better name". On 21 October they gave the attribution little weight and named following cargo as what matters (d89ba06b8) | Nobody | None |
| PATH and name as in cargo | Same | Nobody | None |
| No confirmation | Owner first suggested one. Then: "your argument hold. I think it is important to match usage habits of cargo init, does it not ask for a confirmation ?" Measured: it asks none | Nobody. The argument is that an agent has no terminal | None |
| Keep existing documents | Session proposed. Owner: "it can serve an existing project that I would want to migrate for example." | No real project has used `init` this way yet | Many refusals (section 5) |
| `git init` in a new or empty directory | Owner: "If cargo init does it too, we can follow the same model. It is probably best to mimic cargo init as much as possible." | Nobody | None |
| Refuse a directory with files outside Git | The owner's worry: "Running it accidentaly in a non git place would require manual cleanup, which can be quite a bit messy IMO. Maybe it can just error out if ran from a place that is not a git repo root." They chose the present rule among two ("Q5: B") after the session measured cargo | Nobody has reported a mistaken run | None in real use. The one refusal I found was a deliberate trial today |
| No CI | Owner: "Q3: no." The host argument is the session's. Later, in their own words, "setting up CI from the start is bothersome" (codex L76153) | ventus wanted CI and took it from the setup skill | Section 8 |
| No extension hook | A session closed it too early. Then a batch with a note: "a project with an extension would not need to run `klarch init` anyway" | thaum's binary offers `init` and it always exits 1 there | An open issue in thaum |
| `--command` | Batch (D5). Its first case, extension binaries, was taken away by D4 the same day | Nobody. About five uses, all in trials | Small |
| `--vcs` | From cargo. Only `git` and `none` | Our agents need `--vcs git` for trials, about 37 uses. `none` about 9, one of them for ventus | None |
| Edit the manifest and keep comments | Batch. The `toml` crate drops comments, and thaum's and rootpoint's manifests are full of them | Not met, prevented | None |
| Refuse `Cargo.toml` at or above PATH | Batch. Merging into a workspace "is a separate design" | One agent worked around it for ventus | Open issue, no request so far |
| Rust by default | **Owner's own idea**, 21 December (section 6) | ventus | Breaking change, in the changelog |
| New repositories on `main`, gates on local `main` | Agent proposed after trying it. Owner agreed (Q938, Q939) | rootpoint and ventus | None |
| A description for each component | Owner agreed, "yes I think this is right" (Q896), for the project map | Not about creation | A hazard, repaired (section 5) |
| Refuse names with our prefix | Session's, for an installer that deleted by prefix | Nobody | Dropped 17 December with the installer |

The owner first asked for a refusal outside a repository root, and nobody returned to it after correcting the premise. The transcript reviewer noticed, it became D3, and the owner
accepted it in "All five defaults accepted". So that guard lost by an explicit but light agreement. The argument against it is the session's. A project in a subdirectory of a repository
passes the check.

### `new-component`

- Owner: "component-command: agreed. Indeed, the issue is about content and scope of a component, not just basic structure." So the
  command makes files, and what belongs in a component stays with people and agents.
- It is used for real work. `mutate`, `git`, `model`, `cli` and `history` here were created with it, and `crates/protocol` in ventus (d7a1575b).
- It ended refused over staged changes, with a message about a partial commit nobody had made. A reviewer found it, and 1c350cf45 repaired the message.
- The refusal to run over an incomplete project had a trigger to reopen it if a user was ever blocked. None was reported. The trigger was deleted in a general clean-up on
  24 October (2ad7d3d90) for lack of references, not because the question was judged.
- Its starting sentence "No entry yet" survived in a register with four issues (open issue).

## 5. Where the refusals come from

Two adversarial reviewers on 21 October, then a second review, found about twenty cases by constructing them (32a0ab418, bd3a878f7). Symlinks, a FIFO on which a run hung,
overlapping destinations, `GIT_DIR` set, a closed stdout, a PATH inside `.git`, Windows line endings, a byte order mark. Reproduced, but nobody had met them. Others followed in November and December.

- **Hard links** (eb5dfa2ad, 17 December). "Initialization appended ignore rules to an unrelated hard-linked file in a disposable project." Constructed too.
  It is the only ground of the subject on replaced input. That Cargo builds or tools create such links on a .gitignore or a manifest is not shown.
- **The ordering rule** (every refusal before the first write) has practical value. A half-made project was refused by `init` and could
  not be completed by `check --fix`, as a reviewer reproduced with a closed stdout.
- **A file lost.** The old installer inside `init` deleted a file with our prefix, silently, outside a repository. A reviewer built the case. The owner accepted on 6 November that it met
  the agreed trigger for reopening the Git rule (35db20df3). The code was not changed then, and the cause went with the installer in December.
- **A description taken for a path** (codex L74795). After descriptions became mandatory, `init --component svc proj` would have created the project in the current directory. A review caught it before release.

The owner limits this kind of guard, in a neighbouring case. About a migration that removes generated listings: "you know overwriting or deleting one of the files in question automatically is not such a
big thinb to guard, they are in git history" (codex L66366). This was about committed files only.

### The refusal that people here do meet

`init` refuses a directory that Git ignores. Eleven of our own agent sessions show it between 21 and 23 December. Some may have provoked it on purpose. Their scratch directories lie in the ignored pool. The message says
"remove the ignore rule, or choose another place". Neither is what they need. `--vcs git` works, and the message does not say so. I tried both today:

    klarch init t1 --docs-only             # exit 2, "git ignores ..., so the check would read none of the files"
    klarch init t2 --docs-only --vcs git   # exit 0, PASSED, t2 is its own repository

It contributed to two accidents on 22 and 23 December. `init` refused, the following `cd` failed, and `git add -A` acted on the owner's
main checkout (docs/plans/native-delegation/material/review/trial-record.md, finding 1). Nothing was lost because that checkout was clean. I infer from the directories that this was the refusal.

## 6. What real projects met

**The trial on rust-lang/log, 4 October.** The agent reached a passing check. It had to guess about a single crate without a workspace, the skill prefix, a finding in an existing file, ignoring the
install directory, and an unexplained output line. The owner said setup "is not really meant to run without a project owner" and that this trial ran without one "by necessity". The
session first turned that into "setup stops without an owner", and the owner had it removed (719428319). They also ruled to recommend the workspace, which keeps the gates.

**rootpoint, 20 October.** Everything by hand, just before the command existed. It set the gates to local `main`, "not `origin/main`: the
repository has no remote yet". The scaffold written the next day used `origin/main`.

**ventus, 30 November.** The owner ran `init`, committed "Init a project with knowledge-architect", then opened a session, as planned.

- The setup skill required the maintenance crate, which the owner's run had not created. The agent ran `klarch init --rust` in a scratch directory and copied the result in (L131). It worked in minutes.
- `cargo x gates` could not pass, since `origin/main` did not exist. The agent reported it twice and waited for the owner to push (L131, L688, L690).
- CI, the prefix and two policies were taken as defaults the owner did not object to.
- The owner's effort went into goals. Three rounds of review and 39 numbered questions came first. `init` had no part in that.

**Rust by default.** On 21 December the owner wrote, about goals and without naming ventus: "Under that I wonder how much sense there is in having init write xtask and other rust related stuff only with the
--rust option. At least I'd consider inverting the behaviors, default becoming Rust." (codex L75873). The agent proposed `--docs-only` and refused to switch silently, since "Someone
could reasonably conclude that a successful initialisation means all the ordinary development capabilities are available" (L75971, Q925). The owner: "q925 agreed on that shape". The agent then
reproduced the missing `origin/main`, a repository starting on `trunk`, and a second branch passing the check although local `main` had moved.

**Existing Rust workspace.** Nobody has asked for the tools to be merged into one. thaum already had its own. The open issue has waited since October for a first request.

**Moving to a new version** was much harder than starting. None of it involves `init`.

| Case | What happened |
| --- | --- |
| ventus to 0.11.0 | Moving plans into directories was done with `sed` and a script. Text of the changelog left open what belongs in the same commit |
| thaum to 0.12.0 | Its binary has an extension and did not compile at the new version, so neither `klarch changelog` nor `klarch worktree` could run when needed. The session cut the changelog out with `awk` and made the worktree by hand (pending retrospective, W5, W6, C2) |
| Trials from 0.12.0, 23 December | Following the changelog in order left `generate` refusing and 233 findings about old files. Deleting CLAUDE.md first led to advice to write it again (migrate-general.md, block-general.md) |

The first two are real. In the third, fresh reviewers used a project they had created with 0.12.0. No real project has moved to the new layout yet, apart from this one.

## 7. What the owner wants setup to do, and to leave alone

| Subject | Owner's words | Source |
| --- | --- | --- |
| Purpose | "Part of my intent with this set-up skill is to facilitate/automate setting up new projects that uses knowledge-architect and have a similar layout and QA tools as thaum … it promotes setting up various QA tools, with recommended shapes that have been proven useful and synergize well in particular with knowledge-architect itself" (the ellipsis is in the source) | e316e15f2, docs/plans/v0-1-extraction.md |
| Conditional tools | On the linter and CI: "I would make those conditional on the project, not drop the items that not every project has" | same |
| Environment | "Per our usual assumptions, we expect projects to provide an environment in which our workflow can function, and we teach what is required in the setup skill. Rather than try to cover for all cases and bloat out instructions." | c751 L645 |
| Prerequisites of the procedures (first commit, ignored `target/`, gates) | "yes this is setup" | codex L76501, Q944 |
| Conflicts with other files | "Setup can also teach about potential conflicts that could plausibly happen with different things than v.0.13, such as a Claude.md existing, which should be removed and moved to agents.md." | c751 L849 |
| Conflicts with our old version | "Everything that is related to a potential conflict with what we shipped in v0.12 should not be handled by code or instructions in shipped methods and roles, instead it should be reached in changelogs." | c751 L782 |
| Recovering old knowledge | "Q20 helping a project recover is out of scope. This is far too hard to "provide". The point was to leave such a task to the responsibility of a project that wants to adopt klarch. Adopting the workflow itself is what is easy." The goal of accessible adoption, written later, lets a team recover knowledge while it already applies the methods | codex L27730 |
| Migration | "For a variety of migration items you can rely on migration by hand of the projects, we do not need to provide automated migration for everything, this should stay exceptional case" and "agents in consumer projects are able to fix findings of the checker easily" | codex L68841, L68870 |
| CI | "I think we should still ship knowledge about how to setup CI in our references though. Based on our own shape." and "This can be parked for now though" | codex L75980 |
| Local integration as the default | "1. in a new project there would often be a single contributor. 2. setting up CI from the start is bothersome." | codex L76153 |
| Projects without Rust | "no longer something we officially support and cater to in anyway. A consumer is free to do it at its own risk" | c2ce8874 L2745 |
| The form of the guide | "some of the content of our current methods might actually belong to references. Such as what the setup skill held." | codex L41747 |

**Setup is not finished in their view.** On 21 December: "I'd like to return to the other methods of the project: mainly setup and audit, and then the smaller ones." (codex L89641). The plan
`plan@plans@engineering-knowledge` still lists setup as item 5, awaiting discussion. A design text should not present the present guide as settled.

**Who owns files at adoption.** On 15 December the session proposed generated directories owned whole, and that adoption "must preserve pre-existing authored files". The owner: "agreed on the
ownership policy proposal" (codex L772, L781). They were "not very worried about" the prefix (L745). The two directories for our agents are their choice too: "yes I think this is cleaner" (Q1462).
`setup --migrate` was an agent's elaboration. Its removal follows the owner's rule on the old version (Q1469).

## 8. Things nobody weighed

- What `init` should do for an existing project that has documents of its own. The owner gave migration as an example. The refusals for each file are the agents'.
- Whether `new-component` should refuse over an incomplete project. It follows a general rule for writers.
- Whether the maintenance crate belongs in `xtask/` or `tools/xtask/`. The owner named `tools/xtask` in the request, and rootpoint and this repository use it. The spec chose `xtask/` without comment. In ventus the owner said "keep
  xtask at the root. My usual practice is to put in crates/ only the published crates of the proejct" (d7a1575b L843), against moving it into crates/.
- How an adopter finds the tested CI example. Since the setup skill went, scaffold/ci.yml sits in our source and no shipped page names it. ventus had taken its CI from that skill.
- Whether the preflight checks of `setup` still serve a need. Nested repositories and private destinations mattered when it moved machine data (477f2fbd4). That move is gone.

## 9. What was learned about external tools

| Finding | Conditions |
| --- | --- |
| `cargo init` asks nothing. In a non-empty directory outside a repository it runs `git init`, writes .gitignore and keeps files. In a subdirectory of a repository it creates neither. Over its own package it refuses, exit 101. It appends `/target` under `# Added by cargo` | cargo 1.98.0, stdin from /dev/null, scratch directories (spec, "What the work is") |
| `cargo init` resolves `link/../x` in two ways in one run and fails, leaving an empty directory | cargo 1.99.1, in the open issue on `..` |
| `toml`'s `Table` drops comments. `toml_edit` keeps them, but lost a byte order mark and rewrote mixed line endings, so the tool splices only the array | Versions not recorded, bd3a878f7 |
| Git gives a pre-commit hook `GIT_INDEX_FILE` but not `GIT_DIR`, except in a linked worktree | Git 2.43.0 and 2.53.0, bd3a878f7 and 9be9bdb00 |
| Cargo prefers a legacy `.cargo/config` beside `config.toml`, so the aliases are not found | In the open issue on ignored destinations, version not recorded |
| A `Cargo.toml` above PATH whose `members` glob covers PATH breaks with two workspace roots | bd3a878f7, constructed |

**The scaffold test.** Accepted in the default suite below 60 seconds on the owner's machine (D2). It took 36 to 42 seconds then. On CI it was the slowest test at 54 to 57 seconds on 14 December.
The owner: "I hardly see a way to improve on that tbh. Except running it only at release" (79378b66 L2556). They left it. On 10 December it stopped every merge because crates.io had withdrawn a `serde` version (1d592f32e).

## 10. The current subjects, argument by argument

| Subject in creating-projects.md | Support |
| --- | --- |
| `init-command` | The owner's use before a session is missing. Exact ignore rules, "portable": agent, from a reviewer's nested ignore rule. The cost by hand is real (rootpoint, and 10 files measured). Rival `check --fix`: session's, sound. "Ask at adoption and again when revisiting goals": agent's, implements an agreed proposal |
| `init-follows-cargo-init` | Supported by the owner's words. The text drops the hedge "probably", and does not name the owner |
| `init-name-and-path` | Supported. Could merge with the previous one |
| `init-declares-the-command` | Batch only. The example, a script in the project's tree, was found after the original case fell. No user |
| `init-refuses-the-installer-s-prefix` | The problem is gone. Drop |
| `init-asks-no-confirmation` | Owner accepted the argument. The list of refusals comes from constructed cases |
| `init-keeps-existing-files` | "the owner reported an existing project the owner would migrate" is firmer than "that I would want to migrate for example". The refusal of an occupied reading copy is an agent's |
| `init-runs-git-init` | The measured `git clean` argument is the session's, and the owner chose with it in view. Their own worry about a messy clean-up is absent. "refuses a legal layout" supported by a measurement. Initial branch `main`: agreed, Q938 |
| `component-command` | Division between files and content: owner. Reserved paths: agents, partly from real deletion by the generator (reviews of 23 December) |
| `component-manifest-edit` | Supported by the crate's behaviour and real manifests with comments |
| `rust-scaffold` | Default and `--docs-only`: owner. Local `main`: agreed, and met by two real projects, which the text does not say. Refusals at or above PATH: session's |
| `init-writes-no-ci-workflow` | "assumes a host" is the session's reason. The owner's is that CI at the start is bothersome |
| `init-has-no-extension-hook` | Owner's note supported. The text should mention thaum's issue |
| `setup-ownership` | Supported (Q1462, Q1469, the owner's rule on the old version). The list of refusals is agents' |
| `replace-input` | One constructed case. The advice on syncing a directory has no incident that I found |

## 11. Open issues

| Issue | Does the concern hold, and where from |
| --- | --- |
| `init-accepts-a-destination-git-ignores` | Constructed. Same area as section 5, where the message is the practical problem |
| `init-rust-into-an-existing-cargo-workspace` | Holds. No request yet. Its text still names `--rust`, which is gone |
| `a-component-in-a-harness-directory-is-accepted` | Constructed. Never tried with a harness |
| `init-and-new-component-read-a-path-by-the-machine-s-disk` | Read in code, never run on macOS or Windows |
| `init-folds-dotdot-after-a-symlink` | Constructed. No user |
| `init-bundles-three-decisions` | About our own record. Answer it in the rewrite and close it |
| `a-new-register-home-still-says-no-entry-yet-after-its-first-entry` | Met once in real use, the Git component |

## 12. What I could not establish

- The full design conversation of October. Reasons the spec did not quote are lost.
- Whether anyone outside these projects uses `init`. No report exists.
- Whether anyone ever ran `init` by mistake in a wrong directory. None is recorded.
- I did not read every line of the Codex session, which has 70,000. I searched it by terms and read around the matches.

## 13. Questions only the owner can answer

1. **Should the message for an ignored directory name `--vcs git`?** I would do it. It needs no decision unless creating a nested repository there is unwelcome.
2. **Should `--command` stay?** Nobody needed it in two months. I would drop it, and let a project edit the one line in its manifest.
3. **Should thaum's binary keep offering an `init` that always fails its own check?** You said a project with an extension would not need it. I would keep the design and let thaum refuse the command.
4. **May the scaffold test run only at releases?** You thought of it on 14 December. I would keep it in every CI run while it takes under a minute, since it is the only test of what a new project receives.
