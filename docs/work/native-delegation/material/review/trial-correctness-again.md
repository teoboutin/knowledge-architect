# Correctness: do the repairs at 9ebdc7d66 hold?

Compared with f30975dda. Built in slot 1 and run on trial projects in trial/. Mutations in mut.sh, results in mut.log.
Questions: (1) state of findings 1 to 6, (2) new defects in what the repairs touch, and whether tests would notice.

## 1. The earlier findings

| Finding | State | Evidence |
| --- | --- | --- |
| 1 Links on a role page | Resolved for the reported cases | `[g]: ../../../../docs/goals.md`, with a title, in angle brackets or inside a list item, and `](<...>)` now generate and point at the right file. A root-relative link gets advice that works. Rare valid forms are still refused, see B. |
| 2 `generate --staged` and .gitignore | Left as a limit | The original sequence still exits 0, `check --staged` and `commits` pass, and a clone fails with 12 findings. The message now says to stage the rule. Doing so gives a clone that passes. The advice is accurate, but nothing says what happens without it. "stage it" can be read as the generated file. |
| 3 Relative link in a description | Resolved | `[goals](../../docs/goals.md)` is right in the README, the Claude definition and the Codex definition. |
| 4 Link to the root | Resolved | `[all](.)`, and `.#x` with a fragment. |
| 5 Doc comment | Resolved | The comment is back on `refuse_overlaps`, and `# Errors` names the new refusal. |
| 6 Recipe untested | Resolved for `generate` | shared_checks applies the recipe, and the wrong recipe now fails it. `init` gives the recipe too, and following it works. That copy has no test. |

## 2. New defects

### A. Ordinary text is rewritten as a path in a definition (demonstrated, introduced by 25402b51e)

Where: `target_start` in crates/knowledge/methodology/src/handbook/definition.rs. Any line outside a fence that starts with
`[label]: ` counts as a link definition. A footnote, or a sentence CommonMark does not read as a definition, matches too.

Reproduce, with these lines in the source of a project role:
    [Optional]: read the file first.
    [^1]: The survey covers it.
The definition receives:
    [Optional]: .knowledge-architect/handbook/roles/project/read the file first.
    [^1]: .knowledge-architect/handbook/roles/project/The survey covers it.
The description `[Beta]: use to watch` becomes `[Beta]: .knowledge-architect/handbook/use to watch`.
`generate` and `check` pass. The handbook page keeps the right text.

Consequence: the agent receives a corrupted instruction and nobody is told. At f30975dda these lines were left alone.
The new comment, "a form missed here is refused rather than published wrong", does not cover text changed by mistake.
No test has such a line. Footnotes are the likeliest real case. I found none in a real project.

### B. The new hint does not help with three valid forms (demonstrated, low)

`[g]:../general.md` without a space, and a definition inside a block quote, are refused. The hint says to write the link
on a single line relative to the page, which it already is. A target on the next line is refused with correct advice.
The hint also offers "a `handbook:` link". That works inline. `[g]: handbook:roles/general.md` is published raw in the
page and the definition, and check passes. That behaviour is older, but the advice now leads there.
Converting to an ordinary inline link works in every case.

### Would the tests notice?

Caught: link definitions not rewritten, angle brackets not skipped, empty root link, description not rebased,
case not folded, wrong recipe in `generate`.
Survived: refusal of handbook-src removed (untested before too), staging advice removed, wrong recipe in `init`.
Selection: cli tests init and setup, unit tests of methodology, check and model. The rest was not run under mutation.

## Other checks that held

- `new-component` refuses differently cased spellings of the owned directories, and AGENTS.md. It accepts
  `.claude/agents/knowledge-architect-x` and `crates/a`. `init` refuses `agents.md/x` and a cased definition directory.
- The recipe in setup.md is the one tried here. authoring.md describes the link base correctly for inline links.

Not examined: a file system that ignores case, and whether a harness loads the definitions.
The slot is unchanged at 9ebdc7d66 and no process of mine is running.
