# History behind "Interpreting connections" and `shared-premises`

## Main result

At 4d52c485b the three subjects hold up. History adds four things they lack:

| Subject | What history shows | What to change |
| --- | --- | --- |
| `citation-purpose` | Unscanned files caused real misses. One citation in them breaks the path rules today. | Describe the harm that was observed, not only the coverage gap. |
| `citation-purpose` | Retiring a component removed about 380 checked citations, and `check` still passes. | Add it as the main counterexample to "a dangling link prompts reconsideration". |
| `direct-reliance` | Careful independent readers often disagreed about what counts as reliance. | Use this evidence beside, or instead of, the 46%/50% sample. |
| `shared-premises` | Its opening example is hypothetical. Two real cases exist. | Replace or support the reflog example. |

## 1. Where the old rule came from

- **First appearance:** the earliest text I found is in 831519e8b (1 October), `docs/design.md:132`. It arrives complete, with the "decoration" test, and names no incident behind it.
- **Stated reason:** compute the list of affected texts instead of maintaining it by hand.
- **Cross-component dependence:** the table had a row for "a decision of another component it depends on", so that "a reversal reaches it". It had no matching row for reliance inside one component.
- **Where the gaps were:** in the December sample, 16 of 79 firm reliances here were uncited. Of those, 14 were in the dependent entry's own file (`arg-11`, `deliberation.md` at 6c4ac13c5). The missing row may have contributed; that is my inference.
- **Direction:** a one-way citation rule was rejected. It would have failed 287 links here and 591 in Thaum (`citation-direction-checked`, v0.12.0). `arg-11` also notes that "reliance sometimes runs against the citation", because a general entry cites its own refinement. `direct-reliance` omits this.

## 2. Scanner coverage

**What I checked at this revision**

| Files outside the scan | Result |
| --- | --- |
| YAML, TOML and `.gitattributes` | 97 citations of 48 targets. All 48 resolve with `show`. |
| Comments in `crates/testing/tests/*.rs` | 10 comments cite four `principle@` names that no longer exist. All four are now design subjects. |

- **`show` is weaker than `check`.** `.github/workflows/release.yml:13` cites `path@knowledge-architect@.knowledge-architect/release.md`, and `show` accepts it. The same text in a scanned probe file failed `check`, because the path belongs to the `agent-config` anchor.
- **Reverse lookup misses real uses.** `show design@knowledge-architect@blocking-jobs` lists ten places but not `ci.yml:9`.
- **Broken names were rare in configuration files.** I sampled 393 of 3,130 commits since 1 October and found no missing or wrongly anchored entry. A planted control caught both kinds of fault. `path@` citations were not covered.
- **The observed harm was stale meaning.** During the Windows and macOS work, `show` missed comments in `ci.yml` and `rust-toolchain.toml` that the work had made false. Four reviewers found them by searching (`issue@model@references-are-read-in-markdown-and-rust-only`).
- **A citation can also resolve to the wrong entry.** b73738c0b corrected one in `Cargo.toml`, and 44f4ba37e corrected one in a scanned design file. Wider scanning would catch neither.

## 3. Cross-component references

**The clearest failure is 25ec38900 (17 December), which retired `agent-skills`.**

- Citations to it from elsewhere fell from 388 to 0. That count excludes plans, `methodology` and test projects.
- I classified 378 of them by diff hunk:

| What happened | Citations |
| --- | ---: |
| Rewritten with no new citation | 234 |
| Lines deleted | 72 |
| Hunk gained another citation | 61 |
| File deleted | 11 |

- Many became phrases such as "per recording guidance". About 17 such phrases remain outside plans.
- The commit explains why old citations could not stay: they "would leave dependencies on missing files". Some removals were surely right, since the rules were retired too.
- An earlier report covered the lost Claude worktree evidence. This is the wider pattern.

**One premise was found, then lost again:**

1. The version-numbering design argued that a stricter check could reach projects through `cargo update`.
2. f9180c5be (29 November) found this false, because every project pins the checker exactly. It corrected the argument and cited `exact-pin`.
3. 25ec38900 kept the sentence and removed the citation.
4. `docs/design/versions-and-releases.md:76` and `:119` now state the premise with no route to it. `design@check@installed-binary-version-check` looks like the current home; confirm before citing it.

**What this means:** a dangling citation forces an edit, not a reconsideration. Deleting the pointer satisfies `check`.

## 4. How reliably people recognise reliance

| Step | Result |
| --- | --- |
| First pass (852c00d88) | 373 lists added. 13 certain reliances were left out because the prose did not cite them. |
| Review (84277103e) | Six items removed: exclusions, members of a list, pointers and a wrong target. |
| Two independent passes (5e4b50272) | 262 items agreed, 175 proposed by only one pass, 32 existing items doubted. |
| Third, blind judgement (7518385be) | 49 of the 175 accepted. 16 existing items removed. |

- The two passes agreed on about 60% of everything either proposed. This is stronger evidence than the 46%/50% sample, because it tests the judgement authors are asked to make.
- It supports keeping declarations optional and treating a missing one as unknown.
- **Do not present declared reliance as the answer to missed knowledge.** Only 3 of 16 missed direction changes were uncited reliances (`arg-15`).
- `issue@knowledge-architect@heads-stand-on-heads-they-do-not-cite` lists 13 candidates. I checked the nine whose two ends both have current citations: none is cited or declared today.
- Declarations matter across components: 235 of 436 declared design-to-design links cross a boundary (my text count).

## 5. Real cases for `shared-premises`

- **GitHub's rebase merge** is the best replacement.
  - `no-branch-sha-is-cited` relies on it creating new SHAs. `a-record-rides-on-a-commit-that-changes-a-file` relies on it dropping empty commits.
  - Neither cites `rebase-merge-alone`, while `rebase-merge-alone` cites the second.
  - It is a mixed case: both rest on GitHub's behaviour *and* on our choice of merge method. Changing either one reopens them, which shows the distinction the subject wants to teach.
- **The exact pin** shows a shared premise correcting an argument, then losing its route.
- **The existing reflog passage is accurate.** `old-head-kept` supports both the policy and the owner's report that recovery was painful.

## Recommendations, in priority order

1. **Add the retirement case to `citation-purpose`.** Before removing a cited entry, ask of each use whether the premise still holds, where it now lives, or whether the argument should go. `record.md` covers workarounds and changed meaning, but I found no equivalent for retiring a component.
2. **Restore the pin premise** at the two lines above.
3. **Fix `release.yml:13` and the ten test comments.**
4. **Add the two-pass evidence and the "runs against the citation" case to `direct-reliance`.**
5. **Lead `shared-premises` with the rebase-merge case.** Decide separately whether to declare those reliances.
6. **For the scanner, try the narrower proposal already in the issue:** have `show` name tracked files outside the scan that contain the identifier. It would have exposed the CI misses without parsing new languages.

I would not restore "every citation claims a revisit", or require complete reliance lists.

## Limits

- I did not read the owner conversation. Owner views come from commits and records, so a spoken reason for the original rule may exist.
- I read the navigation, boundaries and v0.12.0 citation reports, and parts of the checker and identity reports. I only searched the others.
- The 378 classification is automatic. A hunk with "no new citation" may still sit near a suitable one, and I did not judge each removal.
- The reliance and search figures are the project's own agent judgements, which I did not retake.
- Thaum's record is not in this repository.

I made no lasting project edits. The probe file is removed, and nothing is still running.
