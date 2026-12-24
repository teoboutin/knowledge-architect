# Directory registers, entry anchors, opt-in and carrier-root homes: what led to them, and what is left

Subject c747a204f, compared with 4a55080fe. I wrote the reconstruction (section 2) before opening
docs/plans/engineering-knowledge. Two lines of its investigation.md (394 and 696) reached me earlier
through a repository-wide grep. I then read the owner conversation, and last the passages of the plan
on custom registers, README roles and history recovery.

Labels: **[R]** recorded at the time. **[X]** I ran it. **[C]** read in current code or text. **[I]** my inference.

## 1. Main conclusions

1. The four mechanisms answer four different problems. The current accounts blur them.
2. The motivating game-design case no longer needs a directory register. The `subject` shape covers it,
   and adds nesting, inherited introductions and supporting files. [X]
3. The reason now recorded for keeping the directory shape is false as told to the owner. It cannot
   carry "several subordinate registers": the checker refuses a second one. [X]
4. What an entry anchor still gives, and `subject` does not: a separate id namespace per entry, and a
   carried *file* register (one collection of small records per entry). [X]
5. No real use of `shape = "directory"` or a declared `dir = "."` is recorded here. I did not inspect
   Thaum or the game project, so this does not establish that they can be removed.

## 2. What led to each mechanism

| Problem | Response | Evidence |
| --- | --- | --- |
| Open questions about `.claude/` and readings of game rules sit in directories that are not components. Files in a bare list could not be cited. | `[trackers]`, then `additional-trackers` (fc771f135, 08-13), then **locations** (a9ea4f28a, 09-05) | [R] design at a9ea4f28a: "a directory outside every component can be cited" |
| Thaum's rules directory needs a register that components do not. | **`opt-in`** scope, carried by locations that name it (a9ea4f28a) | [R] `[interpretations]` was refused by name in favour of the new grammar |
| One design file reached 2,184 lines. | **Directory home** for a heading register (2f193e870, 08-29) | [R] The README could define no entries, so that two homes did not compete |
| A milestone must be cited whole and must hold slice specs whose names are unique only inside it. | First **entry anchors** (272e5330c, 10-02) | [R] "a File entry is one file and could hold no slice specs" (head text at 0d4055a7a) |
| A game's design is split by topic: `docs/game-design/<subject>/<file>.md`, in a project with several components. | **Declarable directory register** and **`dir = "."`** (a7f7f1b39, 10-19) | [R] commit message |
| The owner asked whether a register could be attached to one component. | **`components = [...]`** (345ee6eab, 19 minutes later by author date) | [R] commit message |

"Directory" names three things in this history: a home's layout, a register whose entries are
directories, and a file register's folder. Only the second creates anchors.

### Reversals worth knowing

- **Opt-in for components.** In September "a component cannot opt in", to keep one mechanism. On 10-19 the
  owner's intent reversed it: a project may attach any register it declares to any component.
- **Carrier root.** a7f7f1b39 argued that no declaration could place a home at `docs/<dir>/` of one
  component. 0d4055a7a corrected this: it had been measured before `dir = "."` existed.
- **One carried register.** a7f7f1b39 let `carries` name several. Review found that no tree with an entry
  could then pass, since both registers claimed the same directory. The owner ruled for one, over a
  subdirectory per register (0d4055a7a).
- **The built-in user left.** In 518cf47ca (11-13) plans took a shape of their own. The directory shape
  lost the milestone, one of the two facts first recorded against the rival "every subdirectory of a location is an anchor".

### The motivating case and `dir = "."` came apart

The commit's layout was under the root's `docs/`. Component attachment serves that with one key and no
invented name. `dir = "."` stayed for homes *outside every component's docs/*, and the README example was
written at `game-design/` in the project root, presumably to show it. I found no record of a project that needs that
placement. The owner did choose to keep the key. [R for the choice, I for the missing need]

## 3. Findings

### Demonstrated defects

**D1. The retained purpose of directory registers contradicts the checker.**
- The agent told the owner that these registers apply "when each entry needs to carry several subordinate
  registers itself" (conversation L77844.1, 2026-12-21). Q988 was put in the same message.
- The plan keeps a softer form: "an anchor carrying further registers"
  (docs/plans/engineering-knowledge/investigation.md:356-357). So does the comment at
  crates/knowledge/model/src/manifest/registers.rs:24.
- [X] `carries = ["card", "lore"]` stops in phase 1: "name one register".
- *Consequence:* Q988's approval of `subject` stands without this. A decision to *keep* directory registers
  must not rest on it. The owner should be told, since they ruled the limit themselves in October.

**D2. An entry can carry a `subject` register, which the design excludes, and it only half works.**
- registers.md:360 (model), the refusal text at manifest/finding.rs:987 and a test comment all say "heading or
  file shape". `resolve_carries` falls through and accepts `subject`.
- [X] A flat entry passes, and `show` delivers the entry's introduction. An earlier worker also saw this (observation 1295).
- [X] A nested area or `material/` inside the entry is refused as "a subdirectory of a subject entry". The CLI
  README offers both for subject registers, and the repair says to move the files up.
- *Consequence:* an author can choose this and hit a wall at the first split.
- *Repair choice:* refuse the shape, or support its layout. Refusing is smaller, and the retirement question in section 4 may settle it.

**D3. Three accounts omit `grounding` from the built-in component registers.**
- model anchors.md:13-14, model registers.md:134, check README "Every component carries `design` and `issue`".
- 73997a8ff made grounding component-scoped in code and left these lists alone.
- *Consequence:* a reader of `registers-are-declared` may declare a `grounding` register, which is refused.

