P=$(cd "$(dirname "$0")" && pwd); export CODEX_HOME=$P/codexhome
rm -f $P/cxreq.jsonl; python3 -I $P/cxserver.py 8932 $P/cxreq.jsonl & SRV=$!; sleep 1
echo "CXAGENTS rule" > $P/cx1/AGENTS.md; mkdir -p $P/cx3
cx(){ d=$1; shift; ( cd $P/$d || exit 1; timeout 60 codex -c 'model_providers.l={name="l",base_url="http://127.0.0.1:8932/v1",wire_api="responses",requires_openai_auth=false,request_max_retries=0,stream_max_retries=0}' -c 'model_provider="l"' "$@" 2>$P/cxerr; echo "exit $?"; tail -c 600 $P/cxerr >&2 ); }
echo "== 1 plain, docs on"; echo Q_1 | cx cx1 exec --json --ignore-user-config --sandbox workspace-write --skip-git-repo-check -m gpt-6.3-astra -
echo "== 2 docs off"; echo Q_2 | cx cx1 exec --json --ignore-user-config --sandbox workspace-write --skip-git-repo-check -c project_doc_max_bytes=0 -m gpt-6.3-astra --add-dir $P/cx3 -C $P/cx1 - | tee $P/o2
ID=$(grep -o '"thread_id":"[^"]*' $P/o2 | cut -d'"' -f4)
echo "== 3 resume from cx2, no -C"; echo Q_3 | cx cx2 exec --json --ignore-user-config --sandbox workspace-write --skip-git-repo-check -c project_doc_max_bytes=0 -m gpt-6.3-astra resume $ID -
echo "== 4 resume from cx2, -C cx2"; echo Q_4 | cx cx2 exec --json --ignore-user-config --sandbox workspace-write --skip-git-repo-check -c project_doc_max_bytes=0 -m gpt-6.3-astra -C $P/cx2 resume $ID -
echo "== 5 fail"; echo Q_FAIL | cx cx1 exec --json --ignore-user-config --skip-git-repo-check -m gpt-6.3-astra -
echo "== 6 nophase"; echo Q_NOPHASE | cx cx1 exec --json --ignore-user-config --skip-git-repo-check -m gpt-6.3-astra -
echo "== 7 unknown resume"; echo Q_7 | cx cx1 exec --json --ignore-user-config --skip-git-repo-check resume 22222222-2222-4222-8222-222222222222 -
kill $SRV; wait $SRV 2>/dev/null
