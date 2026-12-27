# Ticket 028: exact error and savings of panel early rejection (Wilson interval, checks every c fights).
# Usage: python3 -I 028-early-stopping-dp.py data/baseline/curve.json
import json, math, sys
from math import comb
N=100; LO,HI=0.40,0.80
def wilson(w,n,z):
    p=w/n; d=1+z*z/n; c=(p+z*z/(2*n))/d; h=z*math.sqrt(p*(1-p)/n+z*z/(4*n*n))/d
    return c-h,c+h
def rejects(w,n,z):
    lo,hi=wilson(w,n,z); return hi<LO or lo>HI
def checkpoints(c): return list(range(c,N,c))
def cond_dist(W,z,c):
    # random ordering of W wins in N: return (P reject, expected fights)
    cps=checkpoints(c); state={0:1.0}; prev=0; prej=0.0; ef=0.0
    for k in cps:
        m=k-prev; rem=N-prev; new={}
        for w,pr in state.items():
            rw=W-w
            for x in range(max(0,m-(rem-rw)),min(m,rw)+1):
                q=comb(rw,x)*comb(rem-rw,m-x)/comb(rem,m)
                new[w+x]=new.get(w+x,0)+pr*q
        state={}
        for w,pr in new.items():
            if rejects(w,k,z): prej+=pr; ef+=pr*k
            else: state[w]=pr
        prev=k
    ef+=sum(state.values())*N
    return prej,ef
def first_stop(z,c,allwin):
    for k in checkpoints(c):
        if rejects(k if allwin else 0,k,z): return k
    return N
curve=json.load(open(sys.argv[1]))
lv={1,3,5,7,9,11,13,15,17}
cells=[(x['wins'],x['rounds_median']) for f in curve['fixtures'] for x in f['cells'] if x['level'] in lv and x['fights']==100]
print('proxy cells',len(cells), 'in band',sum(1 for w,_ in cells if 40<=w<=80))
for z,name in [(2.576,'99%'),(3.291,'99.9%'),(3.891,'99.99%')]:
  for c in (5,10,20):
    cache={}
    def cd(W):
        if W not in cache: cache[W]=cond_dist(W,z,c)
        return cache[W]
    worst=max(cd(W)[0] for W in range(40,81))
    w60=max(cd(W)[0] for W in range(50,71))
    fights=sum(cd(w)[1] for w,_ in cells)/ (N*len(cells))
    fr=sum(cd(w)[1]*r for w,r in cells)/sum(N*r for w,r in cells)
    print(f'{name} chunk{c}: stop allwin@{first_stop(z,c,True)} allloss@{first_stop(z,c,False)} | worst P(reject|W in 40..80)={worst:.2e} W50..70={w60:.2e} | fights kept {fights:.0%} fight-rounds kept {fr:.0%}')
