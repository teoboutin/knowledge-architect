#!/bin/bash
# isolated: scratch HOME, dummy key, local server only
P=$(cd "$(dirname "$0")" && pwd)
run(){ local d=$1; shift; ( cd "$P/$d" || exit 1; env -i PATH="$PATH" HOME="$P/home" CLAUDE_CONFIG_DIR="$P/home/.claude" ANTHROPIC_BASE_URL="${URL:-http://127.0.0.1:8931}" ANTHROPIC_API_KEY=sk-local-dummy CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 CLAUDE_CODE_MAX_RETRIES=0 $EXTRA timeout 60 claude "$@" ); }
