#!/bin/bash
. "$(dirname "$0")/run.sh"
python3 -I $P/server.py 8931 $P/req.jsonl & SRV=$!
sleep 1
F="--strict-mcp-config --disable-slash-commands --permission-mode dontAsk"
ID=11111111-1111-4111-8111-111111111111
echo "== A no verbose"; echo hi | run one -p --output-format stream-json; echo "exit $?"
echo "== B env off, AGENTS.md"; echo Q_B | run one -p --verbose --output-format stream-json --system-prompt SYS1 --session-id $ID $F --setting-sources "" --tools Read --allowedTools Read | cut -c1-900; echo "exit ${PIPESTATUS[*]}"
echo "== C env on"; echo Q_C | EXTRA=CLAUDE_CODE_DISABLE_CLAUDE_MDS=1 run one -p --verbose --output-format stream-json --system-prompt SYS1 $F --setting-sources "" --tools Read | cut -c1-120
echo "== D same session id again"; echo Q_D | run one -p --verbose --output-format stream-json --session-id $ID $F ; echo "exit $?"
echo "== E resume from other dir, other sysprompt"; echo Q_E | run two -p --verbose --output-format stream-json --system-prompt SYS2 --resume $ID $F --setting-sources "" --tools Read | cut -c1-300
echo "== F resume unknown"; echo Q_F | run two -p --verbose --output-format stream-json --resume 22222222-2222-4222-8222-222222222222 $F; echo "exit $?"
echo "== G CLAUDE.md, sources empty, env off"; echo Q_G | run three -p --verbose --output-format stream-json --system-prompt SYS1 $F --setting-sources "" --tools Read | cut -c1-100
echo "== G2 CLAUDE.md, env on"; echo Q_H | EXTRA=CLAUDE_CODE_DISABLE_CLAUDE_MDS=1 run three -p --verbose --output-format stream-json --system-prompt SYS1 $F --setting-sources "" --tools Read | cut -c1-100
echo "== I prompt after variadic"; run one -p --verbose --output-format stream-json --allowedTools Read "PROMPTARG" </dev/null; echo "exit $?"
echo "== J server down"; echo Q_J | URL=http://127.0.0.1:9 run one -p --verbose --output-format stream-json $F --tools Read | cut -c1-1200; echo "exit ${PIPESTATUS[*]}"
echo "== K auth status"; run one auth status; echo "exit $?"; ( cd $P/one; env -i PATH="$PATH" HOME="$P/home2" claude auth status; echo "signed out exit $?")
kill $SRV; wait $SRV 2>/dev/null
find $P/home/.claude/projects -name '*.jsonl'
