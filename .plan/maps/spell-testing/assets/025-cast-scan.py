import json,sys,glob,os,collections
root=sys.argv[1]
eff=json.load(open(os.path.join(root,'data/spells/effects.json')))
spells=eff['spells'] if isinstance(eff,dict) and 'spells' in eff else eff
lv={s['id']:s['level'] for s in (spells.values() if isinstance(spells,dict) else spells)}
def walk(o,out):
    if isinstance(o,dict):
        if 'spell_id' in o: out.append(o)
        for v in o.values(): walk(v,out)
    elif isinstance(o,list):
        for v in o: walk(v,out)
st=collections.Counter(); unk=collections.Counter(); hb=[]
def has_hb(o):
    if isinstance(o,dict):
        if o.get('source')=='homebrew': return True
        return any(has_hb(v) for v in o.values())
    if isinstance(o,list): return any(has_hb(v) for v in o)
    return False
files=[f for f in glob.glob(os.path.join(root,'data/**/*.json'),recursive=True) if not f.endswith('effects.json')]
files+=glob.glob(os.path.join(root,'bench*/tests/**/*.json'),recursive=True)
files+=glob.glob(os.path.join(root,'.agents/**/*.json'),recursive=True)
for f in files:
    try: d=json.load(open(f))
    except Exception: st['unparsed_file']+=1; continue
    if has_hb(d): hb.append(f)
    out=[];walk(d,out)
    for c in out:
        if 'upcast' not in c: st['no_upcast_key']+=1; continue
        sl=c.get('slot_level'); L=lv.get(c['spell_id'])
        if L is None: st['unknown_spell']+=1; unk[(c['spell_id'],sl,c['upcast'])]+=1
        elif sl is None: st['null_slot']+=1
        elif sl>L: st[('above',c['upcast'])]+=1
        else: st[('at',c['upcast'])]+=1
print(dict(st)); print(dict(unk)); print('files',len(files)); print('homebrew_source_files',hb)
