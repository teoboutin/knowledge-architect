#!/usr/bin/env python3
"""Take one guard out at a time in the assigned slot, run the pool's and git's tests, list what fails, put it back."""
import subprocess,sys,os,re
S=os.path.dirname(os.path.abspath(__file__)); R='/home/teo/dev/knowledge-architect/.git/klarch/worktrees/3'
P='crates/version-control/worktree-pool/src/'; G='crates/version-control/git/src/worktree/slot.rs'
M=[
('private-state list keeps only locks',G,'''        "config.worktree",
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "REBASE_HEAD",
        "rebase-apply",
        "rebase-merge",
        "sequencer",
        "BISECT_START",
        "index.lock",''','''        "index.lock",'''),
('locks left to git itself',G,'''        "index.lock",
        "HEAD.lock",
''',''),
('sparse checkout accepted',G,'''        .starts_with(b"true")''','''        .starts_with(b"never")'''),
('no reset of hidden entries',G,'if !crate::hidden_index_entries(path)?.is_empty() {','if false {'),
('no leftover listing after clean',G,'if !clean().args(["--dry-run", "--", ":/"]).output()?.is_empty() {','if false {'),
('no prefix validation in clean',G,'if !prefix.is_empty()\n        && (','if false\n        && ('),
('no link or tracked check of target',P+'take.rs','verify_cache(&path, prefix)?;','','all'),
('fresh slot not checked before reset',P+'take.rs','if made == Made::ByThisTake {','if false {'),
('no check of checkout after reset',P+'take.rs','        crate::unrecorded::check_checkout(&path, commit, None).map_err(|e| e.to_string())\n    };','        Ok(())\n    };'),
('no second identity check',P+'take.rs','if verify_slot(pool, n)? != record\n            || crate::pool::plain_directory(&record)?\n            || pool.lease(n)? != Some(Lease::Pool(holder.clone()))','if false'),
('no ignore question in the slot',P+'take.rs','        Ok(false) => {\n            let _ = unlock_worktree(&path);','        Ok(false) if false => {\n            let _ = unlock_worktree(&path);'),
('question in slot answered yes',P+'take.rs','match ignores(&path, &format!("{prefix}target/")) {\n        Ok(true) => {}','match ignores(&path, &format!("{prefix}target/")).map(|_| true) {\n        Ok(true) => {}'),
('question in caller answered yes',P+'target_rule.rs','if !ignored {','if false {'),
('question in feature answered yes',P+'feature.rs','match ignores(&made.path, &format!("{prefix}target/")) {','match ignores(&made.path, &format!("{prefix}target/")).map(|_| true) {'),
('retry adds with force instead of pruning every record',P+'take.rs','''            added = prune_worktrees(&pool.root)
                .map_err(|_| first)
                .and_then(|()| add_detached_worktree(&pool.root, &path, commit));''','''            added = knowledge_architect_git::git(&pool.root).args(["worktree","add","--quiet","--force","--detach","--"]).args([path.as_os_str()]).args([commit]).output().map(|_| ()).map_err(|_| first);'''),
('take skips rather than removes a failed hook worktree',P+'take.rs','if !path.join(".git").exists() {\n        return None;','if true {\n        return None;'),
('no worktree prune in prune',P+'prune.rs','if !pruned.slots.is_empty() {','if false {'),
('no slot reservation needed',P+'pool.rs','                if !legacy {\n                    require_reservation','                if false {\n                    require_reservation'),
('no redirect check at open',P+'pool.rs','            plain_directory(path)?;\n        }\n        for records','            let _ = plain_directory(path);\n        }\n        for records'),
('no redirect check of records',P+'pool.rs','                    unredirected(&records.join(name))?;','                    let _ = unredirected(&records.join(name));'),
('tracked pool files allowed',P+'pool.rs','        if let Some(path) = knowledge_architect_git::indexed_under(','        if let (true, Some(path)) = (false, knowledge_architect_git::indexed_under('),
('row.verify skipped',P+'pool.rs','row.verify(self.dir.parent().expect("metadata has a parent"))\n                    .map_err','Ok::<(), std::io::Error>(())\n                    .map_err'),
('prunable accepted',P+'pool.rs','if row.prunable {','if false {'),
('rollback ignores hidden entries',P+'unrecorded.rs','    visible_index(path)?;\n    expected_head(path, commit, branch)?;\n    knowledge','    expected_head(path, commit, branch)?;\n    knowledge'),
('feature branch @ accepted',P+'feature.rs','    if dir_name(branch) == "@" {','    if false {'),
('exclusive create of feature dir',P+'feature.rs','match std::fs::create_dir(&path) {','match std::fs::create_dir_all(&path) {'),
('pool GIT_INDEX_FILE check of take',P+'take.rs','if std::env::var_os("GIT_INDEX_FILE").is_some() {','if false {'),
]
only=sys.argv[1:] 
env=dict(os.environ,TMPDIR=S+'/tmp',GIT_CEILING_DIRECTORIES=S+'/tmp')
for m in M:
    name,f,a,b=m[:4]
    if only and not any(o in name for o in only): continue
    p=os.path.join(R,f); t=open(p).read(); n=t.count(a)
    if n<1: print('!!',name,'NOT FOUND'); continue
    u=t.replace(a,b) if len(m)>4 else t.replace(a,b,1)
    if name.startswith('tracked pool'):
        u=u.replace('''        .map_err(|e| format!("cannot check tracked files: {e}"))?
        {''','''        .map_err(|e| format!("cannot check tracked files: {e}"))?)
        {''',1)
    open(p,'w').write(u)
    try:
        r=subprocess.run(['cargo','test','-j8','--no-fail-fast','-p','knowledge-architect-worktree-pool','-p','knowledge-architect-git'],cwd=R,env=env,capture_output=True,text=True)
        o=r.stdout+r.stderr
        fails=sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',o,re.M)))
        if 'could not compile' in o: fails=['DOES NOT COMPILE: '+' | '.join(re.findall(r'^error.*',o,re.M)[:2])]
        elif r.returncode and not fails: fails=['exit %d '%r.returncode+o[-400:]]
        print('##',name,'(%d place)'%n if len(m)<5 else '(all places)','->',fails or 'NO TEST FAILS',flush=True)
    finally: open(p,'w').write(t)
