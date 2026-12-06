---
kind: design
---
# Nothing states which part of a command's printed output is a contract

## Summary

The versioning policy classes changes to "a command" without saying which part of a command's
behaviour is its usage. The owner's take, not yet a ruling, is that printed output is not a stable
interface, apart from documented exceptions such as the verdict line, and that data a user needs is
offered in a stable, documented machine-readable form, or by a function of the library. That policy
is not designed or recorded yet.

## Details

### What

Instances seen:

- `commits` changed its summary from `<j> judged, <f> failed` to
  `<n> commits, <p> passed, <f> failed`, and a commit whose message alone carries findings now
  counts as failed. The verdict line and the exit code are unchanged. No row of the table of
  `design@knowledge-architect@versioning-policy` names a change to a command's printed report: the
  patch row excludes a change to a command, the minor row takes only a change that adds, and the
  major row takes "a command change that breaks existing usage" without saying whether parsing the
  report is usage. The change was classed patch, with a changelog entry, on the owner's ruling
  below.
- Two lines added to a command's output in the 0.3.0 release, classed two ways. `check` gained a
  note naming each file that holds a finding and that git does not track; it is classed `cli`,
  minor, as an addition that changes nothing existing. The refusal of a foreign build, in
  `path@check@src/build_origin.rs`, gained a line naming how to prevent it, and was left without
  an entry, as a patch.
- A consumer's extension tests asserted text `check` prints, and the consumer's owner ruled
  mid-review that they assert none: W5 of 2026-10-07-thaum-mock-reduction-workflow. The
  section "Testing an extension", now in `path@testing@src/lib.rs`, said nothing of printed output; it now sends a test to the
  public fields `Report::checks`, `Report::not_run` and `Report::summaries`, from which the
  `checked:`, not-run and summary lines are printed. It says nothing yet of which printed text is a
  contract.
- Under that ruling, one property of the consumer's binary had no observation left: which
  checker-source directories it passes to `check`, printed only as the `checker source:` line.
  `cli::run` returns an exit code and no `Report`: C1 of the same file. The workaround on the
  consumer's side: the binary computes the list in a function of its own, and a test calls that
  function. It tests what the binary passes, not what `check` does with it.
- A fix toward a documented exit code: `--since` of `klarch transcript` refused an impossible date
  such as `2026-13-45` with exit 1, while `path@cli@README.md`'s exit table put it at exit 2; the
  branch that made it exit 2 classed the change major, reading "a command change that breaks
  existing usage" literally, from 2026-11-12-knowledge-architect-value-checks-while-parsing P2.
  The release's other entries made its bump a minor, so the class changed no number. Whether such
  a fix is classed by the contract it meets or by the code it changes turns on which part of a
  command's behaviour is its usage, so the row this entry's discussion gives the exit code answers
  it.

`klarch transcript` declares its text and its `--json` output no contract, as `anchors` and
`worklist` declare theirs, per `design@transcript@transcript-query-verbs`: the policy this entry asks for
decides whether its JSON becomes one.

`klarch worktree take --json` prints one JSON object, `{"take", "commit", "slots": [{"agent", "kind", "slot", "path",
"target", "scratch", "jobs"}]}`, which the installed text has a dispatching session copy into each agent's brief and a saved
workflow take whole as its `args`, as `path@worktree-pool@src/take.rs` documents it: an output the installed text reads,
which the policy this entry asks for makes a contract or replaces by a library function.

Two READMEs state an output contract: `path@check@README.md`, for `check`, the order
of the summary, the findings and the verdict line; and `path@cli@README.md`, for a generated file-register index, written
by `index` and `check --fix`, its shape, per `design@model@a-file-register-index-is-rows`, whose text
`check` compares, line endings apart, per `design@check@generated-text-compared-without-line-endings`. Nothing
states whether the words of a printed summary are one.

Suspected mechanism: the policy names commands as a surface, and a command has several parts (its
arguments, its exit code, its verdict line, its report text) with no statement of which are
stable.

The owner's ruling, verbatim: "My take on this usually is that output of commands is not advertised
as stable public API (even the contrary, users are warned about avoiding parsing the outputs), with
the possibility of documented exceptions left open (like the verdict). Instead, the project should
be able to output data in a stable, documented machine readable format (or output of the function
in the code), when users may need to access it. Designing this policy precisely and conforming to
it would need a design discussion IMO." On the instance above: "make the change we just did a
patch, but still write an entry about it in the CHANGELOG, because the ruling I just gave was not
yet official."

### Why it matters

`design@knowledge-architect@versioning-policy` cannot class a change to a command's report, so each
such change is classed by the nearest reading, and two changes of one kind already took two classes
in one release. Under 0.x a patch and a minor are different numbers, per
`design@knowledge-architect@zero-x-minor-takes-the-second-number`, so the class decides what the
version tells a consumer that chooses whether to move its pin, which
`goal@every-target-project-can-adopt-it` relies on; every project pins the checker exactly, per
`design@agent-skills@exact-pin`. A consumer that parses a report has
no statement telling it not to.

### What would close it

Which parts of a command's printed output are stable, and the row of the versioning table a change
to them takes, are scheduled by `milestone@plans@consumer-interface`: under its thread on command
output, a printed line is internal unless a head names it, and its second slice writes that head,
which names the verdict line, the exit codes and each printed form the installed text has agents
read, and rewrites the versioning table. That slice then narrows this entry to what is left, or
closes it.

What is left here: a design discussion under `skill@knowledge-architect-design` whose outcome is
recorded, deciding which data gets a machine-readable form or a library function, such as the JSON
of `klarch transcript` and of `klarch worktree take --json`, where users are told so, and the row of
the versioning table a change to such a form takes.

### Re-entry point

That discussion, opened on the owner's word, at the latest before the project leaves 0.x under
`design@knowledge-architect@stays-at-zero-x`.
