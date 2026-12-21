import re,sys,collections
sys.path.insert(0,sys.path[0])
from cmp import *
def ctx(rev):
    files_=files(rev); T={f:git('show',f'{rev}:{f}').split('\n') for f in files_}
    out={}
    def lead(f):
        r=[];
        for l in T[f]:
            if l.startswith('## ') or re.match(r'[-*+] .*?`design-area@',l): break
            r.append(l)
        return r
    for f in files_:
        comp,rel=f.split('docs/design/'); anc=[]
        parts=rel.split('/')
        for i in range(len(parts)):
            p=f'{comp}docs/design/'+'/'.join(parts[:i]+['README.md'])
            if p in T and p!=f and i>0: anc+=lead(p)
        fence=False;g=[];sec='intro';ti=[]
        area=[]
        for l in T[f]:
            if l.startswith('```'): fence=not fence
            s=None if fence else re.search(r'^#+ .*`(?:##|subject:)([a-z0-9-]+)`\s*$',l)
            if s: out[(comp,s.group(1))]=(anc+area,g,f); sec='sub'; continue
            m=None if fence else re.match(r'(#+) ',l)
            if m and 'group:' in l: g=[l]; sec='group'; continue
            if sec=='intro': area.append(l)
            elif sec=='group': g.append(l)
    return out
P=lambda ls:{re.sub(r'\s+',' ',p).strip() for p in '\n'.join(ls).split('\n\n') if p.strip()}
a,b=ctx(O),ctx(N)
miss=collections.defaultdict(list);extra=collections.defaultdict(list)
for k in a:
    x=P(a[k][0])|P(a[k][1]);y=P(b[k][0])|P(b[k][1])
    for p in x-y: miss[(k[0],p)].append(k[1])
    for p in y-x: extra[(k[0],p)].append(k[1])
print('MISSING');[print(k[0],len(v),'|',k[1][:230],'|',v[:3]) for k,v in miss.items()]
print('\nEXTRA');[print(k[0],len(v),'|',k[1][:230],'|',v[:3]) for k,v in extra.items()]
