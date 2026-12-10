%% The steps every occasion of the record search shares, hosted by the design, plan-execution and
%% retrospective-intake skills, per `design@agent-skills@search-steps-in-a-fragment`; each host
%% keeps its own inputs, its act per verdict and its record. The commands run by the session:
%% `design@agent-skills@the-session-runs-the-worklist-commands`; the one seed reviewer and the
%% rulings on its lists: `design@agent-skills@seed-review` and
%% `design@agent-skills@reviewer-additions-read-alone`; the workflow and the reports sent back:
%% `design@agent-skills@search-runs-a-saved-workflow`; the cases dispatched by hand:
%% `design@agent-skills@fallback-dispatch-line`; the reading of the verdicts:
%% `design@agent-skills@session-acts-on-the-verdicts`.
**The record search** reads a selection of the project's record against a piece of work. The
selection is computed by `{{command}} worklist` from the search's **seeds**, the entries the work
rests on or may change, each read with the entries that cite it and those it cites, and from its
**pull-ins**, entries read alone. Its searchers, `agent@knowledge-architect-record-searcher`, each
read whole the entries of one agent directory and give each a verdict. Run each command below
yourself, from the project's root, and read what it prints: a command that exits 2 did not run, but
where search step 5 says otherwise, and its last lines say why, an argument to repair among them.
`<scratch>` below is a new directory of your scratch space, outside the project.

**Edit nothing in the project's tree from the first step until the check of search step 5 passes**:
the seed reviewer and the searchers read the tree while they work, so an edit made meanwhile reaches
some of them and not others.

1. **The title listing.** Run `{{command}} worklist --titles <scratch>/titles`, with a `--seed` per
   seed, a `--planned` per planned file or a `--component` per Component, and `--seeds-from` at a
   design audit, as the occasion gives them. It writes `titles.md`: the seeds, numbered; the entries
   the search will read, each with the numbers of the seeds that select it; and every other entry,
   each by its title, an issue with its trigger and its re-entry point and a tripwire with its
   firing clause.
2. **The seed review.** Dispatch one `agent@knowledge-architect-seed-reviewer`, with the files of
   the work, the path of `titles.md`, the occasion, and a new directory of your scratch space as its
   own. It judges on the listing alone and returns the seeds it doubts, each with its reason and the
   entries reached through that seed alone that still bear on the work; the entries the search would
   miss, each with what in the work meets it and whether the work changes it; and what it met
   outside its task. A reviewer that returns no lists is dispatched again: the search does not go on
   without them, since what it would have named is then missed with no report. Check each claim
   against the listing and the work as you check your own, then rule:
   - an entry the search would miss is a pull-in, read alone; make it a seed only where the work
     changes it, since a seed brings its neighbours into the search;
   - a doubted seed you gave with `--seed` and drop leaves the search, and each entry the reviewer
     names as reached through it alone and still bearing becomes a pull-in; a doubted seed you keep
     stays, and so does one `--seeds-from` gives, whose doubt the skill of the occasion rules on.
3. **The work list.** Run `{{command}} worklist --out <scratch>/search`, with a `--work` per file of
   the work, a `--subject` per subject, a `--seed` per seed, a `--pull-in` per pull-in, the same
   `--planned`, `--component` and `--seeds-from` as search step 1, and `--since` at a design audit.
   It prints one line per agent directory, `agent-<n>`, and its notices.
4. **The searchers.** Run the saved workflow `knowledge-architect-record-search`, with the `args`
   `search`, `<scratch>/search`, and `agents`, every `agent-<n>` search step 3 printed. It
   dispatches one searcher per agent directory, in parallel, and returns per agent whether it wrote
   its report, or its report as `reportText` where the harness refused every write of it, and as
   `silent` each agent that returned nothing. Write each `reportText` whole and verbatim into its
   `<scratch>/search/agent-<n>/report.md` through a shell redirect, `cat > <path> <<'<delimiter>'`,
   with a delimiter the text holds on no line of its own: the harness can refuse a file named
   `report.md` written with the file tool. A text the harness cut short fails the next check, like a
   silent agent's empty report, and goes back with the others.
5. **The check.** Run `{{command}} worklist --verify <scratch>/search`. Exit 0: every report passes,
   and it wrote the outputs below. Exit 1, or exit 2 on a line of a report it cannot parse: each
   line that names the `report.md` of a directory `agent-<n>` is a finding on that report. Run the
   workflow again with `agents` the agents whose reports fail and `findings`, per agent, its lines,
   verbatim, as one text; then the check again. A check that stops on a line it cannot parse judges
   no report after it, so a later run can name a report the earlier one did not. Each report goes
   back at most twice: where one fails a third time, or the check exits 2 on anything but a report,
   the search fails, and you report it so, with the check's output. Repair no report yourself: its
   verdicts are its searcher's judgement.
6. **The outputs.** The check writes into `<scratch>/search`:
   - `verdicts-<subject>.md` per subject: under `## Act verdicts`, each verdict you must reason over
     to act on, with its entry's text and every reference to it; under `## Light verdicts`, each
     `constrains` or `touches` verdict with the action `respect` or `none` and no `owner-question`,
     which asks the work only to keep within the sentence it quotes, as its line with its quotation
     and its reason;
   - `generated-lines.md`, one line per entry given a verdict other than `unrelated`, a seed's
     marked `(seed)` and a pull-in's `(pull-in)`, or, at a design audit, `gaps.md` and
     `fit-lines.md` in its place;
   - `closing-sections.md`, every report's `## Decided` and `## Met outside the task`.

   Read the verdict files yourself, or hand them to agents you dispatch: read each act verdict with
   its entry, and run `{{command}} show <reference>` on a light verdict whose line looks like a
   downgrade. Check each verdict as you check your own claims, then act on it by its action, as the
   skill of the occasion says. Put each `owner-question` to the owner as `primer@question-authority`
   says. Carry each item of `closing-sections.md`, and each the seed reviewer met outside its task,
   into your own sections.

**Where you cannot run the saved workflow**: inside an agent, which holds no `Workflow` tool; where
the permission mode refuses the run; or without an opt-in for that tool, which a standing
authorization in the user's or the project's instructions gives. Then dispatch at search step 4 one
`agent@knowledge-architect-record-searcher` per agent directory yourself, in parallel, each with the
prompt that the function `briefs` of the script of the saved workflow
`knowledge-architect-record-search` builds for it, read from the script, and act on what each
returns as search step 4 says; at search step 5, dispatch each agent whose report fails again the
same way, with the prompt `briefs` builds from its findings.
