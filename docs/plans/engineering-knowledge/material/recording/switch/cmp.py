import re,subprocess,sys,collections
O,N='e62b7a486','f2b6d257c'
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
def files(r): return [f for f in git('ls-tree','-r','--name-only',r).split('\n') if re.search(r'(^|/)docs/design/.*\.md$',f) and '/tests/' not in f]
def parse(r):
    subs=collections.OrderedDict(); ctx={}
    for f in files(r):
        comp=f.split('docs/design/')[0]
        t=git('show',f'{r}:{f}').split('\n'); fence=False; cur=None; key=None
        areabuf=[]; last=areabuf
        ctx[f]={'intro':areabuf,'groups':[]}
        for l in t:
            if l.startswith('```'): fence=not fence
            m=None if fence else re.match(r'(#+) (.*)$',l)
            if m:
                s=re.search(r'`(?:##|subject:)([a-z0-9-]+)`\s*$',l)
                g=re.search(r'`group:([a-z0-9-]+)`',l)
                if s:
                    key=(comp,s.group(1));
                    if key in subs: print('DUP',r,key)
                    last=[]; subs[key]=(f,len(m.group(1)),m.group(2),last); continue
                if g or (len(m.group(1))<=2):
                    last=[]; ctx[f]['groups'].append((m.group(2),last));
                    continue
            last.append(l)
    return subs,ctx
if __name__=='__main__':
    a,ca=parse(O);b,cb=parse(N)
    print(len(a),len(b),'gone',[k for k in a if k not in b],'new',[k for k in b if k not in a])
    norm=lambda ls:[re.sub(r'^#+ ','# ',x) for x in '\n'.join(ls).strip().split('\n')]
    import difflib
    ch=0;out=open('/tmp/subj.diff','w');lv=collections.Counter()
    for k in a:
        if k in b:
            lv[(a[k][1],b[k][1])]+=1
            ta,tb=re.sub('`.*','',a[k][2]),re.sub('`.*','',b[k][2])
            x,y=norm(a[k][3]),norm(b[k][3])
            if ta!=tb: out.write(f'TITLE {k}: {ta} -> {tb}\n')
            if x!=y:
                ch+=1; out.write(f'\n=== {k} {a[k][0]} -> {b[k][0]}\n'+'\n'.join(difflib.unified_diff(x,y,lineterm='',n=1))+'\n')
    print('levels',lv,'changed bodies',ch)
    out=open('/tmp/ctx.txt','w')
    for tag,c in(('OLD',ca),('NEW',cb)):
        for f in c:
            out.write(f'\n##### {tag} {f}\nINTRO:\n'+'\n'.join(c[f]['intro']).strip()+'\n')
            for t,ls in c[f]['groups']:
                out.write(f'  -- [{t}]\n'+'\n'.join(ls).strip()+'\n')
    # reliance
    def rel(s):
        r=collections.Counter()
        for k,(f,_,_,ls) in s.items():
            owner=('S',)+k; lvl=0; fence=False
            for i,l in enumerate(ls):
                if l.startswith('```'): fence=not fence
                if fence: continue
                m=re.match(r'(#+) ',l)
                if m:
                    d=re.search(r'`(principle|assumption):([a-z0-9-]+)`$',l)
                    if d: owner=(d.group(1),d.group(2)); lvl=len(m.group(1))
                    elif owner[0]!='S' and len(m.group(1))<=lvl: owner=('S',)+k
                m=re.match(r'- `relies-on` (`[^`]+`)',l)
                if m:
                    e=[]; j=i+1
                    while j<len(ls) and ls[j].startswith('  '): e.append(ls[j].strip()); j+=1
                    r[(owner,m.group(1),' '.join(e))]+=1
                elif 'relies' in l.lower() and l.startswith('-'): r[(owner,'OTHER',l)]+=1
        return r
    ra,rb=rel(a),rel(b)
    print('rel',sum(ra.values()),sum(rb.values()));
    for x in (ra-rb): print(' -',x)
    for x in (rb-ra): print(' +',x)
