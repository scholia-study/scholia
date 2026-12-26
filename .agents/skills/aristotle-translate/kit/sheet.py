"""The working sheet of one chapter: the Greek as numbered sentences, and back again as markdown.

    python3 sheet.py show  <corpus> <file prefix>               print the Greek, one numbered sentence at a time
    python3 sheet.py build <corpus> <file prefix> <sheet file>  write our English file from a filled-in sheet

A sheet has one item per sentence: a line `@@ 3.12` (paragraph 3, sentence 12), then its text on the next line.
The marker that opens a sentence is not shown; `build` puts it in, with the front matter, the heading, the paragraph
breaks and the `+ ` of a verse line. Only markers inside a sentence are shown, and those must come back.
`build` writes nothing unless every item is there and keeps the rules."""
import re,sys,glob,os,subprocess
ROOT=subprocess.check_output(["git","rev-parse","--show-toplevel"],text=True).strip()
MARK=r"\{\{\{ \w+ \}\}\}"
END=re.compile(r"""[.?]["”]?$"""); INNER=re.compile(r"""[.?!…]["”)\]⟩]*\s+(?=["“(\[⟨]*[A-Z])""")

def greek(corpus,prefix):
    paths=glob.glob(f"{ROOT}/assets/{corpus}/curated/md_modernized/{prefix}*.md")
    if len(paths)!=1: sys.exit(f"{len(paths)} files start with {prefix}")
    _,front,body=open(paths[0]).read().split("---",2)
    return paths[0],front,[b.strip() for b in re.split(r"\n\s*\n",body) if b.strip()]

def items(block):
    """(what stands before it, opening marker, text) for each sentence or verse line of a paragraph."""
    out=[]
    for line in block.split("\n"):
        verse=line.startswith("+ "); line=line.removeprefix("+ ")
        pieces=[line] if verse else re.split(r"(?<=[.;])\s+|\s+(?=\|\|\|)",line)
        for k,piece in enumerate(pieces):
            glue="" if not out else ("\n+ " if verse else "\n" if k==0 else " ")
            if verse and not out: glue="+ "
            if piece.startswith("|||"): glue,piece=" |||",piece[3:]
            m=re.match(MARK+r"\s*",piece); mark=m[0].strip()+" " if m else ""
            out.append((glue,mark,piece[len(m[0]):] if m else piece))
    return out

def numbered(blocks):
    for p,block in enumerate((b for b in blocks if not b.startswith("## ")),1):
        for s,item in enumerate(items(block),1): yield f"{p}.{s}",item

def check(key,source,text):
    a,b=re.findall(MARK,source),re.findall(MARK,text); bad=[]
    if a!=b: bad.append(f"markers {b}, the Greek has {a}")
    if re.search(r"\S"+MARK+"|"+MARK+r"\S",text): bad.append("a marker needs a space on both sides")
    if re.search(MARK+r"\s*[,;:.?]",text): bad.append("a marker stands before punctuation: put it before the word")
    bare=" ".join(re.sub(MARK," ",text).split())
    if source.rstrip("]⟩").endswith((".",";")) and not END.search(bare.rstrip("]⟩")): bad.append("must end with . or ?")
    if source.rstrip("]⟩").endswith(";")!=bare.rstrip(']⟩"').endswith("?"): bad.append("question mark: the Greek and the English differ")
    if INNER.search(bare): bad.append(f"more than one sentence: …{bare[max(0,INNER.search(bare).start()-30):][:60]}")
    if re.match(r"[^A-Za-z]*[a-z]",bare) and not key.endswith("v"): bad.append("must open with a capital")
    if re.search(r"[!“”‘’|_]|\b(e\.g|i\.e|etc|cf|viz)\.",bare): bad.append("a forbidden mark (! | _ curly quotes) or an abbreviation")
    if bare.count("…")!=source.count("…"): bad.append("… only, and always, where the Greek has it")
    if re.search(r"(^|\s)'",bare): bad.append("a single quotation mark")
    if re.search(r"\s—|—\s",bare): bad.append("a dash is closed up: word—word")
    for a,b in ("[]","⟨⟩"):
        if bare.count(a)!=bare.count(b) or bare.count(a)>source.count(a): bad.append(f"{a}{b}: they do not match the Greek")
    if "(" in bare and "(" not in source: bad.append("parentheses only where the Greek has them")
    if re.search(r"[.?]\)",bare): bad.append("a full stop or question mark before )")
    return bad

def main():
    if len(sys.argv)<4: sys.exit(__doc__)
    mode,corpus,prefix=sys.argv[1:4]; path,front,blocks=greek(corpus,prefix)
    if mode=="show":
        for key,(_,_,text) in numbered(blocks): print(f"@@ {key}\n{text}\n")
        return
    got={}
    for m in re.finditer(r"^@@ (\S+)[^\n]*\n(.*?)(?=^@@ |\Z)",open(sys.argv[4]).read(),re.M|re.S):
        if m[1] in got: sys.exit(f"{m[1]} stands twice")
        got[m[1]]=" ".join(m[2].split())
    want=dict(numbered(blocks)); problems=[]
    for key in want.keys()-got.keys(): problems.append(f"{key}: missing")
    for key in got.keys()-want.keys(): problems.append(f"{key}: no such sentence")
    lower=None
    for key,(glue,_,source) in want.items():
        if key in got:
            verse="+ " in glue; tail="v" if verse or lower else ""
            problems+=[f"{key}: {x}" for x in check(key+tail,source,got[key])]
            lower=not source.rstrip("]⟩").endswith((".",";"))
    if problems: sys.exit("NOTHING WRITTEN\n"+"\n".join(sorted(problems,key=lambda x:[int(n) for n in re.findall(r"\d+",x)[:2]])))
    out,p=[],0
    for block in blocks:
        if block.startswith("## "): out.append(block); continue
        p+=1
        texts=[(g,m,got[f"{p}.{s}"]) for s,(g,m,_) in enumerate(items(block),1)]
        # The English splitter sees no sentence end before a bracket, so the break is forced.
        out.append("".join((" |||" if g==" " and t[0] in "[⟨" else g)+m+t for g,m,t in texts))
    target=path.replace("/md_modernized/","/md_modernized_translated/"); os.makedirs(os.path.dirname(target),exist_ok=True)
    open(target,"w").write(f"---{front}---\n\n"+"\n\n".join(out)+"\n")
    print(f"ok {os.path.basename(target)}: {len(want)} sentences")
    for key,(_,_,source) in want.items():
        if any(source.count(c)!=got[key].count(c) for c in "[⟨"): print(f"  {key}: a Greek bracket is not carried (right only if no English word renders it)")
if __name__=="__main__": main()
