# Set up knowledge-architect in a project

Use this when a project adopts knowledge-architect and when it moves to a newer version. Both bring new ways
of working to a project that has its own, so most of this page serves both.

%% See `design@methodology@setup-starts-from-the-project`.
You can do the technical part mostly by yourself, with the references below. The rest needs the owner, since only they know
what the project is for.

| Occasion | With the owner | By yourself |
| --- | --- | --- |
| Adoption | [The goals](#start-with-what-the-project-is-for), who decides what, and how the project's own instructions fit ours | Read [Install the tools](handbook:references/setup/tools.md) and do it, read [how the harness delivers the instructions](handbook:references/setup/harnesses.md) and get it to, try the result |
| Upgrade | What changes in how agents work, and where that meets the project's own instructions | [Move to the new version](#move-to-a-newer-version) and carry out its migration |

## Essential responsibilities

{{fragment:mandatory}}

- At adoption, discuss with the owner what the project is for. Leave a goal you only inferred from the code as a question to them.
- Compare the project's own instructions with our methods, at adoption and at each upgrade. Bring to the owner what
  contradicts and what you suspect of doing harm.
- Preserve what the project already has. Look at a file or an instruction before you replace it.
- At adoption, try the result as a contributor who arrives without knowing what you did.

## Start with what the project is for

%% See `design@methodology@setup-starts-from-the-project`.
Agents will weigh their choices against the goals for as long as the project lives. A wrong or missing goal
misleads them each time, and nobody sees it in the tools, which work just as well with an empty page. So give
this discussion more time than the installation. You can have it before, after or while the tools go in.

Read [Foundations](handbook:references/foundations.md) before you lead it. Begin with someone who uses the project successfully,
and ask about the long term, beyond the next feature. Show the owner the words you propose to keep, and
let them read the goals together before you commit them in docs/goals.md.

- **A new project** has little to look at. Ask what would disappoint the owner even if everything they asked for worked.
  A few goals they recognise are worth more than a complete list.
- **An existing project** has made choices already. Read its documentation, its issues and its history first,
  and bring the owner what you found and what puzzles you. Some goals will explain what the code does, and others will show where it falls short.

Then put what every newcomer needs, the purpose, the users and the conditions of use, in the
[project introduction](handbook:references/handbook.md#what-should-someone-know-on-arrival).

### What else can only the owner tell?

%% The last row is for `design@methodology@session-reports`.
| Question | Where the answer goes |
| --- | --- |
| What do they reserve, and what may agents do without asking? Think of merging, pushing, publishing and paid services. | The project introduction |
| Where do contributions meet? On a local branch, a shared remote, or through a host such as GitHub. | `base` in knowledge-architect.toml, and the integration procedure. Read [where contributions meet](handbook:references/setup/tools.md#decide-where-contributions-meet). |
| Which tools do they want in an existing workspace? The maintenance crate with its gates is a choice, and the handbook works without it. | The workspace. Read [how to add them](handbook:references/setup/tools.md#adopt-in-an-existing-cargo-workspace). |
| How much of an existing project's older knowledge is worth recovering now? | A plan, or an issue for what waits. Before you recover any, read [how to do it](handbook:references/knowledge/recovery.md). |
| Do they want a [short report](handbook:references/retrospective.md#leave-a-short-report) after substantial work, to follow how it goes? | The directory, in the project introduction. Outside the repository the reports stay private. If it exists on one machine alone, .knowledge-architect/local.md or the owner's personal instructions. |

An existing project can start with an almost empty record. It says little about which constraints
exist, so keep investigating the code and its history, and record what you find as you work.

## Compare the project's instructions with ours

%% See `design@methodology@setup-starts-from-the-project`.
A project's own instructions can cause trouble that nobody there has traced to them. We learn from several projects
which instructions work, and one project sees only its own. It also knows things that we do not. So neither
side is right by default.

For example, a project asks that every design gives the reason for each of its choices. Where nobody had one, agents write a
plausible one, and later readers take it for real. Someone in the project may have noticed
only that the designs are long.

### Find both sides

A quick look is enough. If a suspicion takes a longer search, tell the owner or open an issue.

- **At adoption**, go through the project's own instructions and ask which of our methods speaks of the same thing. Leave out what nothing of
  ours touches. Do this at an upgrade too if nobody has done it yet.
- **At an upgrade**, go through what changed in ours and ask which of the project's instructions it touches.

Here is where to look.

- **Theirs.** Look for AGENTS.md and CLAUDE.md, skills, rules, hooks and agents under .claude/ and .codex/, contribution guides
  and templates. After adoption, look in .knowledge-architect/handbook-src/, where an earlier AGENTS.md is now introduction.md. Include the
  pages that these files name, and .knowledge-architect/local.md. The owner's personal instructions reach agents too.
- **Ours, at adoption.** Read the three methods for every change, then those that meet something the project
  has rules about.
- **Ours, at an upgrade.** Read what the [changelog](#move-to-a-newer-version) prints under Workflow, the newest version first. It says what agents
  will do differently. Where one of the project's instructions touches the same thing, read our new page, and compare it with the old one in Git if the change is unclear.
- **From a version before 0.13** there is no old handbook to compare with. Our instructions were skills under .claude/, which are to be deleted and
  are not the project's own. The Workflow entries up to 0.12 describe them, so skip those. Look at what the project wrote for itself in that time.

### What to look for

| You find | What to do |
| --- | --- |
| The same advice in both | Remove the project's copy if the same readers receive ours. It will not follow when ours changes. Keep what the owner permits or reserves, even if a method says something similar. |
| Knowledge that only this project has | Keep it. Put it where the [handbook guide](handbook:references/handbook.md) says. |
| A rule that contradicts one of ours | Find out what it protects and what came of it. Show the owner both, with what each would lead to here. |
| A rule that asks for what we stopped asking | Look for the reason in the changelog. Then look in the project's recent work for the same trouble. |
| A rule written after agents did something wrong | Read [their habits](handbook:references/habits.md) and see whether one explains it, and whether a method already helps. More rules of the same kind may not. |
| An addition to a page of ours that changed | Read both together, as they are now published. |
| A procedure of ours that the project replaced | Compare it with the new default, which may have learned something. See [replacing a procedure](handbook:references/handbook.md#replace-a-contribution-procedure). |

Look at what agents produced under a rule before you judge it. A few recent changes, designs or reviews
show whether it helps. "This rule may cause that" is a suspicion, so tell the owner what you saw and what you only suspect.

Bring the owner the few differences that matter, each with an example from their project and what you would do.
Correct a retired command or a broken link yourself. If our advice is what fails here, tell the owner, who can also report it to us, and
say in the project's instructions which way holds, as close as you can to where a reader acts on ours, for example in an [addition](handbook:references/handbook.md#add-to-the-handbook) to that page. A way that departs from an essential responsibility needs the owner's decision first.

## Move to a newer version

1. **Finish or pause what is under way.** A session in progress follows the edition it has read. Make your worktree
   now, while the old tools still run.
2. **Read the notes before you carry anything out.** They give the steps in order, and some come before the version changes. To see
   them, change the version in knowledge-architect.toml and in every Cargo.toml that names our packages, run `cargo fetch`, then
   `{{command}} changelog knowledge-architect --from <old version>`, which prints every
   entry between the two versions. Across several versions that is long, so write it to a file. If the project's tools no longer compile, or no Cargo.toml of it names our packages, read the CHANGELOG.md of each package, which
   `cargo fetch` or `cargo install` put under `registry/src` in Cargo's home directory.
3. **Follow the migration entries.** Put the old version back for a step that needs it. In the end knowledge-architect.toml, our
   packages and the lockfile have to agree. An entry may ask for something new of the project, listed in
   [what it has to arrange](handbook:references/setup/tools.md#what-does-a-project-have-to-arrange).
4. **Regenerate and check.** Run `{{command}} generate`, look at the differences, then run `{{command}} check`.
5. **Reread** AGENTS.md, this page and the methods you are using. Until now you followed the old edition.
6. **[Compare the instructions](#compare-the-projects-instructions-with-ours).**
7. **Verify what the change affects** from the side of whoever uses it, such as CI and the project's own extensions.

If the project has steps of its own for an upgrade, make them an [addition](handbook:references/handbook.md#add-to-the-handbook) to this method.

Tell a conversion apart from a judgement. A tool can rename a field in every record. Whether an old reason
still holds, or was ever anybody's reason, takes a reader. Before you convert the record, read
[how to recover knowledge](handbook:references/knowledge/recovery.md). It says how to notice an invented reason and what to check after a conversion.
When older documents have moved into the record, have someone compare the new entries with these documents and with the code. A conversion loses reasons and conditions, old documents are often wrong, and no check sees either.

### What does the generator leave to you?

- **Names that are gone.** `{{command}} check` does not notice a retired command or term in your own text, nor a link to a
  heading that moved. Search for the names that the migration entries retire in your instructions, scripts and CI, and
  in .knowledge-architect/local.md of the principal checkout. Git ignores that file, so your worktree has no copy and Git cannot restore
  it. Tell the owner what you change there. Leave their personal instructions to them.
- **The review.** An upgrade can rewrite thousands of generated lines, and a reviewer who starts there may have no
  attention left for your text. Leave out the diff of the handbook directory and of the two directories of agent definitions, which
  `check` compares with the edition you installed. Keep AGENTS.md in, since it holds your introduction.
- **What waits until after the merge**, such as reading old designs again. Open an issue for it. Nobody goes
  back to a commit message to find work.

## Tell the owner

After an upgrade, a few lines answer what they will want to know. What will agents do differently? Is there a new
choice for them to make? Which of the project's instructions did you change or doubt, and why? What waits?

After an adoption, say also what you could not try, and which goals you think are still missing or uncertain.

## Try it as a newcomer

This is part of an adoption. After an upgrade it can help when the introduction or the project's own instructions changed much.

Start a fresh session, or an agent, in a clean checkout and give it a small real task. Can it say what the project
is for? Does it find the project's own standards, and which method applies? Does the check run? Where it hesitates, repair
what it read. An [investigator](handbook:roles/searcher.md) launched from a feature worktree also shows whether agents receive
their role and can write their report.
