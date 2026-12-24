"""usage: python3 apply.py <corpus> <findings.json> <numbers to leave out: 3,7 or -> [override.json]   (from the repo root)
Applies one reviewer's accepted findings to our English files and prints each place as it now reads. override.json,
{"5": "better wording"}, replaces a proposal. MISS: the English quoted was not found exactly once; do it by hand.
Run once per reviewer: a second run reports every finding as MISS or applies it twice."""
import json,sys
c,f,skip=sys.argv[1],sys.argv[2],set(map(int,filter(str.isdigit,sys.argv[3].split(","))))
ov=json.load(open(sys.argv[4])) if len(sys.argv)>4 else {}
for i,x in enumerate(json.load(open(f))):
    if i in skip: continue
    p=f"assets/{c}/curated/md_modernized_translated/"+x["file"].split("/")[-1]; s=open(p).read()
    a,b=x["english"],ov.get(str(i),x["proposal"])
    if s.count(a)!=1: print("MISS",i,x["file"].split("/")[-1][:3],s.count(a),a[:90]); continue
    s=s.replace(a,b); open(p,"w").write(s); j=s.index(b); print(i,"…",s[max(0,j-110):j+len(b)+90].replace("\n","⏎"))
