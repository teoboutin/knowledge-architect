P=$(cd "$(dirname "$0")" && pwd); export CODEX_HOME=$P/codexhome
rm -f $P/cxreq5.jsonl; python3 -I $P/cxserver.py 8932 $P/cxreq5.jsonl & SRV=$!; sleep 1; mkdir -p $P/cx4 $P/cx5
cx(){ d=$1; shift; ( cd $P/$d || exit 1; timeout 60 codex -c 'model_providers.l={name="l",base_url="http://127.0.0.1:8932/v1",wire_api="responses",requires_openai_auth=false,request_max_retries=0,stream_max_retries=0}' -c 'model_provider="l"' "$@" 2>/dev/null; ); }
B="exec --json --ignore-user-config --skip-git-repo-check -m gpt-6.3-astra"
ID=$(echo Q_a | cx cx1 $B --sandbox workspace-write --add-dir $P/cx3 -C $P/cx1 - | grep -o '"thread_id":"[^"]*' | cut -d'"' -f4); echo $ID
echo Q_b | cx cx2 $B --sandbox workspace-write --add-dir $P/cx4 -C $P/cx2 resume $ID - >/dev/null
echo Q_c | cx cx5 $B -C $P/cx5 resume $ID - >/dev/null
echo Q_d | cx cx5 $B --sandbox read-only resume $ID - >/dev/null
f=$(find $P/codexhome/sessions -name "*$ID.jsonl"); python3 -I - $f <<'PY'
import json,sys
for l in open(sys.argv[1]):
    j=json.loads(l);p=j.get('payload',{})
    if j['type']=='turn_context': print(p['cwd'][-4:],p['sandbox_policy'].get('type'),[r[-4:] for r in p['sandbox_policy'].get('writable_roots',[])])
PY
kill $SRV; wait $SRV 2>/dev/null
