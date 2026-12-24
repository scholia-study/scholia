"""usage: python3 check.py <corpus> [file prefix...]   (from anywhere in the repo)
Compares our English files of a staged dialogue with the Greek, block by block: headings, speakers, markers, verse
lines, sentence counts, brackets, forbidden marks. It works file by file, so a translator can run it before every
file exists. Speaker names come from the table in assets/<corpus>/GOLDEN.md."""
import re,sys,glob,os,subprocess
c=sys.argv[1]; pre=sys.argv[2:]; A=subprocess.check_output(["git","rev-parse","--show-toplevel"],text=True).strip()+"/assets/"+c; R=A+"/curated/"
NAMES=dict(re.findall(r"(?m)^\| ([Ͱ-Ͽἀ-῿][^|]*?) \| ([^|]+?) \| [\d,]+ \|$",open(A+"/GOLDEN.md").read()))
def load(p):
    s=open(p).read(); head,body=s.split("---",2)[1:]
    return head,[x.strip() for x in re.split(r"\n\s*\n",body) if x.strip()]
mk=lambda t:re.findall(r"\{\{\{ (\w+) \}\}\}",t)
clean=lambda t:" ".join(re.sub(r"\{\{\{.*?\}\}\}"," ",t).split())
def runs(t):
    out=[]
    for l in t.split("\n"):
        k=l.startswith("| ")
        if k or not out or out[-1][0]!=k: out.append([k,l])
        else: out[-1][1]+=" "+l
    return out
def cut(t,pat):
    r=[]
    for v,x in runs(t): r+=[clean(x)] if v else [y for y in re.split(pat,clean(x)) if y]
    return r
gr=lambda t:cut(t,r"(?<=[.;])\s+")
en=lambda t:cut(t,r"(?<=[.?!…])\s+")
bad=0
for g in sorted(glob.glob(R+"md_modernized/*.md")):
    n=os.path.basename(g)
    if pre and not any(n.startswith(x) for x in pre): continue
    e=R+"md_modernized_translated/"+n
    if not os.path.exists(e): print(n,"MISSING"); bad+=1; continue
    (h1,b1),(h2,b2)=load(g),load(e); err=[]
    if h1!=h2: err.append("front matter differs")
    if len(b1)!=len(b2): err.append(f"paragraphs: Greek {len(b1)}, English {len(b2)}")
    for i,(x,y) in enumerate(zip(b1,b2),1):
        if x.startswith("## "):
            if x!=y: err.append(f"block {i}: heading differs")
            continue
        if x.startswith("@ "):
            if y!="@ "+NAMES.get(x[2:].strip(),"?"): err.append(f"block {i}: speaker line {y[:40]!r}")
            continue
        if mk(x)!=mk(y): err.append(f"block {i}: markers {mk(x)} vs {mk(y)}")
        if [v for v,_ in runs(x)]!=[v for v,_ in runs(y)]: err.append(f"block {i}: verse lines")
        a,b=gr(x),en(y)
        if len(a)!=len(b):
            err.append(f"block {i}: sentences Greek {len(a)}, English {len(b)}")
            err+= [f"    {k+1}. {(a[k][:50] if k<len(a) else '—')}  ||  {(b[k][:60] if k<len(b) else '—')}" for k in range(max(len(a),len(b)))]
        for k in "⟨⟩[]…":
            if x.count(k)!=y.count(k): err.append(f"block {i}: {k} Greek {x.count(k)}, English {y.count(k)}")
        if re.search(("[()]|" if "(" not in x else "")+r"[!“”‘’]|[^\s—]\{\{\{|\}\}\}\S|(^|\s)'",y): err.append(f"block {i}: '!', a parenthesis, a curly or single quote, a closing mark after . or ?, or a marker without its spaces")
    print(n,"ok" if not err else "\n  "+"\n  ".join(err)); bad+=bool(err)
print("ALL OK" if not bad else f"{bad} file(s) to fix")
