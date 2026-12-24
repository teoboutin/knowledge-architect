import sys,re,difflib,collections
sys.path.insert(0,sys.path[0])
from cmp import *
a,ca=parse(O);b,cb=parse(N)
# old reliance: subject-owned
def oldrel(ls):
    r=[];on=False;rest=[]
    for l in ls:
        if re.match(r'\*\*Relies on:\*\*\s*$',l): on=True; continue
        if on:
            m=re.match(r'- (`[^`]+`)(.*)$',l)
            if m: r.append(m.group(1));
            elif l.strip()=='' : pass
            elif re.match('#',l): on=False; rest.append(l)
            else: rest.append('??'+l)
            continue
        rest.append(l)
    return r,rest
def newrel(ls):
    r=[];rest=[];owner='S';lvl=9
    f=False
    for l in ls:
        if l.startswith('```'): f=not f
        m=None if f else re.match(r'(#+) ',l)
        if m:
            d=re.search(r'`((?:principle|assumption):[a-z0-9-]+)`$',l)
            if d: owner=d.group(1);lvl=len(m.group(1))
            elif len(m.group(1))<=lvl: owner='S';lvl=9
        m=None if f else re.match(r'- `relies-on` (`[^`]+`)(.*)$',l)
        if m: r.append((owner,m.group(1),m.group(2)))
        else: rest.append(l)
    return r,rest
flat=lambda ls: re.sub(r'\s+',' ',' '.join(re.sub(r'^#+ ','# ',x) for x in ls)).strip()
n=0;tot=0;out=open('/tmp/res.txt','w')
for k in a:
    ro,xo=oldrel(a[k][3]);rn,xn=newrel(b[k][3]);tot+=len(ro)
    if sorted(ro)!=sorted(x[1] for x in rn): out.write(f'RELDIFF {k} -{set(ro)-set(x[1] for x in rn)} +{set(x[1] for x in rn)-set(ro)}\n')
    for x in rn:
        if x[0]!='S': out.write(f'OWNER {k} {x}\n')
    fo,fn=flat(xo),flat(xn)
    if fo!=fn:
        n+=1; w1,w2=fo.split(' '),fn.split(' ')
        out.write(f'\n=== {k[0]} {k[1]}  {b[k][0]}\n')
        for op,i,j,p,q in difflib.SequenceMatcher(None,w1,w2,autojunk=False).get_opcodes():
            if op!='equal': out.write(f'  - {" ".join(w1[max(0,i-4):j+3])}\n  + {" ".join(w2[max(0,p-4):q+3])}\n')
    t1,t2=[re.sub(r'\s*`(##|subject:).*','',s[k][2]) for s in (a,b)]
    if t1!=t2: out.write(f'TITLE {k} {t1} => {t2}\n')
print('old rel',tot,'residual subjects',n)
# order within component
oa=collections.defaultdict(list);ob=collections.defaultdict(list)
