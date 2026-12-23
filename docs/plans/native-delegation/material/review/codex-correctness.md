# Transcript list correctness review

I received the owner's checkout instructions and the assignment in brief.md, without the development conversation. I reviewed 3b9514d82..5371f980d in slot 7 for list behaviour and test sensitivity across filters and harnesses. The changed plan review wording does not change the required correctness review of code.

## Result

No implementation defect found. The CLI passes the flag to ListOptions. In crates/transcript/src/command.rs around lines 283–392, History retains potentially owner-authored entries. The selection still tests confirmed owner words for --containing and row metadata. It counts omissions after branch and time filters, before limiting. The Codex reader labels completed interactive UserMessage items as owner and exec prompts as unattributed. Unknown Codex records recorded only as gaps do not produce Label::Unlabelled. The fallback covers that label, so absence from the default list is insufficient evidence that the owner never participated. The CLI README around line 649 could clarify that a session with an unlabelled line stays visible even with zero confirmed owner messages.

## Evidence

I built with cargo --offline klarch transcript list --help and ran that release binary against isolated synthetic stores. Four Codex UserMessage sessions carried the same text on March 1 through 4, respectively exec, cli, vscode and exec. Only the last three named branch topic. A Claude unlabelled user line also held the same text. These JSON results matched the expectations I recorded before examining the tests.

| Selection | Omitted | Found | Shown | Observation |
| --- | --- | --- | --- | --- |
| limit 1 | 2 | 3 | 1 | March 3 editor |
| agent-runs, limit 1 | 0 | 5 | 1 | March 4 exec, zero owner lines |
| branch topic | 1 | 2 | 2 | both interactive |
| since March 2, before March 4 | 0 | 2 | 2 | both interactive |
| containing find, with and without agent-runs | 0 | 2 | 2 | both interactive |
| since March 4 | 1 | 0 | 0 | empty selection exit 1, all others exit 0 |

## Coverage opportunity

crates/testing/tests/transcript/discovery.rs around 564 checks Claude inclusion and exclusion, the text count and opt-in. The existing limit test derives reference rows from the same command, and codex.rs exercises mixed interactive history. I found no assertion for agent_runs_left_out anywhere in the repository. A count computed before the branch filter could pass the new unfiltered test and tell someone reviewing topic that two runs were hidden when only one matched. A mixed case like the one above would cover that risk, the newest run consuming a limited place and accidental matching on unknown text. This is a coverage observation from inspection. I did not mutate the code, rerun gates or examine real histories. The synthetic stores were removed and all commands finished.
