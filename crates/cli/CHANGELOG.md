# Changelog of knowledge-architect

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, major: `commits` always refuses the hash of a commit of the branch itself, in a message or in a document of the newest commit, if the manifest declares `base` under `[project]`. Delete the lines `[commits]` and `refuse-branch-shas` from
  knowledge-architect.toml, whatever value they give. `check` reports them, and the table has no other key. If the manifest has no `base` under `[project]`, add one, such as `base = "origin/main"`, or `commits` cannot check this any more. No setting replaces them, since a rebase gives every commit of a branch a new hash. Name such a commit by its subject. A `git revert`
  of a commit of the branch writes its hash into the message, so take that line out. If a project declares no base, or the clone does not have it or is too shallow, `commits` goes on, and says what it did not check and what to do. The last line of a pass names it too.
  It used to exit with 2 where the option was on and the clone did not have the base. It still does for a base given with `--base`. In an extension, remove calls of `Manifest::refuses_branch_shas`, which is gone.
- Migration, minor: the last line of a passing `check` or `commits` goes on after `PASSED: no findings` and says what was judged, such as "in the structure of the project and its record". If a script of yours compares the whole line, use the exit code or the beginning of the line.
- New features, minor: `commits` reports a message that names a commit which was amended or rebased away, as long as your clone still has it. Name by its subject the commit that replaced it. It is a help and no guarantee, since other clones never had that commit.
- New features, minor: `klarch history split-by-path --group 'records=*.md'` splits each commit of the branch that changes Markdown and something else into two. A group can be any path pattern of Git, and
  there can be several. The files at the end stay the same, and uncommitted work can stay where it is.
- New features, minor: `klarch history prune-dead-paths` removes from every commit the files that the branch added and deleted again, such as a large file committed by mistake. It keeps working documents, archived discussions, issues and the past of a
  file that was moved, and its plan gives the size of each file. The new manifest key `[history] keep` names patterns of paths that it should keep too. Both commands also run without a manifest, and refuse a branch that contains a merge.
- New features, patch: the plan of `klarch history squash-scattered` names each file that no commit would hold afterwards, such as a retired plan whose commits are folded together. The files at HEAD never showed that.
- Migration, patch: the finding on a citation that names nothing starts with the case of a renamed or removed entry, and presents the citation as a place to read again. It used to offer first to define the entry, which brings an old name back. If a test of yours compares the text, change it.

## 0.16.0

- Migration, major: a `post-checkout` hook that runs a `klarch worktree` command now blocks `take` and `feature`. The hook would wait for the command that started it, and neither would end. If you have such a hook, remove that call.
- New features, patch: `klarch worktree` commands on the same clone wait for one another. When several ran at once, one could fail with an error of Git such as
  "failed to read '.git/worktrees/3/locked'". A command that waits for more than two seconds says so.
