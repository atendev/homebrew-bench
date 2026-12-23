import re,os,collections,sys
R='bench-core/src'
G={'policy':['tactics','pre_cast'],'sim':['baseline','batch','spell_panel','spell_lift','spell_report','regen','verify','row_fingerprint','journal'],
'live':['live','store','digest','cast_card','override_path','rules_vintage'],
'rules':['effect','encounter','stat_block','spell','rng','engine','summon','log','rules','party','choice'],
'shared':['config','embedded','error','paths','schema','testing']}
own={m:g for g,ms in G.items() for m in ms}
edges=collections.defaultdict(lambda:[[],[]]); size=collections.Counter()
for d,_,fs in os.walk(R):
  for f in fs:
    if not f.endswith('.rs'):continue
    p=os.path.join(d,f); rel=os.path.relpath(p,R); m=rel.split('/')[0].removesuffix('.rs')
    if m=='lib':continue
    t=open(p).read(); test='/tests' in rel or rel.endswith('tests.rs') or m=='testing'
    if m not in own: print('unmapped',m)
    cut=t.find('#[cfg(test)]\nmod ')
    for i,l in enumerate(t.split('\n'),1):
      size[(own.get(m),test)]+=1
      s=l.strip()
      if s.startswith('//'):continue
      off=sum(1 for _ in ()) 
      names=set(re.findall(r'crate::([a-z_]+)',l))
      for n in names:
        if n in own and own[n]!=own.get(m):
          intest=test or (cut>=0 and i>t[:cut].count('\n'))
          edges[(own.get(m),own[n])][intest].append(f'{rel}:{i} {n}')
print(dict(size))
for k,v in sorted(edges.items(),key=str):
  print(k,'nontest',len(v[0]),'test',len(v[1])); 
  if k[0]=='rules' or k in[('policy','sim'),('policy','live'),('sim','live'),('live','sim'),('shared','sim'),('shared','live'),('shared','policy')]: print('   ',v[0][:14],'\n   T',v[1][:8])
