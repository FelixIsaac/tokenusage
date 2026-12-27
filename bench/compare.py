import json,sys
a,b=(json.load(open(p)) for p in sys.argv[1:3])
F=["input_tokens","cache_creation_input_tokens","cache_read_input_tokens","output_tokens","reasoning_output_tokens"]
def flat(j):
    k=next(x for x in ("daily","weekly","monthly") if x in j)
    return {(r.get("date") or r.get("week") or r.get("month"),m):t for r in j[k] for m,t in r["models"].items()}
A,B=flat(a),flat(b)
bad=0; worst=0
for k in sorted(set(A)|set(B)):
    x,y=A.get(k),B.get(k)
    if x is None or y is None:
        bad+=1; print("only in","rust" if y is None else "blood",k,x or y); continue
    d={f:(x[f],y[f]) for f in F if x[f]!=y[f]}
    c=abs(x["cost_usd"]-y["cost_usd"]); worst=max(worst,c)
    if d or c>0.005: bad+=1; (bad<=25) and print(k,d,f"cost {x['cost_usd']:.4f} {y['cost_usd']:.4f}")
print(f"{len(A)} rust rows, {len(B)} blood rows, {bad} differ, worst cost gap ${worst:.6f}")
for f in F+["cost_usd"]: print(f"  {f:30} {a['totals'][f]:>18} {b['totals'][f]:>18}")