- New features, patch: the README that `init` writes for xtask says what the last line of the gates' report means and where the full output of each gate is. For an existing project, copy the passage from
  [the template](https://github.com/teoboutin/knowledge-architect/blob/main/crates/cli/src/create/scaffold/xtask-readme.md) into your xtask/README.md.

## 0.15.0

- Migration, major: for an extension, TOML and YAML files moved from `Inputs::outside` to `Model::documents`. If yours looks through
  `outside` for something that nothing else checks, it no longer sees these files, and passes. Search the `text` of those documents too. `Trouble` has the new variants
  `TomlString` and `YamlSyntax`, so add an arm for each where you match on it. The comments in the `knowledge-architect.toml` of a mock project are read now.
- Migration, major: `commits` judges the files of the newest commit alone, and still the message of every commit. A message may also cite what the newest commit of the range holds.
  So a branch can bring its code first and the design later, and an upgrade of the checker need not come first on a branch. Nothing reports a broken citation in the middle of a branch that the end repairs. A file of
  one machine, such as .knowledge-architect/local.md, is still reported in any commit. If you want the files of each commit judged, run your check on each with `git rebase -x`, such as `git rebase -x 'cargo klarch check' <base>`, which stops at the first that fails and leaves the rebase under way. It also fails on commits from before an upgrade. A range that ends at several commits is refused, as `main...HEAD` with three dots
  once main has moved. Use two dots. `[commits] refuse-branch-shas` and its base are read
  from the newest manifest. In an extension, let `prepare` or `check_message` refuse a file that a message check needs and cannot read. For an earlier commit nothing calls `check`.
- Migration, minor: `check` reads the comments of TOML and YAML files and judges them as it judges those of Rust files. For example, a comment in
  a `Cargo.toml` or a CI workflow that cites an entry which is gone is now a finding, and so is a path in backticks without its anchor. Repair the comment, or
  name the file under `[walk]`. Strings are not checked, except by `refuse-branch-shas`, which reads the whole file. A YAML file that could hold a comment and does not parse or has more than 32,767 lines, a TOML string that never closes and
  a file of either kind that is not UTF-8 stop the run, so a YAML template may need a `[walk]` row.
  `show` lists the citations in their strings after the other references, under a heading that now reads `In places that no check reads:`.
- Migration, major: `klarch show` refuses the path of an existing file or directory if `check` refuses it as a citation, and exits 1 with the form to use. Examples are a file named through a component further up than the closest one,
  a directory without its slash, docs/goals.md and the README.md of a working document. It used to print the file, or that it is outside the walk, and could say that nothing refers to it although something did.
  If a script asks for such paths, use the form that the answer gives. The finding of `check` gives it too.
- New features, patch: every command that reads the project does so on up to eight threads. In our repository, `check` takes 0.18 s in place of 0.46 s, `list` 0.10 s in place of 0.38 s, and
  `commits` over 20 commits 3.6 s in place of 9.7 s, on a machine with 32 threads.
- Migration, minor: `check` accepts one citation for the directory of a component or a location that lies inside another component, through the closest one above it. It used to accept every one above. The finding gives the citation to write.
- New features, minor: `klarch show --references-only` prints where an entry or a file is and what cites it, without the text. Several references can be given, such as the files of a change.
- New features, patch: `klarch show` of a design subject also lists what cites the principles and assumptions that the subject defines. It used to leave them out without saying so.
- New features, minor: `klarch search` finds what a project says about a subject. Give it ten to twenty words, with synonyms, and it ranks the entries of the record,
  then the comments, tests and other documents, with the sentence that fits best. `klarch search --phrase` finds every place that has a sentence, also where a line breaks or a mark stands
  between two words. If your instructions explain how to search the record or keep a script for it, these may replace that.
- New features, minor: `klarch search --change` lists what the changes of a branch may make false elsewhere: the sentences that cite what you edited, link to a section you edited or name a heading you removed, the entries cited beside it, and what
  only shares its words. The option is experimental. We are still finding out whether it helps, so a later release can change or remove it, and the methods do not mention it.
- New features, patch: `klarch worktree prune` and `klarch worktree release` go on after something they cannot remove, and print both what they did and what failed.
  They used to stop there and print only the error, so you could not see which slots were already gone. The exit code is then 1, where it was 2. A `release` that failed for every lease still gives 2, and one that found no lease to end still gives 1.
- New features, patch: when `klarch worktree take` fails or skips a slot and cannot end a lease it made, it names the slot and the `release` that ends the lease.
  The error of a failed take used to claim, without checking, that the leases were removed.

## 0.14.0

- Migration, major: `check`, `commits` and `klarch show` no longer read the instructions that 0.12 installed for Claude. In
  a project without the handbook, a citation of a skill, an agent, the primer or a section of the root CLAUDE.md
  used to resolve against them. It is now reported, as it already was in a project with the handbook, and `check` judges
  what is still under .claude/ like any other document. Adopt the handbook first and delete the old files, as the notes of 0.13.0 say.
  `check` no longer asks whether .gitignore covers CLAUDE.local.md. For an extension, `Model::installed`, `Model::set_installed`,
  `Manifest::owned`, `Manifest::installed_suite` and `Manifest::serves_claude` are gone. Remove the calls. The Markdown files still under .claude/ are
  now in `Model::documents` like any other. `Manifest::harnesses` still lists the harnesses.
- Migration, major: `klarch issues` is gone. `klarch list issue` replaces it and prints other rows, which begin with the citation. Replace it in your
  instructions and scripts.
  - `klarch issues <component>` is `klarch list issue --in <component>`. `--kind` and `--group` stay.
  - `klarch issues <words>` is `klarch list issue <words>`. The words can now stand anywhere in the title or the identifier, in any order.
    Quote them to search for one phrase.
  - A component that does not exist gives exit 2. It used to be taken for a word to search for.
- Migration, major: `klarch anchors` is gone. `klarch list` without a register replaces it. It prints one line for each component and
  location with the number of entries in each register, and says once where components keep them. `klarch list issue --in <component>` begins
  with the exact path, and `klarch list work` gives the working documents. Replace it in your instructions and scripts.
  A script that relied on the word `missing` and exit 1 has to run `check` instead.
- Migration, major: `klarch show` and `partition` refuse with exit 2 while the first three phases of `check` find
  something anywhere in the project, as `id` already did. So does the new `klarch list`. Examples are a file that cannot be read, an entry without an
  identifier or two with the same one, a tracked file deleted without staging it, a symlink or another repository that
  is not ignored, and a manifest table that belongs to an extension the binary lacks. Most lookups used to answer, and a list of
  references could lack the file that nobody had read. The refusal gives the first finding with its repair, and `check`
  gives all of them. A script that read a damaged register has to run `check` instead.
- Migration, patch: `klarch show` puts the citation of the subject, issue or other entry in front of each reference it lists,
  so you can see which explanations cite an entry before opening a file. Several places in one entry share a line, as
  `design@parser@empty-field  docs/design/input.md:12, :30`. A script that takes the path from the start of a line, or
  expects one place on each, has to change.
- Migration, patch: `klarch show` of a register gives a path only where the file changes, and then the line alone, as `:42`.
  The outlines of our own design registers became 43% shorter. With `--tag`, each subject gives its path and the headings
  under it only their line. A script that reads a path on every line has to remember the last one.
- Migration, major: `history move-commits` refuses in its plan when the new base changes a file on your disk marked
  `assume-unchanged` or `skip-worktree`, and names it. If you had edited the file, the plan said that `--apply` would
  succeed, and `--apply` then stopped after it had moved the branch. A marked file that you did not edit is refused
  too, although git would usually have updated it. Clear the mark first.
- Migration, major: `check` refuses a row of `[changelog.category-components]` that names no component, such as `Workflow = []`.
  It used to report each entry of that category instead, since no changelog could hold one. Name a component, or remove the
  row to admit the category in every changelog.
- Migration, minor: `check` and `commits` report a citation whose kind is misspelt, such as `desing@parser@empty-field`,
  if an anchor of the project and an entry's id or an area's path follow it. It used to pass, and `klarch show` left it out of the
  list of uses. A citation of a register that you removed from the manifest is reported too. Write one of the kinds
  that the finding lists.
- Migration, minor: `check` finds links as CommonMark defines them, so it now reads a link whose text or target goes on to the
  next line, the page behind a badge such as `[![build](badge.svg)](ci.md)`, and a target that holds `<`. Expect new findings
  if one of these leads to a missing file, or is a relative link in a document that may hold none. A backslash
  before a parenthesis is no longer taken for part of the file name. Brackets that a renderer shows as text, such as
  `[t](a(b)` or a definition written directly below a line of text, are no longer reported. Of two definitions with the same label, only
  the first is read. For an extension, `Observation::Link` holds the target without backslash escapes and HTML entities.
- Migration, minor: `check` and `commits` find a citation or path broken across two lines as CommonMark pairs the backticks. One that
  stands after a run of backticks that nothing closes is now reported, where it used to pass. Write it on one line. One broken inside
  a `~~~` fence, an indented code block, a block of HTML such as `<details>` or the metadata of a file is no longer reported.
- Migration, minor: `check` and `commits` read a `*` after `//` in a Rust file as a list item, as they do a `-`. A citation without
  backticks in one item of such a list, or in one string literal, is now reported even if the next one cites an issue. Put it
  in backticks. The plain name of an entry that an odd backtick in the literal before it hid is reported too.
- Migration, minor: `check` reports a `register.toml` beside the README.md of docs/design/, docs/grounding/ or a
  custom subject register, as it did beside the goals. Nothing reads the file there, so delete it.
- Migration, minor: where Git is configured to ignore letter case, as is usual on macOS and
  Windows, `check` and `commits` accept a citation of an ignored path only in the letter case
  of the ignore rule, as they did on Linux. With a rule `build/`, a citation of the
  untracked `Build/out.txt` passed there and is now reported. Write it as the rule does. A tracked file that a rule
  covers only in another case is no longer reported.
- Migration, patch: on Linux and macOS, `init` and `setup` of 0.13.0 created AGENTS.md, .gitignore,
  the handbook, its sources and our agent definitions with mode 0600, so only their owner could read them. New
  files now follow the umask. If other accounts read a checkout where 0.13.0 created these files, run
  `chmod a+r` on them there. Git does not record the difference, so a clone is not affected.
- New features, patch: `show`, `list`, `id` and `partition` warn on stderr while citations in the record name
  nothing, for example after a rename. Such a place is missing from a list of references, which looked complete. The
  warning counts them and names the first three. The answer and the exit code stay the same.
- New features, patch: the plan of `history reword` counts the lines removed and added below the first line of a
  message, and says when the number of blank lines at its end changes. Before, a body could lose a paragraph
  without a sign of it.
- New features, minor: `history reword <commit>… --replace <old> <new>` changes a text in the messages of
  the commits you name, and refuses unless each contains it exactly once. `--filter <command>` passes each message
  through a command instead. Before, every new message had to come from a file.
- New features, patch: if `generate` or `check --fix` cannot write a generated file, for example because the disk is
  full, the old file stays whole. Before, docs/principles.md, docs/assumptions.md, an assembled changelog or an
  output of an extension could be left empty or cut short, and the next run could then refuse to replace it.
- New features, patch: `transcript` counts the results that Codex shortened in the header of
  `list`, `search` and `show`, as it did for Claude Code. In `show --json`, each has a `cut` object
  with `original_tokens`.
- New features, patch: `transcript show` and `transcript search` print `owner (accepted suggestion)` for a message that the
  harness proposed and the owner sent, and `owner (replaced by L618)` for one that the owner edited afterwards. Look for these before
  you quote a decision. `--role owner` still finds both, and `--json` has the note as `owner_note`.
- New features, patch: `transcript show` puts `> ` before a line inside a message that looks like the heading of an entry, and
  counts these lines at the end. When an agent quoted an earlier output, the lines after it could be taken for the owner's words.
- New features, minor: `transcript` runs without a knowledge-architect.toml. In a Git repository it reads the sessions of the
  repository and its worktrees, and outside Git those of the current directory and below. `list` and `search` then
  begin with a line that names the directory. Before, it stopped with "no knowledge-architect.toml at or above". In a repository
  inside a project, such as a trial, it now reads the sessions of that repository, where it refused. A project with a manifest and no Git
  repository works too.
- New features, patch: `transcript` reads an agent that Claude Code stored in two files as one agent. `transcript show` and
  `transcript search --session` refused its short name, or read only one of the files under its whole identifier.
  `transcript search --subagents` printed its lines twice, and `transcript list` counted it twice.
- New features, patch: `transcript list --json` and `transcript search --json` give the number of cut
  texts in one `cuts` object. They printed one object for each, before the first row.
- New features, patch: `transcript` finds a session of Claude Code whose directory was removed, such as an old worktree,
  also where the recorded path goes through a symbolic link. On Windows it missed every session of a removed directory.
- New features, patch: `transcript` prints a command that Claude Code refused, such as `/exit` under remote control, and with
  `--tools` the files that Codex changed. The header only asked you to report these lines.
- New features, patch: in a project whose `[agents] harness` lists `codex`, `check` and `generate` say when AGENTS.md
  exceeds 30,000 bytes. Codex reads 32,768 by default and drops the rest. The command still succeeds.
- New features, patch: the finding on an entry's id alone in backticks, and the one on a citation of an entry that does
  not exist, also say what to do if the text is about an entry that was removed.
- New features, patch: if the changelog checks cannot use a component's Cargo.toml, `check` no longer judges the
  assembled changelog, the version numbers and the opening of each changelog without that crate. It could ask you to
  delete the assembled changelog, to regenerate it when `generate` refused, or to correct a version number that was
  right. These findings, and the one on a missing changelog, now wait until the Cargo.toml is repaired.
- New features, patch: the plans of `history reword` and `history squash-scattered` name each message of the
  branch and each file at HEAD that still quotes a subject they replace. Before, you had to search for them.
  A subject of one or two words is not looked for, so search for those yourself.
- New features, minor: `klarch list design exit code` finds the design subjects with these words in their title, their identifier or a heading
  inside them. `klarch list` searches grounding and the subject registers your project declares in the same way. For goals, working
  documents and other registers it looks at the title and the identifier only.
- New features, minor: `klarch show` takes several references and answers them in order, for example
  `klarch show goal@fast-imports design@parser@empty-field`. It reads the project once, where a loop over single
  lookups reads it each time.
- New features, minor: when `klarch show` finds nothing under a citation, it names the entries that have the same identifier
  elsewhere, as after a component was renamed, and says if the component itself is unknown. The exit is still 1.
- New features, minor: `klarch show path@elsewhere@<path>` lists the passages that cite a file outside the project. It used to
  say that no anchor is named `elsewhere`.
- New features, minor: `klarch show` also lists the places that cite the entry in files `check` does not read, such as a CI
  workflow, a `Cargo.toml` or a script. They come last, under `In files whose citations no check resolves:`. Look at them
  when you change or rename the entry, since no finding will. Files that a `[walk]` row leaves out and the material of working
  documents are not listed.
- New features, patch: `check`, `generate` and the lookups read a file in conflict once. During a merge or a rebase it
  was read two or three times until you staged it. A file you had already repaired was then reported as defining its
  entries several times, and `generate` refused to run.
- New features, patch: with `refuse-branch-shas`, `commits` no longer refuses the SHA of a commit that the base
  already has. It could do so after the base and the branch had each merged the other.
- New features, patch: the plan of `history squash-scattered` names each author who drops out when commits of several
  people become one. Before, the name disappeared from the branch without a word.
- New features, patch: `generate --staged` refuses an assembled changelog, a collection of principles or assumptions
  or an extension's file that Git ignores, as it did a page of the handbook. Before, it staged the file and the next `check --staged` stopped.
- New features, patch: if the staged manifest and the one on disk give an extension different settings, `check --fix`
  and `generate --staged` judge the working tree by the settings on disk. Before, they could call a current file of the
  extension out of date.
- New features, patch: if a citation in a message does not resolve and `commits` could not read the commit's first
  parent, for example because its manifest is older than the checker, the line of the commit names the parent and the
  reason. The citation may be right, since it may name something that the commit removed. If Git cannot list the tree
  of that parent, the run now stops with Git's reason and exit 2.
- New features, patch: `history move-commits` refuses when the new base has a file where you have a directory of ignored
  files. Git would delete the directory, and the command did so without a word. A new file beside your ignored files is
  no longer refused, and a refusal over a single file names that file instead of the whole directory.
- New features, patch: `check` and `commits` no longer report the name of a scoped package such as `@types/node`, or an
  import line such as `@docs/a.md`, as a citation with an empty kind. They still report one whose kind was forgotten,
  such as `@parser@src/input.rs`.
- New features, patch: `check` and `commits` no longer report a slug in the form of a definition, `##<slug>`, in a quotation,
  between double quotation marks or in a blockquote. The finding asked to move or delete it, which would have changed someone else's words.
- New features, patch: one citation of a path that leads through a symbolic link or into a submodule, or begins like
  `:!`, no longer stops `check` and `generate` with exit 2 and Git's own error. It is judged like any other, and the finding
  names its file and line. If the link is ignored, such as a `target` kept on another disk, a citation below it passes.
  `commits` no longer fails a message that was right in its commit because a directory became a link later.
- New features, patch: under an ignore rule such as `build/`, a citation of that directory without its slash passes
  before the directory exists too. It was reported in a fresh clone and passed after a build.
- New features, patch: a relative link in a README.md or an index.md may climb to any file or directory of the project,
  so the README.md of a component can lead to that of the project. `check` refused it and asked for a citation, which a
  visitor on GitHub cannot click. It still refuses a link that climbs above the project's root, or out of a working document
  or the goals.
- New features, patch: if a file of a working document cites another file of it by its path from the project's root, the finding
  gives the relative link to write. Before, it gave the link only for a path that began at the document's own name.
- New features, minor: `check`, `generate` and the lookups report a symlink that replaced a tracked file as soon as it is
  there. Before you staged it, they read the text behind it as if it were the project's, even from outside the project.
- New features, patch: `check` and `commits` read each string literal of a Rust file on its own. Before, an odd backtick in
  a message made an entry's name in the message on the next line look as if it lacked its backticks.
- New features, patch: for an extension, the scope of a Rust item now includes the doc comment above an attribute of several
  lines. Of two items that open on one line, `scope_at` gives the inner one.
- New features, patch: for a path to a working document that is a single file, such as docs/work/new-parser.md, the citation that the
  finding asks for no longer ends in `.md`, which was refused in turn. If docs/work/README.md cites a heading of a working
  document, the finding no longer says that the citation stands outside docs/work/.
- New features, patch: in a project without the handbook, `check` names `setup --handbook` first, even if the old layout of the
  record stops it early. Before, it listed only repairs of the layout.
- New features, patch: `klarch new-component` accepts an absolute path that leads to the project through a symbolic
  link, such as one below /tmp on macOS. It said that the directory was outside the project.
- New features, patch: when a `klarch worktree take` was interrupted and left a slot without the mark of the pool, the
  message about that slot now names this cause and the command that removes it. `worktree list` says `lease unknown`
  if a lease cannot be read, with `null` as the `holder` in `--json`. It printed the error as the holder.

## 0.13.0

- Migration, major: this version changes how the record is written, where
  agents find their instructions and where worktrees live. Upgrade in this
  order. The entries below follow it and name their step.
  1. Read why old records and tests may be invented.
  2. While 0.12 still runs, clear the worktree pool, list what you will have
     to read again and save your edits of files we installed.
  3. Start a branch for the whole migration and merge it once, at the end. Move
     the pin there and repair the manifest.
  4. Adopt the new handbook with `setup`. It teaches the formats that the next steps
     need. `check` goes on to report only the old layout.
  5. Convert the layout, that is working documents, design, goals,
     principles, assumptions and grounding. Until then `check` stops early and
     shows only part of the work, and `generate` refuses. The step is done when
     `generate` works. In a trial scripts did nearly all of it, for a record with
     424 design subjects.
  6. Judge what the record says. This is the long part. `check` now lists
     the old files, the citations into them and the subjects without
     an internal heading in one run. Expect a long list. That trial left 1,900
     findings, and nearly all needed someone to read a text. For each, ask what a
     reader will learn from it, as the entry on records and tests below explains.
  7. Run `generate` and `check`. Squash the branch into one commit, then run
     `commits`. It checks the whole tree of each commit, so a commit for each
     part you converted would fail.
  8. Repair scripts and habits.

  `check` cannot pass before step 6 is complete, and `commits` fails on the
  branch until the squash. Ignore both there. Main stays on 0.12 meanwhile, so
  agree with whoever else works on the project what may still change on it.

  The mock projects your tests keep are records too. Bring each through the
  same steps, or its tests fail. Their text is the input of a test, so do not remove
  a sentence there because it teaches nothing. If an extension of yours reads files that the walk
  leaves out, give the new places of old material to its exclusions.

- Migration, major: (step 1) do not take records and tests written up to
  0.12 at face value. Our rules could produce arguments
  and tests that answer no real need. For a decision with no argument, rival
  or cost behind it, "such as a default approved in a batch", the recording
  skill said to "search for the arguments for and against it, its costs
  and its rivals, and record what the search finds".
  The development skill defined work as claims, "each with the test
  that could refute it". A record can then give a reason nobody had, and
  a test can guard a claim nobody relies on. Converting the format
  keeps both and makes them look current.
  Look for the owner's own words, incidents, measurements and defects
  that were repaired. Read them before the old record. The same argument in a
  record, a plan and a commit message may be one agent repeating itself.
  Drop an argument nobody can support instead of rewording it, and say
  so where a choice that matters was never weighed.
  For a test, ask which realistic mistake it would expose and who
  would notice. Find out why it was added before removing it, since an odd
  test can guard an old defect. A weak argument does not make the
  decision wrong.
  For any statement you convert, and any comment you meet in the code on the way, ask what a reader
  will learn from it before you bring its facts up to date. After step 4 the Record method has examples.
  0.12 also told agents to leave out what a developer could tell by reading the
  files. That was a mistake, since another reader may conclude something else or never think to look. It also
  left out the reasons of a choice nobody seemed likely to reverse. Useful reasons may be missing
  for that cause. Look at what was deleted from the record and from comments since your project moved to
  0.12, above all in the audits its notes asked for. A reason the files did not show may be in the message of the commit
  that made the choice.
  Records from before 0.12 have mostly the same flaws, probably with less accumulated. Versions 0.8 to 0.11 already asked to
  search for the missing arguments of a decision, and to leave out a rejected design when "any competent reader" could work out again why it lost.
  Judge them the same way, and look for lost reasons in the whole history of the record. Do not run the audits that the notes of 0.12.0 ask for, since they judge
  every design, rejected design and instruction by the criterion above.
  We believe the main cause was how rigid and procedural our instructions
  were. In our experience agents then apply the form of a rule where it was
  never meant to go, such as asking for a mutation of a configuration file. So look
  at your working practices and at the instructions you wrote yourself under
  those versions. Find out what each one protects. Change or remove one that
  protects nothing you still need.
  After step 4 the handbook page references/knowledge/recovery.md shows how
  to judge an argument and what to write in its place.

- Migration, major: (step 2) Git 2.43 or newer is needed on every machine, CI
  included. Ubuntu 24.04 has it. Debian 12 does not.

- Migration, major: (step 2) clear the worktree pool with 0.12 before you upgrade.
  You may have moved the pin to print these notes. Put the old pin back for step 2, or build 0.12
  elsewhere.
  The new version keeps its pool elsewhere and does not see the old one,
  which can take many gigabytes. Do this once for each clone, when no
  session is using it.
  1. Run `klarch worktree list` with the old version. It shows the slots,
     who holds them and the scratch directories.
  2. Copy the reports you want to keep out of the scratch directories.
     Move commits, edits and ignored files you want out of the slots.
     Item 4 below deletes the rest for good, so the owner confirms what to keep.
  3. Release the takes that are finished with `worktree release <take id>`.
  4. Run `worktree prune --unused-for 0`. It deletes the free slots and all
     scratch directories whose take has ended. It skips a slot that holds an edit, a file Git does
     not ignore or a commit of its own, and says why. Remove that one with `git worktree remove --force <path>` once
     you have looked at it.
  5. A feature worktree under .git/klarch/features/ stays usable, and you can finish its branch there. After the upgrade
     `transcript list --branch` finds the sessions of the new location only. To
     move one, create .knowledge-architect/worktrees/features/ and run
     `git worktree move` to a directory there named after the branch, with `+` for each `/`.

  If you have already upgraded, do the rest by hand, since the new `prune` leaves old files in
  place even where it prints `removed take`.
  1. Copy what you want to keep from .git/klarch/scratch/ and the slots
     that `git worktree list` shows under .git/klarch/worktrees/.
  2. Once nothing works in a slot, remove it with
     `git worktree remove --force --force <path>`. The second
     `--force` is for a slot that was never released.
  3. Delete .git/klarch/scratch/. Leave the other directories beside it, which the
     new version uses.

- Migration, major: (step 2) list what the new version will no longer
  read. `klarch tripwires` prints each tripwire with what it guards, and
  `klarch show rejected@<component>@<id>` prints a rejected design with every
  place that cites it. Keep the output for step 6. Also run `klarch check`. It
  reports the files of ours that you edited and files you added among them. Save
  those elsewhere. It cannot see files that Git ignores, so look for them with
  `git status --ignored .claude`.

- Migration, major: (step 3) give each component and location a one-line purpose. In
  `[project] components` replace each path string with an inline table
  such as `{ path = "io", description = "Read and write measurements" }`.
  Add a description to each location too. Keep register attachment lists
  unchanged, except that `rejected` and `tripwire` have to leave them.

- Migration, major: (step 3) the base of the history commands moves from `[history] base` to
  `[project] base`, and `check` reports a `base` in `[history]`, which has no effect any more: move the key to
  `[project]`, keeping its value. `[history]` holds no key. The library reads it as
  `Manifest::base` in place of `Manifest::history_base`. If you had none, declare the branch
  your work merges into, such as `main`, or the `origin/main` that the gates of 0.12
  compared with. The Contribute method then explains how to integrate with either. The handbook prints its commands with it.

- Migration, minor: (step 3) under `[commits] refuse-branch-shas = true`, `commits` refuses a citation by
  SHA of any commit of the branch of the newest commit it judges, `merge-base(<base>, <tip>)..<tip>`,
  whatever range it judges, where it refused only the commits of that range, and the option with
  no `[project] base` is a finding of the manifest: a project with the option on declares
  `base = "origin/main"` in `[project]`, the remote-tracking ref of the branch it merges into,
  named alike in every clone. A base that is empty, opens with `-` or holds whitespace is a
  finding of the manifest too.

- Migration, minor: (step 3) rename a component, a location or a register of yours that is called
  `design-area` or `design-group`. Both words are reserved now. The same holds for
  `grounding`, `work`, `principle` and `assumption`, as described below.

- Migration, major: (step 3) the command `worklist` is gone, with the record search it served. Remove it from skills, scripts and
  Rust code, and `search-whole-for` from register declarations. The Investigate method says how to search. If a register has
  to be read whole in some case, say so in your project's investigation method.

- Migration, minor: (step 3) give `knowledge-architect`, `knowledge-architect-gates` and
  `knowledge-architect-mutate` the version of `checker-version`. `check` now reads them in
  Cargo.lock, with `knowledge-architect-testing`, and reports one that differs. An older
  gates library can lack a gate, and the run still passed. `check` tells you only
  once steps 5 and 6 are done, so change all of them with the pin. If you need
  another version on purpose, list Cargo.lock under `skip-files` in `[walk]`.
  Extensions then do not receive that file.

- Migration, major: (step 3) `cli::locate_typed`, `cli::history` and
  `cli::history_without_manifest` are gone. `cli::Embedding::dispatch` does what a binary
  used them for, and a later command that needs no project will ask for no change in your
  code. A binary written after the example of 0.12 changes in three steps.
  1. Before the `match` on the parsed command, build
     `let checker = [own];` and `let embedding = cli::Embedding::new(&libraries, &packages, &checker);`
     from the values the binary already has.
  2. Replace the arm of `cli::Command::Init`, the arm of `cli::Command::History` and the call of
     `cli::run` by one arm,
     `Commands::Check(command) => embedding.dispatch(command, &mut extensions),`.
  3. If the binary has commands of its own that read the project, call `cli::locate`,
     `cli::refuse_a_foreign_build` and `cli::refuse_another_version` for those alone.
  In the xtask that `init --rust` wrote with 0.12, build the `embedding` in the arm `Command::Klarch`. Then replace the whole
  `match command` there, so that the line reads `let outcome = embedding.dispatch(command, &mut []);`.
  The crate documentation shows the whole program. A binary that calls `cli::init`,
  `cli::locate` and `cli::run` itself still compiles.
  Dispatch also gives it `mutate` and `history` in repositories without a manifest.
  Until this is done your binary does not compile and cannot print these notes. Each of our packages holds its own as CHANGELOG.md, which you can read
  where `cargo fetch` put it, under `registry/src` in Cargo's home directory. Start with the one of `knowledge-architect`.

- Migration, major: (step 3) from the moment the pin moves, releasing a slot gives up everything in it except
  `target/`, without a warning. The next take or `prune` deletes it. In 0.12 both skipped a slot with an edit or
  a commit of its own, and a take left ignored files in place. Put work that
  has to last on a branch and findings in the scratch directory. If your agents
  relied on an ignored file in the slot, such as `.env`, have them create it after each take.

- Migration, major: (step 3) `cli::Command` has the new commands `generate`, `migration`, `mutate`, `partition` and `setup`. If your binary
  flattens it, as in our example, and has a command of the same name, rename or remove yours. It still compiles, but a debug build stops with
  "command name `...` is duplicated". Your own `mutate` can go, since `klarch mutate` does the same.

- Migration, major: (step 3) a few more changes meet an extension in the library. `extension::Inputs` no longer has `installed` and
  `shipped`, and `Manifest::required_documents`, `Model::frozen` and `Model::set_frozen` are gone, since we install no files under
  .claude/ and no plan has frozen parts any more. Remove what used them. `Finding` has the new variant `Versions`, for which a `match`
  that lists every variant needs an arm.

- Migration, major: (step 4) preview `setup --handbook` in place of
  `install-agent-skills`. Review the ownership transfer, then add `--apply`.
  AGENTS.md says that the titles of the goals are missing until you have converted
  them in step 5 and run `generate`.
  Commit AGENTS.md, .knowledge-architect/handbook-src/ and the generated
  .knowledge-architect/handbook/ directory. Later you edit the sources and run
  `generate`, which works again at the end of step 5. The generator retires unlisted
  handbook files. The text of an earlier AGENTS.md is now in
  handbook-src/introduction.md. Move what workers also need to handbook-src/project.md.
  Keep local
  information ignored, with the lines /.knowledge-architect/local.md
  and /.knowledge-architect/worktrees/ in .gitignore. After step 5, check in each harness that
  a new session receives AGENTS.md.

- Migration, major: (step 4) if your work reaches the main branch through pull requests or another host, replace the integration procedure
  before an agent follows it. With `base = "origin/main"` the Contribute method pushes straight to that branch. Write your procedure in
  .knowledge-architect/handbook-src/integration.md and add `integration = "integration.md"` under `[replace]` in methodology.toml
  beside it. The handbook page references/handbook.md says what it has to cover.

- Migration, major: (step 4) add /.knowledge-architect/worktrees/ to the root `.gitignore` of
  every project, including test fixtures and projects with no agent harness. Keep the
  directory ignored after all rules apply. For a nested project add the line at the
  repository root too. New slots, scratch directories and feature worktrees live under
  that directory in the principal checkout. Use the paths printed by `klarch worktree`
  in scripts that assumed a path under Git's common directory. Each scratch directory is an
  empty Git repository, so that Git run there does not reach your checkout.

- Migration, major: (step 4) remove what an earlier version installed under
  .claude/. `setup` leaves it in place. Stage the deletions here and in the
  following steps, since `check` reads Git's list of files.
  1. Delete the entries starting with `knowledge-architect-`
     directly in .claude/agents/, .claude/skills/ and .claude/workflows/, and
     the directory .claude/knowledge-architect/. Keep the new directory
     .claude/agents/knowledge-architect/. Two of the old agents, the
     spec-first and the transcript reviewers, share a name with a new one.
     Claude Code would load either without saying which.
  2. Remove the first line of CLAUDE.md, which imports PRIMER.md. Copy what
     else it says to .knowledge-architect/handbook-src/. Delete the file at the end
     of step 5, once `generate` has put your text into AGENTS.md. Until then it is what
     gives your instructions to a new session.
     Claude Code reads no AGENTS.md beside a CLAUDE.md, unless that file
     imports it with a line `@AGENTS.md`.
  3. Move each machine's CLAUDE.local.md to .knowledge-architect/local.md.
     It hides AGENTS.md too. Check that Git ignores the new path first.
  4. In your own skills, agents and CLAUDE.md files, remove the `##<slug>` at the end of
     headings. `check` would report each as a slug that defines nothing.
  5. Components no longer have a CLAUDE.md of ours. Move what such a file says to the
     component's README.md or to its design, then delete it.
  6. Remove the globs of these files from `[walk.citation-free] entries`, or `check` stops at them.

- Migration, major: (step 4) `generate` publishes an agent for each worker role
  in .claude/agents/knowledge-architect/ and, if `[agents] harness` lists
  `codex`, in .codex/agents/knowledge-architect/. Commit these files and
  keep Git from ignoring them. Git cannot look inside an ignored directory.
  If you ignore .claude/ as a whole, ignore its contents instead and add
  an exception for its agents directory. A role of your own gets an
  agent under its id. Set `agent` beside the id if that name is taken. Move anything of your own out of these two
  directories first, since generation deletes files it did not produce.

- Migration, major: (step 5) move your specs and milestones to docs/work/.
  A directory there is a working document. It accompanies
  one undertaking and can hold a survey, an assessment, a plan or all three.
  Nothing asks you to say which, and you organise it as you like.
  `check` reports docs/plans/ and the old citations until they are gone.
  1. Inventory the specs and milestones that continue and what cites them,
     including the inputs of your extensions.
  2. Create docs/work/<id>/ for each. The identifier has at least two
     lowercase words joined by hyphens. Move the old directory intact into
     material/previous/ there, where nothing checks its old citations.
     Do not rename specs/ or milestones/ itself, which would make one
     document of all it holds.
  3. Give each working document a README.md with a level-one title, purpose,
     progress, remaining work and links to the old evidence. Keep current
     instructions in authored Markdown outside material/. End a heading that
     another working document needs to cite with two hash signs and a slug in
     backticks. The sections and kinds of threads that 0.12 required are gone.
  4. Remove docs/plans/ with the specs and milestones that are finished.
     Git keeps them.
  5. Update the citations.

     | 0.12 | Now |
     | --- | --- |
     | `spec@plans@<id>`, `milestone@plans@<id>` | `work@<id>` |
     | `spec@<milestone>@<slice>`, `thread@<plan>@<slug>`, `argument@<plan>@<slug>` and the other parts of a plan | `work@<id>@<slug>` from docs/work/, `work@<id>` elsewhere |
     | `klarch show register@plans@spec`, `klarch show register@plans@milestone` | `klarch show register@work` |
     | `path@plans@<path>` | `work@<id>`, or a relative link between the files of one working document |

  If docs/plans/ holds something else in your project, declare a location
  there or list it in `[walk] skip-dirs`. If a component or a register of
  yours is called `work`, rename it. A register cannot keep its entries in the
  root's docs/work/ either. The words `plans`, `spec`, `milestone`, `thread`
  and the like are free for your own registers and components.

- Migration, major: (step 5) move design to docs/design/ in each component, with
  a README.md map at every level. Give subjects level-two headings ending in
  `subject:<id>` and at least one internal heading each. The checker README
  shows an example, and so does the recording method in the new handbook. One area for a
  component is enough at first. A subject without an internal heading is a finding of
  `check` and hides no other, so you can add these as you read each subject.

- Migration, major: (step 5) move each goal heading from level two to level three
  in every project, including test fixtures. Keep the slug. Move any
  headings within each goal one level deeper. Level two is available for
  optional groups. Check the complete set of goals after migration.

- Migration, major: (step 5) Grounding is now built in. Rename conflicting custom
  registers or citation kinds (`grounding` and `grounding-area`). For
  existing docs/grounding/ directories, add a README.md with a title
  and a bullet naming each immediate area in reading order. Give area
  files level-two subjects with trailing identifiers such as
  `subject:missing-samples` and an internal heading each. Move raw
  material under material/. See the recording method for an example.
  A component without the directory has no grounding yet, which is fine.
  Reserve bullets starting with `relies-on` for declared premises.
  Use them in subjects of design, of grounding or of a register you declare
  with `shape = "subject"`, and outside maps and area introductions.

- Migration, major: (step 5) Replace custom `shape = "directory"` declarations
  and their `carries` lists by hand. For a collection of explanations,
  declare one `shape = "subject"` register and turn the entry directories
  into areas. List children in each README.md and give each level-two
  subject a unique identifier and an internal heading. Update citations
  to use the collection's anchor. Where names need separate namespaces,
  declare locations and attach the relevant opt-in register to each.
  Check references after moving the files and review their meaning.
  In the message of the final commit, describe retired entries in prose and
  cite the new entries. The checker cannot resolve citations against
  a parent tree that uses the retired shape.

- Migration, major: (step 5) retire generated register indexes with
  `klarch migration registers --apply` before you edit the entries. Replace links
  to those listings by the command that lists the register now, `klarch show register@<component>@<register>`. File and work registers need no introduction or
  placeholder directory while empty.

- Migration, minor: (step 5) Move heading definitions out of raw HTML and metadata
  blocks. Review affected records for missing entries and references
  that now resolve differently. A line must open a Markdown section
  to define a heading entry. At the start of a file, paired dash or
  plus delimiters can open metadata. Within the body, a dash underline
  can now expose an unsupported heading. Insert a blank line before a
  thematic break or use a hash-prefixed heading.

- Migration, major: (step 5) Move principles and shared assumptions into the design
  subjects that explain them. Use level-three headings ending in
  `principle:<id>` or `assumption:<id>`. Reserve both kind names.
  Describe applicability in prose. If no subject explains one, make a subject for it.
  Leave a reliance list at the end for step 6. Inspect both single files and
  any docs/principles/ or docs/assumptions/ directories, including their
  introductions. Move originals aside before generating docs/principles.md
  and docs/assumptions.md. Check both readings and incoming citations.

- Migration, major: (step 6) rejected designs and tripwires have no register of
  their own any more, and `klarch tripwires` is gone. Read each entry before
  you delete it, with the list from step 2 beside you. Where somebody could propose the
  design again, explain in the design subject it competed with why it was
  set aside. Where what a tripwire watches for could still happen, say in
  the subject it guards what would show it. The handbook page
  references/knowledge/recovery.md helps to judge an argument, and what to write
  if you find no reason. Then delete the file.

- Migration, major: (step 6) declare what a subject relies on with a bullet at the
  point of use, such as ``- `relies-on` `design@<component>@<id>` ``. Both parts
  stand in backticks. A line such as `- relies-on: ...` declares nothing and `check`
  accepts it as prose. Replace each old reliance list that way, and only after reading it. Declare a
  reliance only where a change to one text would make you reconsider the other.

- Migration, major: (step 6) introduce each issue in prose immediately after its title.
  Move the old Summary text there and keep useful further sections. Keep
  any Supplement last.
  The defaults are `defect`, `observation`, `question`, `opportunity` and `task`.
  Reconsider old `todo`, `deferred` and `design` entries individually. Reserve
  `task` for intended work and retain timing constraints in prose. Explicit
  kind lists continue to replace the defaults.

- Migration, minor: (step 6) an issue entry whose level-two `## Supplement` is followed by a heading of
  level two or one is a finding of `check`. Rename any unrelated heading of that name
  written before this version, such as to `## Supplement notes`, so the entry reads as it did.

- Migration, major: (step 6) replace pointers to our former skills, agents and
  workflows, which `check` reports, with the handbook's methods or with words.
  The citation kinds for skills, agents and instructions are gone for your own files too. Cite such a
  file by its path, for example `path@<location>@skills/<name>/SKILL.md` from a location that holds it. A
  skill of yours that extended one of ours may serve better as an addition to a handbook method. See
  references/handbook.md.

- Migration, major: (step 6) there are no skills to call by name any more. Ask for the work in words, and the agent opens the method that
  AGENTS.md lists. `check` cannot see your personal instructions, such as ~/.claude/CLAUDE.md. If they name our skills, replace the names there.
  - design and bounded-work are now the Design method, decision-recording and issue-tracking are Record, development is Implement,
    planning and plan-execution are Plan, project-audit is Assessment and agent-configuration is Author.
  - goal-setting is the reference on foundations and component-creation the one on architecture. Setup and retrospective are references too.
  - The retrospective intake has no successor.

- Migration, major: (step 7) describe in words what the migration retired, in
  the message of the final commit. A citation in backticks of an old entry
  resolves neither in the new tree nor in the old one.

- Migration, major: (step 8) replace `klarch index` with `klarch generate`, including
  for `--staged`, in scripts and in Rust code that names `Command::Index`.

- Migration, major: (step 8) Remove `--rust` from `klarch init` commands. Rust is
  now the default. Add `--docs-only` to keep creating just the handbook
  and records, including inside existing Cargo projects. New repositories
  start on `main` without a commit. Existing maintenance crates stay unchanged.

- Migration, major: (step 8) `klarch init` no longer takes `--command`. If a script
  passes it, drop the option. After `init`, set `command = "<your command>"`
  under `[project]` in knowledge-architect.toml and run `generate`, which
  puts it in the handbook. Without that line the command is `klarch`. The
  Rust files that `init` writes set it to `cargo klarch`. Existing projects
  keep their line.

- Migration, minor: (step 8) `init` writes /target to .gitignore in every project,
  since `klarch worktree` refuses a project without it. In an existing
  project without Rust, add the line yourself before you use that command.
  A component at or under target/ is refused with `--docs-only` too.

- Migration, major: (step 8) `init` and `new-component` refuse a file or a component
  that Git ignores, before they write anything. Until now `init` could
  report success for a manifest that no clone would contain. For a trial in
  an ignored directory, pass `--vcs git`. A trial with Rust needs a place outside every Cargo project.

- Migration, major: (step 8) `new-component` needs `--description "<purpose>"`, and `init --component` takes
  the purpose after the directory. The path of the project then has to be given too, such as `.`. Change a script or a skill that calls either.

- Migration, major: (step 8) `worktree take` no longer accepts a kind of slot. Write
  `--agent <name>` where a script wrote `--agent <name>=<kind>`. It no longer
  prints a number of build jobs either, and `--json` has neither `kind` nor
  `jobs`. If building several slots at once exhausts the memory, build them one after
  the other before you start the agents, with the command the agents will run.

- Migration, major: (step 8) `transcript show --redact` refuses a `redact.toml` with a key
  it does not know. It used to print a warning and then the text, with the
  term you meant to hide still in it. The keys are `terms` and
  `paths-outside-project`, outside any table. Correct a file that is refused.

- Migration, major: (step 8) `history reword` refuses, exit 1, a new message that is not valid UTF-8, which
  it wrote as given: a script that hands it message files in another encoding converts them to
  UTF-8 first.

- Migration, major: (step 8) `history squash-scattered` refuses, exit 1, a message its commit's `encoding`
  header would misread, which it wrote as given: a `--message-file` that is not valid UTF-8 or
  that goes to an anchor of another encoding, and text that is not plain ASCII taken from a commit that
  declares another encoding than the target. A script converts its message files to UTF-8, and
  gathers commits of two encodings at an `--anchor` that declares UTF-8, with a `--message-file`.

- Migration, minor: (step 8) under `[commits] refuse-branch-shas = true`, a base that names no commit, or
  that shares no history with the tip, refuses the run, exit 2, where it judged a shortened range
  and could pass: a CI job that runs `commits` with the option on fetches the whole history of the
  base and the branch, as `fetch-depth: 0` of `actions/checkout` does.

- Migration, minor: (step 8) `transcript list` prints the 20 sessions active most
  recently, newest first, and says how many there are. It leaves out those
  without a message from the owner. Add `--limit all --agent-runs` where a
  script or procedure needs every one. `--before <date>` reaches
  older sessions.

- Migration, major: (step 8) the Rust types that hold a command's arguments, such as
  `cli::CheckArgs`, are no longer part of the promised interface. They can
  change in any release without an entry here. A binary that parses
  `cli::Command` and hands it on whole needs no change. Code
  that builds such a value can parse a command line instead. `cli::run` no
  longer looks for contradicting options, which only a parse refuses.

- Migration, major: (step 8) three commands change their exit code when they find nothing or have nothing to do.
  Look for scripts that read it. The rule is that a search exits 1 when it finds nothing, that an empty list or
  nothing to do gives 0.
  - `klarch issues`, alone or with one anchor, exits 0 instead of 1 when there is no issue. With a text or `--kind` it is a
    search and still exits 1. It exits 2 for a kind that does not exist, for a group that no issue is in, for an anchor alone that never holds issues, and when no issue can be
    listed because of an unusable file name.
  - `klarch history squash-scattered --fixups` exits 0 instead of 1 with nothing to fold.
  - `klarch history move-commits` exits 0 instead of 1 when the commits are already in place, whatever the state of the working tree. It still refuses when HEAD is on no branch, as during a rebase.
  The README has the code of each command under "Exit codes".

- Migration, minor: (step 8) `commits` refuses a range that a shallow clone cuts short, and one without a
  start, such as `..HEAD` from an empty variable. Both passed without judging every commit. If your CI
  runs into it, fetch the whole history, as with `fetch-depth: 0`.

- Migration, minor: (step 8) `issues` no longer prints the date of the last change, and says how many rows there are. It no longer pads
  the id and the title.

- Migration, patch: (step 8) `history reword COMMIT --message-for OTHER FILE` is refused.
  Before, it reworded only the second commit and said nothing of the first.

- Migration, major: (step 8) in a Git repository inside a project, every command that needs a
  project refuses with exit 2 if that repository has no manifest. Before, it read or changed the
  project around it. `commits` could say `PASSED` about a commit of the outer project. This includes a submodule. Run
  the command in the project itself, or give the inner repository a manifest with
  `klarch init`. `history` and `mutate` still run there. `cli::locate` refuses in the
  same way.

- Migration, minor: (step 8) `klarch history backups` drops a backup by age or by name
  even when nothing else holds its commits. It used to refuse. Before
  you run `--older-than <n>d --apply`, read the list for a branch you may still
  want. A rewrite that succeeds now prints the command that drops its own backup. Run it once you
  have checked the result.

- New features, minor: `init` ends with what to do next. It also says when a
  CLAUDE.md in the project or above it keeps Claude Code from reading
  AGENTS.md. A run that breaks off leaves nothing that passes for a
  project, and says how to go on without losing a file of yours.

- New features, minor: `init` writes `base` under `[project]`. It takes the default branch
  of `origin` if the clone knows it, and otherwise `main` or the branch it finds. The
  gates it sets up compare with that key. Those of 0.12 compared with
  `origin/main` whatever the manifest said. To let an existing project follow
  the key, first set `base` to the branch your gates compare with today, such as
  `origin/main`. Without that step they would silently compare with your local
  `main`. Then replace the second argument of `rust_project` in
  xtask/src/main.rs. With `let manifest = cli::locate().ok();` it is
  `manifest.as_ref().and_then(|m| m.base()).unwrap_or("main")`.
  A manifest that cannot be read gives `main`, so the gates still run
  and `check` reports it.

- New features, minor: a `klarch` built from another checkout of the same
  repository is refused only by commands that judge the project or write into
  it, such as `check`, `commits`, `generate` and a move of commits.
  `show`, `issues`, `transcript`, `worktree` and the others that read now run. A program
  with commands of its own can leave out `cli::refuse_a_foreign_build` where a
  command only reads.

- New features, minor: use `klarch mutate run` and `klarch mutate restore`
  without a documentation manifest. Paths and commands start at the root of the project, as with
  `cargo x mutate`, and at the top of the Git worktree where there is no project.

- New features, minor: `transcript show --redact` catches more, above all with
  `--tools`. It now replaces a path after a line break in a tool call, Windows paths
  in one, several addresses with no space between them, a term that contains a
  home path or an address, another user's home with nothing behind it, and a path
  that ends a sentence. With `paths-outside-project` it also finds `PATH=/opt/acme`.
  The last line says what was not looked for.

- New features, minor: `worktree prune --slots-only --unused-for <days>` removes
  old free slots and leaves every scratch directory, so an agent can recover
  disk space without risk to a report. `--dry-run` shows what a prune would remove,
  with sizes. On Linux a prune leaves a slot where one of your programs still works, and names it.

- New features, minor: on Linux `worktree release` warns on standard error about your programs that still work in a
  slot, with their number and command. It releases the slot all the same and exits 0. It
  says so where it cannot see every program, as in a sandbox or on another system.

- New features, minor: use Codex beside or in place of Claude Code. List it in `[agents] harness`. AGENTS.md and the agent for each
  role then reach both, and `transcript` reads the sessions of both.

- New features, minor: `klarch show register@<component>@<register>` lists the entries of a register with their titles, which index.md used to
  do. `klarch show 'register@*@<register>'` counts them in each component. `klarch show principles` and `klarch show assumptions` print those of
  the whole project.

- New features, minor: `klarch partition <register>` divides the entries of a register into as many balanced portions as `--partitions` says,
  such as one for each agent that reads. `--anchor` and `--heading` narrow it, and `--bodies` adds the text.

- New features, minor: `commits` with no range judges HEAD alone, the commit just made, and
  `commits --base <rev>` overrides `[project] base` for the branch whose SHAs it refuses.

- New features, minor: `show --without-supplement <ref>` prints an issue entry up to its
  `## Supplement`, then one line giving the words it omits, every reference they hold and the
  command that prints the entry whole.

- New features, minor: AGENTS.md lists the titles of the goals with their
  citations, so that agents can notice a goal they had no reason to look
  for. Run `generate` after adding, renaming, moving or removing a goal.
  `check` reports an AGENTS.md whose list is out of date. The list adds
  100 to 130 bytes per goal in our projects to a file that Codex reads up to 32 KiB
  by default.

- New features, minor: `show goal@<id>` starts with the opening of the goals
  and the introduction of the group around the goal. A condition stated there
  governs the goal too. `show register@goal` shows the same introductions
  between the titles. Both also apply to heading registers a project declares,
  and `partition` gives each portion the introductions of its entries.
  Entries of a register split into several files follow the order in which its
  README.md links them.

- New features, patch: `show` on a file finds the citations written for every
  component, as `path@*@<path>`. Before, it could answer that nothing
  referred to the file. Showing such a citation lists the components
  that have the file.

- New features, minor: `show` with `--tag warning` or `--tag implementation-gap` lists the marked
  headings of a design register, of every component's with `*`, or of a design area. Add
  `--bodies` to read each matching subject whole. `--tag warning` also works on a register
  you declare with `shape = "subject"`.

- New features, minor: keep your project's own explanations, such as how you
  read a specification, in a register with `shape = "subject"`. A design can declare
  that it relies on one, and `show` lists those designs when you are about to change it.
  An explanation can carry `tag:warning`. The inventory of such a register and of grounding
  shows internal headings. The handbook page references/handbook.md
  helps you choose a shape and explains how to show a status such as `ambiguous`,
  which a file register keeps in its metadata. With a `discovery` table the register gets a row of its own in AGENTS.md. Entries that keep the register name and their
  identifiers keep their citations.
  A register with `shape = "heading"` works as before. We intend to retire that shape for
  explanations in a later release, so avoid it for a new collection. File registers
  stay for independent documents such as issues.

- New features, minor: `transcript show --conversation` prints the exchange
  between owner and agent, without the reports, notifications and
  summaries inserted around it. It ends with a count of what it left out.

- New features, patch: `init` and `new-component` finish their work when nobody reads their
  output. Before, `new-component ... | true` left AGENTS.md out of date.

- New features, patch: if a manifest pins another version and cannot be read, the message names the two
  versions first. Before, an older program only reported an unknown field.

- New features, patch: help fits the width of the terminal, and the list of commands shows one
  sentence for each. The page of `show` explains what REF can be. In a binary of your own
  the option pages wrap too. Set `max_term_width` on it if you want a limit.

- New features, minor: `klarch history move-commits` no longer stops when a
  renamed file or a change that is partly upstream alters the patch of a commit.
  `git rebase` accepted these. The result is still compared with the files at HEAD
  after reordering or folding.

- New features, minor: `klarch history squash-scattered --fixups` can fold a
  fixup that repairs what kept the generated files from being written, such as
  a malformed changelog line.

- New features, patch: `worktree list` names the directory that holds the slots.

- New features, patch: `transcript` reads one history file at a time. Listing
  a project with 4 GB of transcripts took 12.9 GB of memory and now takes 1.1.

- New features, patch: the finding on a generated file of an extension gives the `generate` command before the extension's own
  text. If your extension's `action` names that command, take it out. A link into another working document is told to become `work@<id>`.

- New features, patch: `check` accepts a patch release that skips a patch number. A release without an entry has no section, and the
  next one was reported as wrong.

- New features, patch: `check --staged` works in a hook below `git --literal-pathspecs`.

- New features, minor: `transcript show <session>/<agent>` prints one agent,
  by the name `transcript search --subagents` gives it.

- New features, minor: `transcript search <regex> --session <session>` searches one
  session, or one agent as `<session>/<agent>`, by any name that `transcript show`
  takes. An empty answer says that the others were not searched.

- New features, patch: `transcript show` no longer parses every session to open
  one, except for a name it cannot settle that way. A Codex session
  still takes all files of Codex.

- New features, patch: An empty answer of `transcript` says what was not
  searched and which option adds it. An empty result does not
  show that nobody said something. After `search --role owner` it names the
  other labels that the owner's words can carry.

- New features, patch: A transcript that cannot be read no longer hides all
  others. The header names each file that failed, with the reason.

- New features, patch: `transcript` asks to report a new kind of line only
  where it could hide a message or its author. It counts the others in one line.
  A session that is still running asks for no report either.

- New features, patch: `transcript show` marks a text that the harness cut where it
  is printed, and counts the others in one line. The header of a short range used to name every cut
  of the session. `transcript list` counts the files of agents without reading them,
  so it takes a fraction of the time.

- New features, minor: Errors that Claude Code writes in the agent's place, such as
  a usage limit, have the label `injected api-error` and are no longer the
  agent's words. The owner's messages copied to an agent have the label
  `injected copied-message`. A prompt from a program, such as `claude -p`, is `unattributed` and no longer `unlabelled`.

- New features, minor: an extension reads the harnesses a project lists with
  `Manifest::harnesses`.

## 0.12.0

- Migration, major: a finding is an enum, `knowledge_architect::Finding`, whose variant `Custom`
  is the one an extension builds, and phases 1 to 3 return a `ModelFinding`, its variant `Custom`
  likewise. An extension builds a finding as `Custom::at(CHECK, NAME, file, line, what, action)`,
  `Custom::in_file(CHECK, NAME, file, what, action)` or `Custom::new(CHECK, NAME, source, what,
  action)`, then `.into()`, `CHECK` its check's name and `NAME` its kind of finding, in place of
  `Finding::at`, `Finding::in_file` or a struct literal, which are gone. It reads a finding through
  `path()`, `line()`, `fix()`, `custom()` and `texts(&Default::default())` in place of the fields
  `file`, `line`, `what` and `action`, which are gone. `Manifest::complaints`,
  `Manifest::pin_complaint`, `Resolution.complaints`, `normalise_list` and `normalise_one` hold or
  take `ModelFinding` in place of `Finding`; `ExtensionReport.findings` and the return of
  `Prepared::check_message` keep the name `Finding` and hold the enum.
- Migration, major: `document::Trouble` is an enum of the causes a document cannot be parsed, with
  `texts()` in place of the fields `what` and `action`, and no `new` and no `Default`.
  `Model::push_unreadable` takes a `Trouble`, and `Model::push_not_utf8` is gone: call
  `push_unreadable(rel, Trouble::NotUtf8)`. The reason of `CargoTrouble::Unreadable` and the row of
  `CargoTrouble::KeptOut`, reached through `Model::changelog_crates`, are typed values: call
  `to_string()` where a `String` was read.
- Migration, major: the text of a finding, what `texts` returns and what the binary prints of it,
  is internal: it changes in any release with no entry. An extension's tests compare findings by
  their variant, their source and, for an extension's own, the `check` and `name` of its `Custom`,
  never by their text. Of what `klarch` prints, the exit codes and the last line of `check` and of
  `commits`, `PASSED: …` or `FAILED: …`, are the interface; every other printed form is internal. A
  script that reads one of them reads it at its own risk, or calls the library.
- Migration, major: `check --fix` writes only after a full check, from the fixes its findings
  carry. Over a tree whose phases 1 to 3 find anything it writes nothing, the installed files
  included, and exits 1: run `install-agent-skills` to repair the installed set there. A refusal of
  `--fix`, an extension whose preparation fails among them, exits 2 having written nothing.
- Migration, major: `index` and `check --fix` refuse, exit 2 and writing nothing, a generated file
  one of whose directories is a symbolic link, where `index` wrote through it: replace the link by
  the directory.
- New features, minor: the types of a finding's parts are at `knowledge_architect::`: `Custom`,
  `ModelFinding`, `Source`, `Region`, `Position`, `CommitId` and `Fix`, with `Finding::source`,
  `Finding::check`, `Finding::fix` and `Finding::rendered`. A `Custom` given a `Fix::Write` of a
  file the extension lists as generated, by `Custom::with_fix`, is written by `check --fix` where
  its text is the one the extension's generator computed; a fix of any other file, or of other
  bytes, makes `--fix` refuse, exit 2, writing nothing.
- New features, minor: `CargoTrouble::repair` in `knowledge-architect-model`, reached through
  `Model::changelog_crates`: the repair of a changelog crate's `Cargo.toml` that the changelog
  checks cannot use, by its kind, which the `changelog` check's finding and the writers' refusal
  both state.
- New features, minor: `CargoTrouble::file`, the `Cargo.toml` a trouble reached through
  `Model::changelog_crates` is about; and `Hash` on `document::SlugSite`, on `CargoTrouble`, on the
  `ChangelogTable` that `Manifest::changelog` returns and on the citation-free `Level` that
  `Manifest::citation_free` gives, so each can be collected in a set.
- New features, minor: `transcript list --branch` and `transcript search --branch` also keep a
  session one of whose lines has its directory in the branch's feature worktree, so a session that
  moved there with `cd`, whose lines can name another branch or `HEAD`, is found.
- Migration, patch: a command that could not run exits 2 where its stderr is a pipe whose reader
  has closed, where it panicked with exit 101, and no message of a command to stderr panics there.
  The example of a binary that registers an extension, in the crate documentation, writes its
  message with `writeln!` on `std::io::stderr()`, its error ignored: a binary whose main copied the
  example's `eprintln!` changes that line likewise, with `use std::io::Write as _;`.
- Migration, major: `init` without `--rust` refuses, exit 2 and writing nothing, a `.gitignore` at
  PATH that is a symbolic link, a directory or text that is not UTF-8, as `--rust` already did:
  make it a regular file of UTF-8 text before running `init`.
- Migration, major: `worklist --out` reads the selection of the record its seeds give, not the
  whole record: the seeds, every entry that cites a seed and every entry a seed cites but a goal
  or a principle, the `rejected` entries their heads cite and the issues and tripwires citing those heads, each
  `--pull-in` alone, every entry of a declared register whose `search-whole-for` names a Component
  the work touches, every goal, and every principle whose `**Constrains:**` list names `*` or a
  Component the work touches, or that is a seed or a pull-in. A run with no seed and no pull-in
  grades the goals, those principles and the entries of the registers a `search-whole-for` rule
  selects alone; a run that needs every entry graded gives each as a `--pull-in`. `--verify` and
  `--left-out` refuse a work list whose
  snapshot opens with no account of the search, one an earlier version wrote: run `--out` again.
- Migration, major: `WorklistArgs` gains the fields `titles`, `left_out`, `pull_ins`, `planned` and
  `components`, and `Command::Worklist` holds it boxed, `Command::Worklist(Box<WorklistArgs>)`; a
  program that builds the value names the fields and boxes it.
- New features, minor: `worklist --out` takes `--pull-in <ref>`, an entry selected alone,
  `--planned <path>`, a file the work will change or create, which touches its Component and every
  Component enclosing it, the project's root given as `.`, and `--component <name>`, a Component the
  work touches at an intake; a seed and a pull-in are read with the backticks and the whitespace
  around them dropped; the principles in scope are graded by principle agents, and an entry cited
  outside the selection is given by its title line; it prints the selection's size against the
  whole record's, and its snapshot
  lists the planned files, the Components named, the seeds, the pull-ins and the selection.
  `worklist --titles <dir>` writes the title listing a seed review reads, in one file whatever its
  size, with the entries `--out` would select from the same options, and `worklist --left-out <dir>` prints the entries a
  search's selection did not hold. `worklist --verify` marks the line of a seed `(seed)` and that of
  a pull-in `(pull-in)` in `generated-lines.md` and `fit-lines.md`.
- New features, minor: `init` writes the principles home of the root, docs/principles.md, with a
  title and no entry.
- New features, minor: `worktree feature <branch> [--at <commit>]` makes a feature worktree, where
  a session carries its branch: a linked worktree at `<common>/klarch/features/<name>`, each `/` of
  the branch written `+`, on a new branch at `--at` or HEAD. It prints the worktree's absolute path
  alone on its first line, then `branch <branch> at commit <sha>`; no other verb of `worktree` lists,
  prunes or leases it. It refuses, exit 2 and writing nothing, where no ignore rule covers the
  project's `target/`, since `git worktree remove` then refuses the worktree. The library gains
  `WorktreeVerb::Feature` and its arguments, `WorktreeFeatureArgs`, in `cli`.
- New features, minor: the workspace's Cargo.toml that `init --rust` writes builds the dependencies
  at opt-level 1 in the dev profile, `opt-level = 1` under `[profile.dev.package."*"]`, the
  workspace's own crates staying at 0, as the setup skill's section "In a Rust project" says.
- New features, minor: under the `claude` harness, which the manifest it writes declares, `init`
  makes `.gitignore` ignore `CLAUDE.local.md`, appending the line under `# Added by klarch` to an
  existing file, after `/target` under `--rust`, so the project it creates passes the check. Inside
  a repository, whether a rule, this one or `/target`, is already there is asked of the
  repository's `.gitignore` files alone, as the check asks it, whether or not a `.gitignore` stands
  at PATH: a rule they cover is not written, and a line of the clone's `.git/info/exclude` covers
  nothing. Outside one, a line spelling the rule in the existing file covers it.
- New features, minor: the command `worktree` keeps a pool of permanent detached worktrees per
  clone, under git's common directory: `worktree take --agent <name>[=<kind>]… [--at <commit>]
  [--json]` leases one slot per agent at one commit and prints the take id, then each agent's slot,
  its path, its target directory, its scratch directory and its build job count, or one JSON
  object; `worktree release <take id> [<slot>…]` ends that take's leases; `worktree list [--json]`
  shows the slots and the take directories; `release --force <slot>…` and
  `prune --unused-for <days>` are the owner's. The library gains `Command::Worktree` and the types
  of its arguments, `WorktreeArgs`, `WorktreeVerb`, `WorktreeTakeArgs`, `WorktreeReleaseArgs`,
  `WorktreeListArgs` and `WorktreePruneArgs`, in `cli`.
- New features, minor: the command `history list-large-paths [--min-bytes <size>] [--base <rev>]`,
  the blobs the branch adds at or above a size, 512 KiB by default, each with its paths, the commits
  that add it and whether HEAD holds a file at each path, the base `--base` or else the manifest's
  `[history] base`; the command `history reword --message-for <commit> <file>...` or
  `history reword <commit> --message-file <file>`, each with `[--base <rev>] [--apply]`, the
  messages of commits of the branch replaced, every tree kept, uncommitted changes admitted, the plan
  alone without `--apply`, and with it the old head kept in a backup ref under
  `refs/klarch-history/` and the branch moved by compare-and-swap; the command
  `history backups [--older-than <n>d] [--drop <ref>...] [--apply]`, the backup refs listed and
  dropped only where another ref holds their commits; the command
  `history move-commits <commit>... --after <rev>` or `history move-commits --onto <rev>`, named
  commits moved right after a destination, or every commit of the branch moved onto a new base;
  the command `history squash-scattered <commit>... [--anchor oldest|newest|<commit>]
  [--message-file <file> | --keep-anchor-message]` or `history squash-scattered --fixups`, named
  commits gathered into one, or each `fixup!`, `amend!` and `squash!` commit folded into its
  target; both with `[--base <rev>] [--apply]`, merging each commit onto its new parent with
  `git merge-tree`, which needs git 2.40 or newer, refusing a dirty tree, writing again the
  generated files of each new commit where a manifest of the repository is found, so a conflict
  confined to the files that commit's regeneration writes is resolved, and with `--apply` bringing the index and the working tree to the
  new tip; `history` also runs in a git repository
  where no manifest of the repository is found, none at or above the working directory or one above
  the top level of its work tree, where it refuses a binary built from another checkout and meets no
  version refusal. A binary hands it to `cli::history` where `cli::history_without_manifest` answers
  `true` for what `cli::locate_typed` found, as the setup skill's snippet shows; `Command::History`,
  `HistoryArgs`, `HistoryVerb`, `HistoryListLargePathsArgs`, `HistoryRewordArgs`,
  `HistoryBackupsArgs`, `HistoryMoveCommitsArgs`, `HistorySquashScatteredArgs`, `cli::history`,
  `cli::history_without_manifest`, `cli::locate_typed`, and `FindError` re-exported at the crate's
  root. `Manifest::find`, re-exported at the crate's root, now stops at a directory's
  entry for the manifest that cannot be read for a reason other than its absence, such as a
  directory that cannot be searched, where it walked past it, and walks up from the absolute form
  of a relative start, where it stopped at the start's first component.
- Migration, major: `[history]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that registers a top-level table `history`
  no longer receives it: every run reports "[history] is missing, and an extension this binary
  registers reads it", and a `[history]` holding a key other than `base` fails the parse of the
  manifest. Rename the extension's table.
- Migration, major: `check` reports a `[changelog] assembled` path and a `[changelog]
  assembled-url` holding a line break, findings of the manifest in its first phase that stop the
  run: write the value on one line, in the project and in every project the consumer's tests build.
- Migration, minor: under the `claude` harness, `check` reports, in its last phase and on the path
  `CLAUDE.local.md`, a project whose `.gitignore` files do not cover `CLAUDE.local.md` at its root,
  the machine-local instruction file the harness loads: add the line `CLAUDE.local.md` to
  `.gitignore`, in the project and in every project serving `claude` that the consumer's tests
  build. A line of the clone's `.git/info/exclude` or of the per-user excludes file covers
  nothing, nor a line in another case than the name's, whatever case folding the clone declares.
  `commits` reports it on each commit it judges while the working tree's `.gitignore` files do not
  cover the file, and reports each judged commit whose tree holds the file.
- Migration, major: every project carries the home of the built-in register `principle` at its
  root, docs/principles.md or a docs/principles/ directory behind a `README.md` that links
  every subdocument, a heading register whose entries are level-three headings; a project creates
  it, with a title and no entry, and so does every project the consumer's tests build, mock projects
  included. An existing docs/principles.md or docs/principles/ at the root becomes that home and is
  judged as one: each level-three heading in it is a principle and owes its slug and a
  `**Constrains:**` list. The same file or directory in another Component is refused, a finding of
  phase 2 that stops the run. A location that names `principle` in its `registers` is refused, and
  so is a register the manifest declares under the name `principle` with a storage of its own.
- Migration, patch: a `rejected` entry cited by a principle is no longer reported as cited by no
  design entry, and the finding on one cited by neither reads "is cited by no design entry and no
  principle". A consumer whose tests pin that finding's text changes them.
- New features, minor: a principle is cited `principle@<id>`, and the principles home by a
  `register` reference that names the register `principle` and no anchor; either reference written
  with an anchor is malformed.
  The check `lists` reports a principle whose body carries no `**Constrains:**` list or two, a
  list with no item, and an item that is not one Component's name or `*`, in backticks. A design
  head or a principle may end with a `**Relies on:**` bullet list naming the design heads and
  principles it stands on, and `lists` reports an item that is not one reference to a design head
  or a principle, an item the entry's body above the label does not cite, an item naming the entry
  itself or named a second time, a list with no item, a list that is not the entry's last block,
  and a list on an entry of any other register; and a `**Constrains:**` list on an entry of any
  register but `principle`. For both labels, `lists` reports a list outside
  every entry of every register, and a line a reader takes for the label that the parse reads as
  none, such as `**Relies on**:`, a label in a block quote, or a label with text after it on its
  line.
- New features, minor: a declared register takes the manifest key `search-whole-for`, a list of
  Component names: the record search selects every entry of
  the register where the work touches a Component it names. An empty list, a name that is no
  Component, and the key on a built-in register are each a finding on the manifest.
- New features, minor: on types re-exported by this crate, `Manifest::find_typed`, the walk up to
  the nearest manifest with its error typed as `FindError`, `FindError::NotFound` where no
  directory at or above the start holds one and `FindError::Unreadable` where one found cannot be
  loaded or a directory's entry for it cannot be read for a reason other than its absence, its text
  the text `Manifest::find` gives; `Manifest::history_base`, the revision
  `[history] base` names; and `Manifest::components`, every Component, the root first, each with its
  name and its path, whose `owning` gives the deepest Component holding a project-relative path,
  whether or not the tree holds it.
- Migration, patch: the check of relative markdown links reads a bare link target with balanced
  parentheses, three levels deep, the least CommonMark asks of a reader, so `[a](a(b).rs)` links to
  `a(b).rs` and no longer gives a finding that `a(b` does not exist; a bare target nested deeper,
  or with an unbalanced `(`, is still read up to its first `)`. A test that pins such a finding of
  that check changes it.
- Migration, patch: `install-agent-skills` exits 1, not 2, when a write or a removal fails after
  another one was made, and lists what it wrote and removed before the failure; it exits 2 only
  when it wrote and removed nothing. A script that handles exit 2 of it by repairing the path its
  error names and running it again does the same on exit 1.
- New features, minor: where the goals home is a directory, `worklist --out` gives the agent that
  grades goals the home's `README.md` once, under its first goals file's heading, so the definitions
  the goals share reach the goal agents, and counts it in that agent's load.

## 0.11.0

- Migration, patch: this file holds the entries of the package `knowledge-architect` alone, where
  it held a copy of the changelog of the whole project: each published crate of knowledge-architect
  now ships a changelog of its own, holding the entries its consumers meet, so the Migration entries
  of this release are in the changelogs of several crates. A project moving its pin across this
  version fetches the new version, with `cargo fetch` after editing the pin, then runs `<command> changelog knowledge-architect --from <old pin>`, by the
  project's declared command, and reads what it prints, the entries of every crate it depends on from the checker's repository over the versions
  crossed, in place of this file alone, whatever the installed setup skill it runs says.
- Migration, major: every plan document is a directory. A spec `docs/plans/specs/<id>.md`, in a group
  of specs/ or not, moves to `docs/plans/specs/<id>/README.md`, and a slice
  `docs/plans/milestones/<milestone>/<slice>.md` to `docs/plans/milestones/<milestone>/<slice>/README.md`;
  a spec file, or a slice file beside a milestone's `README.md`, is a finding naming the directory. A
  subdirectory of specs/ that holds a `README.md` is a spec, and any other is a group, as before. The
  sections Threads and Arguments of a plan's `README.md`, a milestone's and each slice's included,
  move with their items to a `deliberation.md` beside it, which holds those two sections: a
  `README.md` holding either is a finding. A plan's directory holds nothing else but `search/`,
  with `discussion-<n>.txt` and `design-audit-<n>.txt` alone, and `transcripts/`, with `<n>.txt`
  alone, `<n>` a number from 1 with no leading zero; a milestone's holds besides its `index.md`, its
  slices' directories and `harvested/`. The `.txt` files are never parsed. No citation changes: `spec@plans@<id>`, `spec@<milestone>@<slice>` and every item
  reference resolve as before, and a `path` reference to a plan document's directory or to a file in
  it is refused, its finding naming the plan's reference. A project moves each file with `git mv`,
  moves the two sections by hand, then runs `klarch index`, all in the commit that moves the pin,
  per the primer's section "Every commit of a branch is judged by the checker at its tip". This holds for every project the consumer's tests build, mock
  projects included. `init` writes the homes of specs/ and milestones/ with a text that states the
  new layout.
- Migration, patch: `id` refuses an argument holding `@`, a whole reference given for the id, with the
  repair after the grammar:
  ``not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+; give the id alone, the part after the last `@` ``.
  The line of a malformed id without `@`, and the exit code 1, are unchanged. A consumer whose tests pin that line for such an argument
  changes them.
- Migration, patch: the refusal of a binary newer than the version the manifest pins names, as the
  move of the pin, the order of the setup skill's pin move: set `[project] checker-version` and
  the maintenance crate's versions of the checker's crates, run `cargo fetch`, then run
  `<command> changelog knowledge-architect --from <pinned>`, by the project's declared command, and
  read what it prints. It said to read the changelog of each version, then set the pin. A consumer
  whose tests pin that text changes them.
- Migration, patch: the refusal of `index`, `index --staged` and `check --fix` over a generated file
  whose directory the tree does not hold names, as its repair, giving the file a path in a
  directory the tree holds, by the configuration of the extension that generates it or by
  `[changelog] assembled`, where it named configuring the extension alone; and the refusal of
  `check --fix` whose staged generated files cannot be computed adds the line
  `→ where the working tree already holds the repair: stage it, and run again`. A consumer whose
  tests pin those texts changes them.
- Migration, major: `[changelog]` is a built-in table of the manifest, which
  `knowledge-architect-model` parses, so an extension that claimed a top-level table `changelog` no
  longer receives it: the manifest's resolve reads the table, whose
  key `categories` is required, and refuses one that does not deserialise.
- Migration, major: `cli::TranscriptShowArgs` gains the public fields `to`, `to_line` and
  `redact`, so a program that builds it by a literal adds them, `None`, `None` and `false` for the
  run it made before.
- New features, minor: `worklist --seeds-from` takes a plan document's directory or its `README.md`, and
  seeds from that `README.md`'s section "What is already decided"; it refuses a harvested slice.
- New features, minor: `changelog <package> --from <version> [--to <version>] [--package <name>]…` prints
  the changelogs of the packages a Cargo project depends on, over the versions above `--from`, up
  to `--to` included where given, `Next release` never, in the layout of an assembled changelog
  with no generated header, the named package first under each category, then the others by
  package name. It reads the resolved graph by `cargo metadata --format-version 1 --manifest-path
  <root>/Cargo.toml --locked --offline` at the project's root, so it writes no file and reaches no
  network, and each package's `CHANGELOG.md` beside its `Cargo.toml`, in its newest version, each
  package's entries placed by the categories and the unclassed versions its own preamble states.
  It reads every package whose `repository` equals the named package's, the named package alone
  where it sets none, or, with `--package`, exactly the named set. A package with no readable
  `CHANGELOG.md`, naming the file, every line of a preamble of no shape the read takes and every
  line the parse could not read, whatever its section, and, in a section of the range, an entry of
  a category its preamble does not list or with no tag in a classed version, each naming the file
  and the line, are reported after the layout, exit 1. A root with no `Cargo.toml` is exit 2, since
  it holds no Cargo project for the command to read; Cargo's failure, as over a lock file that a
  pin's edit left stale, is exit 2 with Cargo's message and the repair of `cargo fetch`, and so is a
  name the graph does not hold; a value of `--from` or `--to` that is no version, and a `--to` not
  above `--from`, are refused while parsing, exit 2.
- New features, minor: a passing `worklist --verify` writes `closing-sections.md`, every report's
  `## Decided` and `## Met outside the task` in the order of `agents.txt`, at every occasion. Each
  verdict file holds its act verdicts whole under `## Act verdicts`, then its light verdicts,
  `constrains` or `touches` with the action `respect` or `none` and an empty `owner-question`, as
  their lines under `## Light verdicts`, with no entry text; the line `--verify` prints per subject
  counts its act verdicts.
- New features, minor: `declared::PlanKind`, `declared::DELIBERATION_FILE`,
  `declared::DELIBERATION_SECTIONS`, `listing::frozen_file`, `listing::frozen_at`,
  `listing::frozen_document`, `listing::Frozen`, `Model::frozen`, `Model::set_frozen` and `table::Anchor::is_milestone` in
  `knowledge-architect-model`.
- New features, minor: `slashed` in `knowledge-architect-model`, and in the module `extension` of
  `knowledge-architect-check` and `knowledge-architect`, spells a project-relative path with `/` on
  every system, as the checker spells every such path it prints or writes in a repair; an extension
  that writes one into a finding or a generated file calls it, where `Path::display` would write
  `\` on Windows.
- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.
- New features, minor: `Manifest::citation_free`, `declared::CitationFree`, `declared::Glob`,
  `declared::Level` and `table::INSTRUCTIONS_KIND` in `knowledge-architect-model`.
- New features, minor: `Manifest::changelog`, `declared::ChangelogTable`, `Model::changelog_crates`,
  `Model::set_changelog_crates`, `listing::keeping_row`, and the module `changelog` in
  `knowledge-architect-model`: the changelog crates read from Cargo, the parse of a crate's
  changelog, its expected preamble and its read with no manifest, `read_preamble`, the assembled
  file's text, its layout with no header over crates each placed by a table of its own,
  `assembled_body_by_table`, the entries of a section it has no place for, `unplaced`, and the
  refusal its writers share.
- New features, minor: `changelog`, `ChangelogRequest` and `VersionRange` in
  `knowledge-architect-query`, the logic of the command `changelog`, and `cli::ChangelogArgs` with
  the variant `cli::Command::Changelog` in `knowledge-architect`, a binary that flattens
  `cli::Command` offering the command with no change.
- New features, minor: `transcript show --to <text>` and `--to-line <n>` end the output at a
  message, and `transcript show --redact` replaces the machine's private data in everything it
  prints, reading the owner's terms and an opt-in from the user-level file `redact.toml`, and
  prints the counts of the replacements last. The file sits under
  `$XDG_CONFIG_HOME/knowledge-architect` where that variable holds an absolute path, else under
  `~/.config/knowledge-architect`, and under `%APPDATA%\knowledge-architect` on Windows.

## 0.10.0

- Migration, patch: the findings on the installed agent files, one missing, differing or unshipped, a
  deletion of one not staged, and a root CLAUDE.md that does not import the primer, no longer stop a
  run in phase 2: the last phase reports them, beside every other finding, in a check named `agents`
  on the `checked:` line, and a reference to what a missing file defined is reported beside them.
  `index`, `index --staged`, `id`, `worklist`, `new-component`, `check --fix`'s generated files and
  an extension's `prepare` no longer wait for them. A consumer's test that pins a stop in phase 2 on
  such a file changes.
- Migration, minor: the primer's import line counts only as the root CLAUDE.md's first line, exactly,
  with no space before or after it; anywhere else, the check `agents` reports that the root
  CLAUDE.md does not import the installed primer on its first line. A project moves the line to the
  top of the file, above its title. This holds for every project the consumer's tests build, mock
  projects included. `init` writes the import line first, then the title.
- Migration, major: `show` refuses a goal or the root's goals home written with an anchor, exit 2, as
  malformed; `id`, `show` and `worklist` print a goal as `goal@<id>`; and `worklist` gives every
  agent the root's goals as title lines, and no other.
- Migration, major: `worklist --verify` judges reports whose lines give each entry a verdict, an
  `against`, an action, an `owner-question`, a quotation of the entry's text and a reason, after the
  seed field, with `## Decided` and `## Met outside the task` closing each report, and refuses a
  report filled with a grade and a relation; it writes `verdicts-<subject>.md` per subject of the
  work and `generated-lines.md`, or `gaps.md` and `fit-lines.md` at a design audit, and no longer
  writes `bears.md` and `may-bear.md`. A project whose own skill, agent or script names those two
  files, or the grades `bears` and `may-bear`, rewrites it to the verdict files and the verdicts, as
  the record searcher agent describes them.
- Migration, major: `transcript list` and `transcript search` refuse a `--since` date that is no day of the
  calendar, such as `2026-13-45` or `2026-02-30`, exit 2, where they took it as text and answered. A
  script that passes such a date passes a real one.
- Migration, major: `cli::run` refuses a value of `cli::CheckArgs` that sets both `fix` and `staged`, and a
  value of `cli::WorklistArgs` that sets a bound or a seed beside `verify`, as the command line does. Before, a
  value built by hand with both of the first ran as `fix`. A binary that builds no such value changes nothing.
- Migration, major: the module `knowledge_architect::testing` leaves. An extension's tests add the package
  `knowledge-architect-testing` to their dev-dependencies, at the exact version of `knowledge-architect`, and import
  `foundation`, `run_with`, `Phase`, `Report`, `Stop`, `Structure` and `CHECKS` from `knowledge_architect_testing`.
- Migration, major: `cli::WorklistArgs` gains the public fields `work`, `subjects`, `since`,
  `seeds_from` and `check`, and `cli::run` refuses a value that sets any of the first four beside
  `verify` or `check`, or `check` beside `out` or `verify`. A program that builds the struct by a
  literal adds them, empty or `None` for the run it made before.
- Migration, major: `cli::TranscriptShowArgs` gains the public field `from_line`, the flag
  `--from-line`, so a program that builds the struct by a literal adds it, `None` for the run it
  made before.
- Migration, major: `RetiredForm` and the variant `Observation::Retired` leave the `document`
  module of `knowledge-architect`, since no scanner rule reads the form they carried. A program
  that names either drops it.
- Migration, major: `Parsed::trouble` holds an `Option<Trouble>`, where it held an
  `Option<String>`. `Trouble`, exported by the `document` module, holds the statement, `what`, and
  its repair, `action`. A program that read the string reads `what`, and `action` for the repair.
- New features, minor: the package `knowledge-architect-create` holds the logic of `init` and `new-component` as typed functions,
  and the rule on a project's name, `check_name`, which a declaration calls while parsing.
- New features, patch: the refusals name the repair of each cause: a commit's tree that does not load
  under `commits`, by a range reaching before the manifest, a git read or an extension; a manifest
  the staged tree or a commit holds as a symbolic link or a submodule, replaced by the file; the
  staged tree's under `check --staged`, `index --staged` and `check --fix`, on the line under the
  reason; a range that does not resolve, fetching or correcting each revision it names; a citation
  of a range commit by SHA, writing enough digits; a binary of another version, or one refused a
  `"fixture"` or `"self"` pin; a missing or symlinked destination of a generated file; a staging of
  the generated files git refuses; an extension that cannot prepare, under `check`, `index` and
  `check --fix` too; the note on untracked files names the findings' own repairs.
- New features, patch: `init` outside every git worktree names each file of the installer's namespace it removes, as
  `fixed: removed <path> (installed)`, since no git holds a copy of it.
- New features, patch: the `checker source:` line of `check` and the `cargo clean` of the refusal of a foreign build name `query`,
  `transcript` and `create`.
- New features, minor: `transcript` labels a shell command the owner ran with the `!` prefix `owner-shell`, a role `--role`
  takes, and its output `injected shell-output`; it labels an interrupt that carries no `interruptedMessageId`
  `owner-interrupt` by its whole text, shows the first line of a forked subagent's file as `injected fork-context`,
  naming the parent's line up to which the fork inherits its context, in place of the copy of the parent's dispatching
  call the fork's file holds, and labels the message lines of a file with no field `unlabelled`, where it labelled
  them by a leading tag.
- New features, minor: `worklist --out` takes `--work <path>` for each file of the work, whose words leave
  the bound, `--subject <id>` for each subject of the work, `--since <commit>`, which marks the entries
  whose file changed since the commit, and `--seeds-from <plan>`, which takes as seeds the design and
  declared-register entries a plan document's section "What is already decided" cites; it writes
  `work.txt`. It packs by search unit, each Component and declared location, a search unit above half
  the bound getting agents of its own, gives an agent the heads, the entries of declared registers
  and the `rejected` entries its entries cite and another agent grades, read only, and the goals as title lines, the goals graded by goal agents,
  under a default bound of 40,000 words, where it was 25,000.
- New features, minor: `worklist --check <dir>/agent-<n>` judges one agent's report by the rules of
  `--verify`, with the same findings, and writes and removes no file, so a record searcher checks
  its own report while the other agents still fill theirs.
- New features, minor: `transcript show --from-line <n>` starts at the first kept line numbered `n` or above, such as the
  agent's line where a piece of work begins; it excludes `--from`.
- New features, minor: the header of every `transcript` verb names each text the harness cut before writing it, with its
  file and line, the count of characters left out, and the file the harness names as holding it whole; the output
  of a command the owner ran is read for none.
- New features, patch: `transcript search --role tool` keeps the tool lines, where it kept none; two `sessionId`s
  sharing their first 8 characters take two handles, `#2` on the later, where they took one and `show` named the
  first; `transcript show` prints the header before a session it cannot name; the header names, as a gap, each file a run over one project leaves out because its first
  chain line holds no `cwd`.
- New features, patch: `transcript` labels a command the harness writes with no `commandRun`, as `/compact` and `/restart` do,
  `owner-command`, named by its `<command-name>` tag, and its output `injected command-output`, where it labelled the
  `user` lines `unlabelled` and reported the `local_command` lines as a gap.
- New features, minor: the package `knowledge-architect-model` holds what knowledge-architect reads of
  a project, the manifest, the walk, the parse, the entity table, phases 1 to 3 and the resolver, for a
  tool that needs them and no check. Every public path of `knowledge-architect` stays. `Model` and
  `Manifest` are that crate's types, so the methods of theirs the checker calls, such as
  `Model::listing`, are public through `knowledge-architect` too. The summary's checker-source line and
  the `cargo clean` of the foreign-build refusal name the crate.

## 0.9.0

- Migration, major: every command asks git about the repository the project's directory lies in, and
  no longer honours `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY` or
  `GIT_ALTERNATE_OBJECT_DIRECTORIES`. A project whose repository git finds only through these
  variables, with no `.git` at or above its directory, now gets exit 2, "not a git repository", from
  every command. Give it a `.git` that git finds from its directory, such as a `.git` file naming
  the git directory, `gitdir: <path>`.
- Migration, minor: a binary that dispatches the core's command enum, as the setup skill's
  maintenance crate and the crate documentation's extension example do, hands `Command::Init` to
  `cli::init` before `cli::locate`, with the libraries and packages it gives
  `cli::refuse_a_foreign_build`. Without that arm the binary still compiles, and its `init`
  refuses inside a project and cannot run outside one. The setup skill's main and the crate
  documentation show the arm.
- New features, minor: `klarch init [PATH]` creates a project: its manifest, pinned to the binary that
  runs it, the installed agent files, and every document and register home the check requires,
  then the indexes and the check. It overwrites no hand-written file outside the installer's
  namespace and asks nothing; `--component` adds Components, `--command` declares the command,
  `--vcs` decides whether `git init` runs, and `--rust` adds the maintenance crate, its workspace
  and its cargo aliases. The core's README says
  what it refuses.
- New features, patch: `check --staged` run as a pre-commit hook judges the tree the commit records also in
  a linked worktree whose project lies in a subdirectory of its repository, `git commit -a`
  included, and a stray `GIT_DIR` no longer points the walk at another repository. `init` refuses
  `GIT_INDEX_FILE` alone.
- New features, minor: `klarch index --staged` names each generated file whose working copy is out of
  date for the working tree, with `index` as the command that rewrites it.
- New features, minor: `klarch commits` names, for a generated file two or more commits of the range
  fail on, the repair that reaches each: regenerate it at each and fold each regeneration into its
  commit.
- New features, minor: `klarch new-component <DIR>` adds a Component to a project: its line in
  `[project] components`, keeping every other byte of the manifest, and its documents and homes.
- New features, minor: `klarch worklist --out <dir>` writes the work list of a search of the whole
  record: every entry grouped into clusters rooted at a design home's subjects or a declared
  register's groups, packed into agents under a bound in words, with each agent's entries and the
  report it fills, and a snapshot of every entry as `show` prints it, and prints each agent's
  clusters with their loads; `klarch worklist --verify
  <dir>` checks the filled reports and, when they pass, assembles the entries graded `bears` into
  `bears.md` and those graded `may-bear` into `may-bear.md`.
- New features, minor: `klarch id <id>…` says whether each id is free, or lists every entity the project
  defines under it; it refuses an incomplete model.
- New features, minor: `klarch transcript list`, `show` and `search` read the session transcripts Claude
  Code writes: the project's sessions, cut where a new session starts, `/clear` included, each line
  labelled by its fields as the owner's, injected, the agent's, a dispatch or a tool's, and a header
  naming every line and value the command does not recognise. The core's README says how.
- New features, minor: `cli::init`, `cli::InitArgs`, `cli::NewComponentArgs`, `cli::Vcs` and the
  command enum's variants `Init` and `NewComponent`; and the agent-skills crate's `SNIPPETS`, the
  files the setup skill's Rust section shows.
- New features, minor: `cli::Command::Worklist` and `cli::WorklistArgs`.
- New features, minor: `cli::Command::Id` and `cli::IdArgs`.
- New features, minor: `cli::Command::Transcript`, `cli::TranscriptArgs`, `cli::TranscriptVerb`,
  `cli::TranscriptListArgs`, `cli::TranscriptShowArgs` and `cli::TranscriptSearchArgs`.

## 0.8.0

- Migration, major: `document::Observation` gains the variants `UnquotedReference` and
  `PlainWord`, and `BareName` is no longer recorded inside a quotation. A `match` over it adds the
  two arms.
- New features, minor: `anchors` lists every anchor of the project, the constructed ones included, with
  its kind and its path, and, under every anchor but a plan's, the home of each register it
  carries; it exits 1 when a home is missing.

## 0.7.0

- New features, minor: `show register@<anchor>@<register>` prints the home the tree holds, the register's
  shape and every site that cites it.

## 0.6.0

- Migration, minor: the installer's namespace holds every
  `.claude/workflows/knowledge-architect-<name>.js`: `install-agent-skills` writes and removes
  those files, and `check` compares them byte for byte with the shipped set, as it does the skills
  and agents. A project renames its own saved workflow of such a name.
- Migration, major: `check --fix` refuses, exit 2, or 1 where it already installed agent files, when
  the index differs from HEAD and a generated file it would write differs from the one the staged
  tree needs, or when the staged tree's generated files cannot be computed, and it refuses
  `--staged`. A script or a CI step that runs `check --fix` over a partly
  staged index handles exit 2, or runs `index --staged` first.
- Migration, major: `document::Observation` has a variant `BareName`, a backticked span that is
  one word in the id grammar. Code that matches the enum exhaustively adds an arm.
- Migration, major: `extension::Tree::Commit(&CommitTree)` is `Tree::Snapshot(&Snapshot)`, and
  `Snapshot::revision` says whether the snapshot is a commit's tree or the one git's index would
  commit. An extension renames the variant and the type; under `check --staged` it is prepared
  over a snapshot with `Purpose::Check`, and under `index --staged` and the comparison of
  `check --fix` with `Purpose::Index`.
- Migration, major: `cli::Command::Index` carries `IndexArgs`, and `cli::CheckArgs` has the field
  `staged`. Code that builds either by name adds the field.
- New features, minor: `check --staged` judges the tree git's index would commit, HEAD's tree with the
  staged changes, by `check`'s rules, and prints a `tree: staged` line; it says when nothing is
  staged.
- New features, minor: `index --staged` writes the generated files the staged tree needs into git's index,
  and touches no working-tree file, for a commit of part of the working tree.
- New features, minor: `extension::Tree` is `Clone` and `Copy`.

## 0.4.0

- Migration, patch: the summary of `commits` reads `<n> commits, <p> passed, <f> failed`, where it read
  `<j> judged, <f> failed`, and each commit's line reads `passed` where it read `judged`. A commit
  whose message alone carries findings now counts as failed, and its line names each source of its
  findings with its count. The verdict line and the exit code are unchanged. A script that reads
  the summary changes the words it matches.
- New features, minor: `show` resolves a `planned@<anchor>@<path>` reference, says whether its target now
  exists, and lists the plans that cite it. `show` on a path also lists its planned citations, and
  its citations written with or without a trailing slash.
- New features, minor: `Finding` implements `Hash`, so findings can be collected in a set.
- New features, minor: `CHECKER_VERSION` is the version of the core library, the value a project's
  `[project] checker-version` must hold. A test that copies a mock project out of its library's
  directory writes it into the copy's manifest.

## 0.3.0

- Migration, minor: `cli::refuse_another_version` refuses a run over a project whose
  `[project] checker-version` the binary does not satisfy. A project's maintenance crate or
  extension binary calls it in its `main`, after `cli::refuse_a_foreign_build` and before its
  match on the command, as the crate's template shows; without the call, that binary enforces no
  pin.
- New features, minor: `check` names, above its verdict, each file holding a finding that git does not
  track, and says to commit it, or to move it out or ignore it.

## 0.2.0

- Migration, major: `cli::Command::Check` takes its arguments, `Command::Check(CheckArgs)`. Code
  that builds or matches the variant by name writes `Command::Check(CheckArgs { fix: false })`, or
  matches `Command::Check(_)`.
- New features, minor: the reference kinds `spec` and `milestone`, carried by the anchor `plans`, and
  one anchor per milestone directory, carrying `spec` for its step specs. `show` prints a spec
  or a milestone document, and every reference to it.
- New features, minor: `check --fix` applies every safe fix before checking: it installs the agent files
  when one is missing, differs or is no longer shipped, writes every stale or missing generated
  file, lists each, then runs the check. An upgrade that removes a shipped file takes a
  `git add` and a second run.
- New features, minor: `--version` prints the version of the checker that runs, from any directory.

## 0.1.0

- the binary is `klarch`.
- the library and the binary are one crate, `knowledge-architect`, imported as
  `knowledge_architect`.
- `install-agent-skills` writes the shipped agent files and removes unshipped ones from its
  namespace.
- `install-agent-skills` refuses a symbolic link on an owned path, and a manifest holding a
  refused declaration.
- the public API is the crate root and four modules: `cli` for a binary's `main`,
  `extension` for writing an extension, `document` for reading a document's parse, `testing`
  for running the core over a mock project. Every other module is private.
- `cli::Gathered` gathers what a run reads before any check; `complete_working_tree`
  returns it.
- `cli::Command`, `extension::Inputs`, `extension::ExtensionReport` and
  `extension::Resolution` are non-exhaustive.
- the `testing` feature is removed.
