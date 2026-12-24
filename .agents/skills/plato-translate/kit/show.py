"""usage: python3 show.py <findings.json>...   prints readers' findings, numbered as apply.py counts them"""
import json,sys
for f in sys.argv[1:]:
    print("=====",f)
    for i,x in enumerate(json.load(open(f))):
        print(f"[{i}] {x['file'].split('/')[-1][:3]} {x['section']} {x['kind']}\n  - {x['english']}\n  + {x['proposal']}\n  ? {x['why']}")
