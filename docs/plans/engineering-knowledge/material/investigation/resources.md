I found no defect in how the opt-in is wired, but the guidance and worker prompt have one consequential problem. They promise access to "earlier" discussions, while the helper by default sees only the launching session. I read the staged code and ran nothing.

## Fix before relying on the feature

**1. An empty journal search can look like proof that no discussion happened.**

What the helper does:
- `list` and `search` default to the launching session's family (`crates/cli/src/cli/journal.rs:205`, `crates/journal/src/query.rs:87`).
- `transcript` reads the same family. For any other family it refuses unless given `--latest` (`crates/cli/src/cli/journal/native.rs:65-76`).
- I found no command that lists the available families.
- If the launching session can't be identified, for example when neither or both provider IDs are set, the default becomes the worker's own operation. With a cutoff set before that operation began, the result is always empty.

What people are told:
- **Caller:** the handbook offers `--journal` "to preview a search through earlier discussions", with a task about recovering an old decision (`investigate.md:435-450`, and its bundle source). Older decisions usually come from other sessions.
- **Worker:** the prompt describes "earlier assignments, reports and gaps through observation N" and says "This view can be empty" (`crates/orchestration/src/investigations/drive.rs:99`). It names a time limit but not the session limit.
- **Caller's preview:** it says "Journal helper enabled … where available" (`operation.rs:204`) even if there is no journal, session or transcript.
- **Design:** an assignment "can then change before launch if the evidence it needs is unavailable" (`crates/cli/docs/design/general.md:203`). The preview doesn't provide that information.

**Consequence:** a worker can report that no reasoning or later correction exists after searching only one session. The caller may then drop a constraint that was discussed elsewhere.

**Suggested repair:**
- State the session scope in the prompt, option help, MCP description and handbook.
- Tell workers that other sessions need an explicit `--family`, plus `--latest` for transcripts.
- Have the preview report whether a session and transcript were found.
- Send older questions to Git history and saved exchanges first.

## Smaller problems

**2. The preview can't show where material came from.** The new handbook text says to check it for the "source of any additional material". It prints only `inputs/<basename>`, size and digest (`operation.rs:448-457`). A same-named file from the wrong directory looks normal. The old wording asked callers to check the origin without saying the preview showed it. Print the supplied path or restore that wording.

**3. A replacement worker gets contradictory instructions.** `resubmit` tells it "You have only the selected evidence and this request" (`investigations.rs`). The retained contract says the journal helper is enabled, and `drive.rs` explains how to use it. The worker could ignore the helper or misreport what it had. Reviews already had this conflict, and journal searches now inherit it.

**4. Journal access can't be added later, and nothing says so.** `Continue` has no journal option, and both follow-ups and replacements keep the original choice. A caller who finds mid-search that an exchange is needed must start a new paid operation or continue without the helper. Mention this beside `--journal`, or allow the option on `continue`.

**5. A follow-up loses the "journal unavailable" warning.** If the journal can't be read at launch, the cutoff becomes 0 and the explanation goes into the scope (`operation.rs:488-491`). `Continue` replaces the scope with the new message (`operation.rs:578`). The next worker sees "through observation 0" with no sign that the journal had failed. This also predates the change but now affects searches.

**6. Private evidence and web tools now sit together with only a general limit.** A Claude worker can hold owner transcripts and use WebSearch and WebFetch. Its only specific guard is "Keep external queries within the assignment" (`operation.rs:208`). A query quoting the owner could seem to fit. Tell workers not to put journal, transcript or project-private text in queries or URLs. I saw no evidence of a leak.

**7. The plan contradicts itself.** `docs/plans/engineering-knowledge/investigation.md:902-906` still says Claude has no web search and searches can't count on the helper. The staged text a few lines later says otherwise.

## What holds up

- **CLI and MCP:** both use the same `Start` fields, and the journal option defaults to off. Reviews always get the helper.
- **Preview identity:** the fingerprint covers the journal choice, so changing it for a search invalidates `--expect`. Cutoffs are deliberately excluded, and the guidance says the journal can advance until launch.
- **Follow-ups:** they keep the original cutoffs, and each attempt gets a new helper. The test checks the journal cutoff but not the transcript cutoff.
- **Claude web tools:** both are offered and allowed, matching the recorded trial. The resource text doesn't promise that a lookup will succeed.

## Not covered

- I did not launch workers, exercise the live web tools or run any tests or gates.
- I did not check whether Claude or Codex passes its session ID to an MCP server. If not, MCP launches would hit the always-empty case in finding 1, so test that first.
- I did not test the helper inside the Codex sandbox.
