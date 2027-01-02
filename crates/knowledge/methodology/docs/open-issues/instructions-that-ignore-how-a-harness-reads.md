---
kind: observation
---
# Some instructions may ignore how an agent reads through its harness

`design@methodology@what-a-method-keeps` recommends a link to one section, so that the reader has fewer lines to read. Agents have no reliable way to read one section of a page. With the
file reader they nearly always took the whole page, and a shell command can miss a part or have its output cut. The owner found that the advice disregards what agents can do through their harnesses.

They suspect that other instructions have the same fault, and that it came in when everything was rewritten between 0.12 and 0.13. Nobody has looked. They chose on 2 January 2027 not to search for them during the cleanup of the references.

## Leads

- Ask of each instruction that tells an agent to read, search or save something which tool call carries it out, and what the harness returns. `grounding@methodology@handbook-file-reads` and `register@harnesses@grounding` say what is known.
- An instruction that assumes that the reader remembers a page read hours ago is of the same kind.
