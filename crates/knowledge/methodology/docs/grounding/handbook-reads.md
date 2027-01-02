# What reaches a reader opening a handbook file

## Can a contributor read a whole chapter in one call? `subject:handbook-file-reads`

On 21 December 2026 we tried ordinary reads of published files from
the revision “Try the recording chapter against common work and
specialised reference needs”. Copy the methods from
.knowledge-architect/handbook/methods/ and resolver.rs from
crates/knowledge/model/src/ into a scratch directory. Use one call
per file without an explicit range or output limit.

| UTF-8 input | Claude Read | Claude Bash running cat | Codex running cat | Pi read |
| --- | --- | --- | --- | --- |
| investigate.md, 20,176 bytes | Untested | Complete | Untested | Complete |
| author.md, 29,521 bytes | Complete | Complete | Untested | Complete |
| record.md, 37,559 bytes | Complete | First 2 KB and path to saved output | Complete | Complete |
| resolver.rs, 119,429 bytes | Complete | Untested | Middle omitted | Lines 1–1172 |

### Claude Code 2.1.353 with claude-opus-5-5

Run `claude -p` with `--output-format stream-json --verbose`,
`--setting-sources ''` and Read and Bash enabled. Compare the user
tool result text with the original, accounting for numbered lines
in Read and a stripped final newline in Bash. A saved output file
can contain far more than the preview in that result.

For the Bash boundary, take prefixes of record.md, replacing each
non-printing byte under the C locale with a space and replacing
a trailing space with x. With `cat` we recovered the full 30,000
bytes. At 30,001, 32,768 and 32,769 bytes we got previews. Keeping
the original Unicode and line breaks, the first 29,999 characters
plus x (30,026 bytes) also gave a preview.

For a longer Read, concatenate resolver.rs, record.md, author.md
and investigate.md in that order (206,685 bytes). The stream marked
the result `truncatedByTokenCap` and returned lines 1–2720 of 4392.
The session quoted a notice giving a cap of 50,000 tokens. The earlier
review recorded in commit 9a33963a7 reported a 25,000-token cap and
only 1,293 of 1,949 lines for git.rs. The old measurement explains
why a line count alone was insufficient for deciding module splits.

### Codex CLI 0.179.0 with gpt-6.3-astra

Run `codex exec --skip-git-repo-check --sandbox read-only --json`
in the scratch directory. Inspect the native session transcript.
Each call passed the output of exec_command directly to text.
The returned text for record.md matched the entire file. For
resolver.rs the transcript reported 29,858 original tokens and
19,858 omitted, leaving a budget of 10,000 on that call. The last
line remained visible. The inner shell result alone was complete
when inspected separately in the main session.

On 29 December 2026 we asked the same version, on gpt-6.3-astra, to print two methods with a plain `cat`, one in each call.

| File | Bytes | What came back |
| --- | ---: | --- |
| record.md | 45,505 | 1,440 tokens were missing from the middle, about 5.8 KB, from the part on what the owner said to the one on designs ahead of the software. The output had a warning at the top and a mark at the gap. |
| design.md | 39,199 | Complete |

The count of 11,440 tokens includes a few lines that the shell added. In its answer the agent said which part it had not seen, as it had been asked to. Published editions were over the limit too: record.md had 41,117 bytes in 0.13.0 and 42,630 in 0.14.0, and design.md 40,127 and 41,118.

10,000 tokens is the most that an ordinary call returned. An agent can set a lower limit, and then a shorter page is cut too. On 15 December 2026 plan.md printed alone with a limit of 6,000 tokens was cut. Of 135 cut outputs of handbook pages in the sessions
saved here up to 23 December 2026, 119 were no longer than 10,000 tokens. The limit holds for the whole output of a call, so several short pages printed together can be cut as well.

