. "$(dirname "$0")/run.sh"
rm -f $P/req3.jsonl; python3 -I $P/server.py 8931 $P/req3.jsonl & SRV=$!; sleep 1
python3 -I - $P <<'PY'
import json,sys,os
p=sys.argv[1]; f=p+'/home/.claude/.claude.json'
j=json.load(open(f)) if os.path.exists(f) else {}
print('state file',os.path.exists(f), {k[-6:]:v.get('hasTrustDialogAccepted') for k,v in j.get('projects',{}).items()})
PY
i=0
go(){ # dir env sources
 local d=$1 e=$2 s=$3; local a=(); [ "$s" = default ] || a=(--setting-sources "$s")
 echo "TAG_${d}_${e}_${s:-empty}_$T" | EXTRA=$([ $e = on ] && echo CLAUDE_CODE_DISABLE_CLAUDE_MDS=1) run $d -p --system-prompt SYS --tools Read "${a[@]}" >/dev/null 2>&1; }
T=untrusted; for d in one three; do for e in off on; do for s in default "" project; do go $d $e "$s"; done; done; done
python3 -I - $P <<'PY'
import json,sys,os
p=sys.argv[1]; f=p+'/home/.claude/.claude.json'
j=json.load(open(f)) if os.path.exists(f) else {}
pr=j.setdefault('projects',{})
for d in (p+'/one',p+'/three','/path/to/this/checkout'): pr.setdefault(d,{})['hasTrustDialogAccepted']=True
json.dump(j,open(f,'w'))
PY
T=trusted; for d in one three; do for e in off on; do for s in default "" project; do go $d $e "$s"; done; done; done
kill $SRV; wait $SRV 2>/dev/null
