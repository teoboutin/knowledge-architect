# Access to external evidence from a worker

## Can a worker find and inspect a public manual? `subject:worker-web-access`

### Local CLI probes on 21 December 2026 `tag:applicability`

In a temporary directory with separate empty scratch, checkout and
target directories, run the provider CLIs from scratch with the
adapter arguments at “Teach investigators to test an answer against
its intended use”. Supply the question directly. This checks tool
availability in those invocations. It leaves the orchestration service,
other installations, access to particular sites and future availability
untested.

### Claude Code 2.1.353 with claude-opus-5-5

Add WebSearch and WebFetch to both `--tools` and `--allowedTools`,
keeping `--permission-mode dontAsk`. Both appeared in the stream's
initial tool list. Ask for one WebSearch to locate the official
[tool reference](https://code.claude.com/docs/en/tools-reference)
and one WebFetch of that page to find the section on WebSearch.

The search returned the URL. The fetch returned a 2 KB preview and
a path to the saved response (reported as 89.5 KB). The section was
absent from the preview. In a separate invocation, allow inspection
of the saved file. Grep located the heading at line 752. Read supplied
a long line omitted in the grep result. A successful fetch alone would
have left the question unanswered.

### Codex CLI 0.179.0

Run `codex exec` with the adapter's `--ignore-user-config`,
`--sandbox workspace-write` and `-c project_doc_max_bytes=0`. Ask
for a native web lookup of the web_search setting in the
[configuration reference](https://developers.openai.com/codex/config-reference/).
The event stream recorded a web operation with a match in the
requested page. This establishes access in that session. It does
not establish how recently the service retrieved the page.
