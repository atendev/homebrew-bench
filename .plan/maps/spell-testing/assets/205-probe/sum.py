import json,sys,os
S=os.path.dirname(os.path.abspath(__file__))
def rows(l,i):
    try: d=json.load(open(f'{S}/{l}-{i}.out'))['data']
    except Exception: return {}
    out={}
    def walk(o):
        if isinstance(o,dict):
            if 'party_level' in o and 'status' in o: out[(o.get('kind'),o['party_level'],o.get('cast_level'))]=o; return
            for v in o.values(): walk(v)
        elif isinstance(o,list):
            for v in o: walk(v)
    walk(d); return out
def cell(r):
    if not r: return '-'
    w=r.get('win_lift')
    if not w: return r['status']
    c=r.get('casts', r.get('cast_count'))
    return f"{w.get('mean'):+.3f}"+(f"/{c}" if c is not None else '')+f"/w{r.get('control_win_rate',0):.3f}"
a,b=sys.argv[1],sys.argv[2]
for i in sys.argv[3:]:
    A,B=rows(a,i),rows(b,i)
    for k in sorted(set(A)|set(B),key=str):
        if k[0]!='headline' and k[0] is not None: continue
        x,y=cell(A.get(k)),cell(B.get(k))
        if x!=y: print(i,k[1],a,x,b,y)
    print(i,'rows',len(A),len(B))
