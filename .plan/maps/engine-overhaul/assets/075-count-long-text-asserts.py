import re,sys,subprocess,os
REV=os.environ.get('REV')
files=subprocess.check_output(['git','ls-files','*.rs']).decode().split()
strs=re.compile(r'"((?:[^"\\]|\\.)*)"')
class L:
    @staticmethod
    def search(o): return any(len(m.group(1))>=30 for m in strs.finditer(o))
lit=L
tot=0;per={}
EQ=re.compile(r'==\s*&?(format!\()?"((?:[^"\\]|\\.){30,})"|"((?:[^"\\]|\\.){30,})"\s*==')
def split_args(s):
    out=[];d=0;cur='';i=0;ins=False
    while i<len(s):
        c=s[i]
        if ins:
            cur+=c
            if c=='\\': cur+=s[i+1];i+=1
            elif c=='"': ins=False
        elif c=='"': ins=True;cur+=c
        elif c in '([{': d+=1;cur+=c
        elif c in ')]}': d-=1;cur+=c
        elif c==',' and d==0: out.append(cur);cur=''
        else: cur+=c
        i+=1
    out.append(cur);return out
for f in files:
    t=subprocess.check_output(['git','show',REV+':'+f]).decode() if REV else open(f).read()
    for m in re.finditer(r'\bassert(_eq|_ne)?!\(',t):
        i=m.end();d=1;ins=False;j=i
        while d:
            c=t[j]
            if ins:
                if c=='\\': j+=1
                elif c=='"': ins=False
            elif c=='"': ins=True
            elif c in '([{': d+=1
            elif c in ')]}': d-=1
            j+=1
        args=split_args(t[i:j-1])
        if m.group(1): ops=args[:2]
        else:
            ops=[a for a in args[:1] if EQ.search(a)]
        if any(lit.search(o) for o in ops):
            tot+=1;per.setdefault(f,[]).append(t.count('\n',0,m.start())+1)
print(tot)
if len(sys.argv)>1:
    for f,l in sorted(per.items(),key=lambda x:-len(x[1])): print(len(l),f,l)