**D4. The check README describes anchors that no longer exist.**
- Lines 380-381 rank name collisions "the milestones first, then the specs". Plans now come first.
- Line 266 lists three shapes and omits `subject`. The section never mentions it; only the CLI README does.
- The same section omits the two-word rule for entry names. [X] `game-design/combat/` is refused.
- *Consequence:* a project designing a custom register from this README is led to the older mechanism for the very case the new one serves.

### Stale or missing reasons in `design@model@declarable-directory-register`

- **"which no case has asked for"** (nesting). Recursive areas now exist because nesting was wanted for
  explanations. The sentence is still true of *anchors* inside anchors. It should say so and point to
  `design@knowledge@design-navigation`, or it reads as evidence against nesting in general.
- **"no generated listing of the subjects"**. 7280f623d retired generated listings. The live advantage is an
  on-demand inventory: `show register@gdd@subject` works. [X]
- **Its nearest rival is missing.** The account argues only against "each subdirectory is an anchor". Today's
  real alternative is a subject register.
- **Why an anchor at all?** The citation form is asserted, not justified. History supplies the reason: names
  unique only within the entry, first needed for milestone slices.

### Design question: `home-at-the-carrier-path`

The account is accurate about mechanics. A limit deserves mention: a location using `dir = "."` can carry
nothing else. [X] Adding `issue` to the game-design location is refused. A body of knowledge developed
independently, as the owner describes game design, may well want its own questions. Attachment to the root, or
an ordinary `dir` under a location, leaves room for them.

### Not a defect

The tripwire `nested-entries-asked` looked like a lost warning. 2ad7d3d90 removed it on a stated ground: a
request for what was refused reaches the decision by itself. What did fail is that the new shape arrived
without revisiting this account.

## 4. Can recursive subjects replace directory registers?

Scratch projects, release build of c747a204f. [X]

| Need | Directory register | Subject register |
| --- | --- | --- |
| Cite one explanation | `game-design@turn-structure@fixed-phases` | `game-design@gdd@block-order` |
| Cite a topic whole | `subject@gdd@turn-structure` | `game-design-area@gdd@combat` |
| Topic called `combat` | Refused, needs two words | Accepted |
| Topics inside topics | Refused | Accepted |
| Supporting files in `material/` | Refused | Accepted |
| Introductions delivered with the explanation | Not with a heading register; yes with a carried subject register | Yes |
| Same id in two topics | Accepted | Refused |
| A file register per topic | Accepted | Not expressible |
| At a location root, or attached to the root component | Both | Both |
| Declarations in the manifest | Two registers | One |

**Useful still**
- *Locations*: citing what no component owns. This repository uses one (`agent-config`).
- *`opt-in` and `components`*: both shapes need them. They answer *where*, which is separate from *what shape*.
- *Entry anchors internally*: plans rely on them, and share the placement and layout code. Retiring the
  declared shape would remove less code than it seems.

**Can retire as guidance now**
- The game-design example for `shape = "directory"`, in the check README and in the design account.

**Candidates to retire as features, after asking adopters**
- *Declared directory registers.* Keep only if someone needs per-entry namespaces or a file collection per entry.
- *Declared `dir = "."`.* Independent of the first. It works with subject registers, so judge it on placement alone.

A case that would overturn this: a project where each *thing* owns records with prescribed fields, such as
one directory per instrument, each with its own calibration records, and the same record name recurring under
several instruments. Subject registers cannot express it.

*Suggested wording of the distinction:* use a subject register when directories organise explanations. Use
a directory register when each directory is a thing whose own records need names that are unique only within it.

## 5. What helped and what misled

| Technique | Result |
| --- | --- |
| Pickaxe on a slug (`git log -S'<slug>'`) | Best lead. Slugs survived the moves core → model → knowledge/model. The anchors did not. |
| Reading the design *at* the revision (`git show REV:path`) | Recovered the September "cannot opt in" rule, which a later search of present files cannot suggest. |
| Reading neighbouring commits, not one | a7f7f1b39 alone gives a false ground and a false capability. Two commits written within 41 minutes correct both. |
| Reading the deletion commit | Turned an apparent loss (the tripwire) into a reasoned removal. |
| Running the old example and then its variants | Found D2, the `combat` refusal and what remains unique. Reading had suggested full overlap. |
| Searching "carrier" or "register" in today's tree | Mostly noise: changelog carriers, reliance carriers. |
| Searching the journal for "game-design" | Nothing, although the owner discusses "game design" in the conversation. Journal search did not surface the transcript; read both. |
| Trusting that commit messages cite available files | Misled me. Before 831519e8b the trees hold only `tools/knowledge/`, imported from thaum. The overhaul plan cited for opt-in and the root manifest are not here. |

For the shared method: read the revision with its neighbours, and look for the later correction before quoting a reason.

## 6. Coverage and uncertainty

- **Examined:** history from 1d94f7614 for this subject; messages of the commits named above; the design, rejected
  and tripwire texts at a9ea4f28a and 0d4055a7a; current model and check register accounts, project-knowledge.md, both
  READMEs, manifest and entity code; owner conversation on registers; journal reports 1295 and 1420.
- **Not examined:** Thaum's and the game project's repositories. The conversation quotes Thaum's manifest with a
  file-shaped `interpretation` register only. That is second-hand.
- **Not recoverable here:** the September discussion that chose the word and scope `opt-in`, and the owner's own
  words from October. Rulings from then are as the commit messages report them.
- **Not run:** gates, test suite, Windows, commit-range checks over these shapes.

## 7. Questions for the owner

1. Does any project use, or plan to use, `shape = "directory"` or a declared `dir = "."`?
2. Knowing that an entry carries only one register, is a per-entry namespace reason enough to keep the declared shape?
