# Review — design register migration and typed design reader (Steps 3–4)

Scope: `207387738..HEAD` (416588361) plus the uncommitted working-tree changes
(strict design gaps in `check/registers.rs`, migration inventory, `create`
writing a design directory, `legacy-records = true` in this repository).
Read: `docs/plans/engineering-knowledge/recording.md` (Steps 3–4, transition rules),
`model/src/design.rs`, `model/src/entity/design.rs`, `records.rs`,
`check/src/commands/migration/design.rs`, `check/src/check/registers.rs`,
`query/src/{design,partition,show,audit}.rs`, CHANGELOG entries.

Method: I built a release binary in my own target directory
(`/home/teo/.cache/claude-tmp/design34-review/target`). I ran experiments in
fresh `klarch init` projects under
`/home/teo/.cache/claude-tmp/design34-review/e1..e7`, created by `mk.sh` in
that directory. I ran no gates or test suites and made no project edits besides
this file.

## What holds up

- **The conversion of this repository (416588361) is faithful.** Diffed with
  rename detection, the only non-README content changes are 89 `## …` lines
  that gain a trailing `` `group:…` `` with the title unchanged (89 removed, 89
  added, no title mismatch). The README changes are only list rows becoming
  `design-area@` spans, new `# Design of X` maps, and the one journal README
  link. No subject text moved or changed.
- Duplicate subject slugs, missing slugs and one-word slugs are all reported
  by `check`, and `partition` refuses them. On these cases I found no tree that
  passes `check` but makes `partition` refuse (tested in e5).
- Duplicate group ids across areas, area/group name sharing, unknown tags and
  repeated tags are diagnosed (e3).
- Migration is conservative where it can't be sure. It refuses relative links
  in a moved single file, non-simple map rows (prose bullets, several links on
  a row, tables and numbered lists), both home shapes present, invalid or
  conflicting explicit names, and dirty or hidden sources. Allocation reserves
  area names first and adds `-2`, `-3` suffixes (e1: `storage`, `storage-2`).
  ATX closing hashes are kept after the marker, and the result still parses.
- Moving a single file breaks incoming links, and the checker catches the
  broken paths. `path@…@docs/design.md` spans were already flagged before the
  move (e4).
- `new-component` next to a legacy root `docs/design.md` still works (e7).

## Findings, strongest first

### 1. An existing directory design with conventional file names fails phase 3 inside the legacy window, and migration offers no way out

`model/src/entity/design.rs:66-80` (`collection` → `InvalidDesignName`) runs
whether or not `legacy-records` is set. `check/src/commands/migration/design.rs:76-82`
then refuses with "repair the area name".

Before this change, the directory shape had no rule on file names. Any
adopter whose design directory holds `API.md`, `run_model.md`, `v1.0/…` or a
nested `storage/README.md` (area id `storage/README`) now gets:

```
phase 3: 7 finding(s); phase 4 was not judged …
core/docs/design/API.md:1  invalid design area name `API`
core/docs/design/run_model.md:1  invalid design area name `run_model`
$ klarch migration design
inspect  core/docs/design  repair the area name "API"
```

(e3, with `legacy-records = true`.) Phase 4, which covers every reference
check, stops being judged until the files are renamed by hand. Renaming then
breaks incoming links. The changelog's upgrade text ("Each design register now
requires a directory, typed area map, …") doesn't mention renaming files.
`legacy-records` was the advertised way to upgrade gradually, but it doesn't
help with this rule.

Options: put the name rule inside the window (report it but don't stop at
phase 3 while `legacy-records` is set), or have `migration design` propose
renames and list the incoming links. At minimum, add it to the upgrade notes.
Treating a nested `README.md` as an area deserves its own decision: is it an
area or an introduction for the subdirectory?

### 2. Map conversion silently drops a link's heading fragment

`migration/design.rs:157-183`: `file = target.split('#').next()`, and the
row is rewritten to the area citation, so the fragment is lost. Comments in the
reader itself (`design.rs:134`) say legacy maps could point to a particular
heading.

e2: `- [Storage](storage.md#key-layout) — where keys live` became
`` - `design-area@core@storage` — Storage — where keys live ``. The preview
only said `line 10  design-area@core@storage`, and `check` passed. The
reader used to land on one subject and now lands at the top of the area.
This repository has no such links, so it only affects adopters. Fixes: refuse
a fragment (consistent with how the other non-simple rows are handled), or
convert it to a `design@` subject citation when the fragment matches a
subject's heading anchor.

### 3. Group markers change rendered heading anchors, and fragment links break without any diagnostic

The migration appends `` `group:storage` `` to `## Storage`. GitHub-style
anchors include code-span text, so `#storage` becomes `#storage-groupstorage`.
The checker never validates fragments. In e6, `[Storage](#storage)` inside the
moved file passed `check` after conversion, and so did a deliberately bogus
`#nothing-here`. In e4, `general.md#storage` from another file also passed.
This repository has 0 `.md#` links, so it is safe here. Adopters, and external
URLs into GitHub, lose these anchors silently. The plan worried about saved
partition selections ("Changing titles can break saved heading selections")
but not about rendered anchors.

At least list in-file `#…` links and incoming fragment links in the migration
preview. A fragment check in the checker would be a separate decision.

### 4. The map introduction is cut at the first bullet that mentions an area

