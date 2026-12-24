P=$(cd "$(dirname "$0")" && pwd)
rm -f $P/req4.jsonl; python3 -I $P/server.py 8931 $P/req4.jsonl & SRV=$!; sleep 1
mkdir -p $P/one/.claude/agents; printf -- '---\nname: probe-agent\ndescription: x\n---\nAGENTBODY\n' > $P/one/.claude/agents/probe-agent.md
go(){ tag=$1; envv=$2; shift 2
 echo "TAG_$tag" | bwrap --dev-bind / / --tmpfs "$REAL_HOME"/.claude --chdir $P/one env -i PATH="$PATH" HOME="$P/home" CLAUDE_CONFIG_DIR="$P/home/.claude" ANTHROPIC_BASE_URL=http://127.0.0.1:8931 ANTHROPIC_API_KEY=sk-local-dummy CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 CLAUDE_CODE_MAX_RETRIES=0 $envv timeout 60 claude -p --tools Read "$@" 2>&1 | head -3 ; }
go masked_default A=1
go masked_envon CLAUDE_CODE_DISABLE_CLAUDE_MDS=1
go masked_sources_empty A=1 --setting-sources ""
go masked_sources_project A=1 --setting-sources project
go masked_agent_default A=1 --agent probe-agent
go masked_agent_empty A=1 --agent probe-agent --setting-sources ""
go masked_agent_envon CLAUDE_CODE_DISABLE_CLAUDE_MDS=1 --agent probe-agent
kill $SRV; wait $SRV 2>/dev/null