The [configuration reference](https://developers.openai.com/codex/config-reference/)
describes `tool_output_token_limit` for individual results in history.
The [AGENTS.md guide](https://developers.openai.com/codex/guides/agents-md/)
gives a separate default of 32 KiB for project instructions collected
at startup (`project_doc_max_bytes`).

A project can raise that limit in its own .codex/config.toml if Codex trusts
it. On 25 December 2026 we put an AGENTS.md of 40,700 bytes in a new
repository and looked for its last line in the output of
`codex debug prompt-input hi`, which calls no model. `CODEX_HOME` was an empty
directory, or held only the trust for the project.

| Project | Without the file | With `project_doc_max_bytes = 45000` in it |
| --- | --- | --- |
| Trusted | Cut | Complete |
| Not trusted | Cut | Cut |

### Pi 1.10.0

Invoke `createReadTool(directory).execute("id", {path})` from the
installed coding agent's dist/core/tools/read.js. Compare the first
text block with the source. The partial result named a 50.0 KB limit
and suggested offset 1173. This tests the tool directly without a
provider or later conversation processing.

### How many tokens does a handbook chapter cost?

Use the eight generated method files at the revision above, including
local additions, in filename order (131,893 UTF-8 bytes). Two estimates
answer different questions.

| Measurement | Tokens per 1,000 source bytes | What it estimates |
| --- | ---: | --- |
| Codex shell original token count | 250 | Size used to report the result before truncation |
| Codex input growth across eight calls | 203 | Extra session input including calls and result formatting |
| Claude Read notice | About 306 | Size compared with the Read token cap |
| Claude input growth for one combined Read | 389 | Extra session input including line numbers and call overhead |

For Codex the raw shell count was 32,974 for the concatenation.
Each individual count also matched bytes divided by four rounded up.
For input growth, start a fresh session and call cat once per chapter
in separate turns. Compare each returned text with its file. Read
successive input totals from last_token_usage in the native transcript.
The total went from 15,415 to 42,135. In order, the increments were
5,914, 1,747, 2,545, 1,435, 4,026, 1,116, 7,578 and 2,359. That gives
197–240 per thousand bytes across individual chapters.

Raising the outer functions.exec allowance to 50,000 for one call
on the concatenation put the entire file in the native transcript.
The session still reported 20,986 tokens omitted and the input count
grew by only 9,524. A full transcript result alone cannot establish
that the model received everything.

For Claude, one Read of the concatenation returned all the text.
Sum ordinary input, cache creation and cache read tokens at each
of the two assistant turns. The sum went from 4,374 to 55,726.
That increase exceeds the nominal Read cap even though the file fit.

To estimate the count used for truncation, extend the concatenation
with one more copy of record.md. The session quoted a partial view
notice giving 51,897 tokens. Estimate the extra copy by dividing the
reported count for six consecutive copies (68,977 tokens) by six.
This leaves about 40,400 tokens for the corpus. Repeating author.md
eight times and investigate.md twelve times gave reported counts
of 70,671 and 72,847. Across these three repeated chapters the rates
were 299–306 per thousand bytes. Doubling the entire collection hit
a separate 256 KB file size refusal before a token count was available.

These estimates concern English handbook prose. Different readers,
numbering and call overhead make input growth a poor basis for
comparing model tokenizers. Use the relevant tool's own estimate
when asking whether a read will fit.

### What does the required reading for a methodology edit cost?

On 21 December 2026 the four generated chapters at “Distinguish
working checkpoints from contribution history and require transcript
review” totalled 119,962 bytes. Using the same Codex input growth
method, we observed the following increases during ordinary work.
We opened the first three just before the change, which left them
unchanged, and Design afterwards.

| Chapter | Input increase in tokens |
| --- | ---: |
| Investigation | 6,215 |
| Recording | 5,507 |
| Authoring | 6,191 |
| Design | 6,023 |

Together these reads added about 24,000 tokens including call overhead.
The session reported a context window of 258,400 tokens, so one reading
used about 9.3% of that window. This excludes the project introduction,
local standards, any other methods and the work itself. The window size
does not tell us when automatic compaction will occur.

### The route, version and content can change the result `tag:applicability`

Apart from the earlier trials below, these are observations of returned text on one installation. They
cannot establish how well a reader used it or what survived later
compaction. Recheck the relevant route when depending on a boundary.
A project addition can push a chapter past it.

### Earlier trials over the shell and MCP

The dynamic guidance plan in the parent of b6ce331ed records transport
probes with local harnesses and a simulated model. The shell and MCP
routes delivered the 8 and 30 KB samples. For 3,000 lines at 120 KB
Claude Bash returned the first 50 original lines and Claude MCP none.
Codex shell returned 996 and its programmatic MCP route 974. The plan
used a provisional 14,800-byte content allowance from a separate trial.
Recheck current versions before drawing conclusions about their limits.