`model/src/design.rs:142-151`: any line starting with `- `/`* `/`+ `/`[`/`` ` ``
that contains an area link or `design-area@` span ends `introduction`.
A premise list in the opening that mentions an area loses every bullet after
it. e2 map:

```
How core is built.

- Everything here assumes a single writer.
- Read [Storage](storage.md) before anything that touches keys.
- Network calls never hold a storage lock.

## Areas
…
```

`show register@core@design` printed the introduction as "How core is built. /
- Everything here assumes a single writer." Both the "Read Storage…" bullet
and the "Network calls never hold a storage lock" premise were gone. The same
truncated text is what `partition` delivers as the register premise
(`partition.rs` `design_items`). After conversion to spans, the bullet would
read `` - Read `design-area@core@storage` first… ``, which matches the same
rule. The real maps here all use "## Where to start", so the level-2 rule
fires first and nothing is lost in this repository today. The handbook now
tells writers to put shared premises in the register opening, so this shape
is likely in adopters. Suggestion: end the introduction only at the first
level-2 heading, or only at a list item whose *first* token is the area
reference. Make that the rule the migration writes.

### 5. `tag:` spans outside the one accepted position are ignored without a diagnostic

`design.rs:213-219` accepts only *trailing* spans, and `design.rs:284-294`
attaches headings only inside a subject. In e5, all of the following passed
strict `check` with no finding and produce no tag:

- `#### Why `tag:warning` now`, where the tag isn't last
- ``##### `tag:alternative` Prefixed``, where the tag is a prefix
- `#### Beware `tag:warning`` in a group introduction, before its first subject
- (by code) a tag on the `###` subject heading itself

`UnknownTag` and `RepeatedTag` only fire on headings the reader already
attached. The plan's caveat says an empty search "cannot establish that
nobody considered an alternative". These cases are worse than that: the
writer did declare one, and Step 5's warning outline will miss it. Suggestion:
diagnose any `tag:` span in a design heading that the reader doesn't attach,
covering position and level, while the vocabulary is still new.

### 6. A second level-1 heading in an area drops text and misattributes subjects

In `design.rs:243-297`, text under a later `# Appendix` before the next
group belongs to no introduction and no subject. The subjects after it keep
the previous group. e5: "Appendix premise that applies to everything above"
was missing from `partition --bodies`, and `Tail` was listed as
`subject: Keys` with the Keys group premise. `check` passed. This is an edge
case, but it is silent. Either diagnose a second `#` in a design area, or
treat it as closing the group.

### 7. (Judgement) One `legacy-records` flag now covers two windows with different lifetimes

The uncommitted `knowledge-architect.toml` sets `legacy-records = true`
"while existing design subjects gain meaningful internal headings". That same
flag re-admits Summary/Details issues, the legacy issue kinds and
`rejected`/`tripwire` homes (`check/README.md:219-224, 353-356`,
`manifest/registers.rs:169-177`). Adding meaningful headings to about 618
subjects is editorial work that will take months. The old-record window was
meant to be short. While the design window stays open, this repository and any
adopter in the same position accept a new old-format issue without complaint.
The plan chose "Extend the existing legacy-records window" on purpose. I raise
it because the cost only becomes visible now that the window is long. A
separate, design-only switch would decouple them. A related point for the
owner: `UnstructuredDesignSubject` requires a level-4+ heading even on a
600-byte subject, which pushes writers toward filler landmarks. The plan's own
words were "without inventing arguments".

### 8. (Nit, cheap only now) The mechanical names have frozen presentation artefacts

`docs/design/*.md` has, for example,
`group:6-this-repository-s-agent-configuration` and
`group:1-the-components-and-how-they-depend-on-each-other`. Ordinals and
`'s` → `-s` are now citation identities. Allocation also maps `C#` → `c` and
`Données et état` → `donn-es-et-tat` (e1). Nothing cites
`design-group@knowledge-architect@…` yet (`git grep`), so renaming is free
today and gets more expensive after Stage II. Consider stripping a leading
`\d+\.` and dropping apostrophes in `allocate`
(`migration/design.rs:27-44`), or editing these by hand.

## Smaller observations (no action needed unless convenient)

- `design_gaps` reports `UnmappedDesignArea` at `README.md:1` even when the
  README is absent. Phase 2 probably reports the missing head first.
- In strict mode `heading_home` returns early (`registers.rs:155-160`), so an
  unreadable `.md` in the design directory no longer gets `UnlinkedSubdocument`.
  The parse failure is presumably reported elsewhere.
- `migration design --apply` applies edits component by component and stops
  at the first I/O error. Sources are required to be clean, so `git restore`
  recovers, but a failure leaves the tree half-converted.
- A legacy single file with an explicit `group:general` isn't flagged by
  `check`, but migration refuses it because `general` is reserved for the
  area. That is reasonable. The checker could warn earlier.

## Limitations

- No gates, no `cargo test`, no Windows path checks (`replace('\\','/')`).
- I didn't independently re-run the 618-subject parallel comparison. The
  claim that the conversion is faithful rests on the diff of the move commit.
- I didn't verify the `history`/`commits` behaviour on the branch's earlier
  commits under the strict rule. The plan already notes they fail.
- Step 5 (tag selection, warning outline) isn't built. Findings 5 and 3 are
  judged by what that step will need.
- The experiment projects are left in
  `/home/teo/.cache/claude-tmp/design34-review/` (e1–e7, `mk.sh`, release
  binary under `target/`). Delete them when done.
