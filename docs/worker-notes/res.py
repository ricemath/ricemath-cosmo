import re,sys
for f in sys.argv[1:]:
    s=open(f).read().split('\n')
    i=next(k for k,l in enumerate(s) if l.startswith('<<<<<<<'))
    m=s.index('=======',i)
    e=next(k for k in range(m,len(s)) if s[k].startswith('>>>>>>>'))
    ours,theirs=s[i+1:m],s[m+1:e]
    if len(ours)!=1 or len(theirs)!=1:
        print("SKIP",f,len(ours),len(theirs));continue
    o,t=ours[0],theirs[0]
    ft=re.search(r'\[Fortran[^\]]*\]\([^)]*\)',t).group(0)
    o2=re.sub(r'\[Fortran[^\]]*\]\([^)]*\)',lambda _:ft,o)
    chk=re.sub(r'\[COBOL\]\([^)]*\) \| ','',o2)
    print(f,chk==t)
    s[i:e+1]=[o2]
    open(f,'w').write('\n'.join(s))
