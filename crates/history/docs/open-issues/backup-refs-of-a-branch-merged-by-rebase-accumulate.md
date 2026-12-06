---
kind: question
---
# The backup refs of a branch merged by a rebase merge hold commits no ref holds, so `backups` never drops them

## Summary

Each `klarch history reword --apply` leaves a backup ref under `refs/klarch-history/`, whose old
commits no other ref holds once the rewritten branch is pushed, and none ever will once the branch
reaches the main branch by a rebase merge, whose commits take new ids. So `klarch history backups`
marks it as holding a commit no other ref holds, never selects it by age and refuses to drop it by
name. The backup refs of every merged branch then accumulate in each clone that ran a rewrite. Should
`backups` drop a backup ref whose commits' changes all reached the main branch, or does a procedure
remove them?

## Details

### What

`design@history@old-head-kept` has every rewrite create
`refs/klarch-history/<command>/<branch>/<UTC YYYYMMDDTHHMMSSZ>` at the old head, and no command
drops a backup ref by itself. `design@history@backups-drop-only-what-another-ref-holds` has
`backups --older-than <n>d --apply` and `backups --drop <ref> --apply` drop a backup ref only where
another ref holds its commits, by `commits_only_reached_by` of `git`; a `--drop` naming a backup
ref that holds a commit no other ref holds refuses the run, exit 1. Deleting such a backup ref is
left to the owner, `git update-ref -d <ref>`.

After a reword, the old commits from the first named commit on are reached by the backup ref and
by no ref of the branch, which now names the new commits; a remote-tracking ref of the branch holds
them only until the rewritten branch is pushed over them. A repository whose main branch takes
rebase merges, as this repository's does under `design@knowledge-architect@rebase-merge-alone`,
gives the merged commits new ids again, so the main branch reaches none of the old commits either,
and once the branch is merged nothing that the work leaves will ever hold them. So:

- `backups` lists every such backup ref as holding a commit no other ref holds;
- `--older-than` never selects it, whatever its age;
- `--drop` names it and the run is refused, exit 1.

Neither `instructions@git-workflow` nor the installed review skill names `backups`, so a session
that follows them never runs it; each reword the procedure asks for adds one backup ref.

Not established: how many backup refs a clone gathers over a year of work, and whether their number
costs anything measurable (the refs are loose files under `.git/refs/klarch-history/` until
`git pack-refs` packs them, and they keep their commits from `git gc`).

### Why it matters

Each backup ref keeps the old commits of a rewrite reachable, so `git gc` never removes them, and
`backups` lists them all on every run, each marked as the only holder of its commits, which reads
as a loss to avert though the commits' changes are on the main branch. A session that wants the
list to show only what matters can reach that state only through `git update-ref -d`, which
`goal@the-owner-decides` reserves to the owner. It strains
`design@history@backups-drop-only-what-another-ref-holds`, whose holder test counts the main
branch as a holder only of the very commits it reaches, not of commits whose changes it carries
under other ids.

### What would close it

One of:

- a ruling, under `skill@knowledge-architect-design`, on whether `backups` may drop a backup ref
  every commit of which past the merge base has its change on the main branch, read by `git
  patch-id` or `git cherry`, and with which evidence in its plan; or that it may not, recorded as a
  design not kept in `register@history@rejected`;
- or a procedure, in the installed text or in this repository's `instructions@git-workflow`, that
  says who removes such backup refs and when, decided under
  `skill@knowledge-architect-agent-configuration`.
