# Runs every variant in turn, in a new random order each round, and reports wall time and processor time.
import os,random,resource,statistics as st,subprocess,sys,time,json
B=os.path.dirname(os.path.abspath(__file__)); env=dict(os.environ,HOME=B+'/home')
RF=['--only','claude','--json','--no-history-db','--no-history-overrides','--no-antigravity']
BREW,CARGO='/opt/homebrew/bin/tu','/Users/felix/.cargo/bin/tu'
V={
 'cached  rust (brew release)':[BREW,'daily',*RF],
 'cached  rust twin':[B+'/tu-twin'],
 'cached  blood':[B+'/tu-blood','daily','--json'],
 'cached  blood, asks per file':[B+'/tu-blood','daily','--json','--stat-each'],
 'scratch rust (brew release)':[BREW,'daily',*RF,'--no-incremental-cache'],
 'scratch rust twin':[B+'/tu-twin','--no-cache'],
 'scratch blood':[B+'/tu-blood','daily','--json','--no-cache'],
 'scratch blood, asks per file':[B+'/tu-blood','daily','--json','--no-cache','--stat-each'],
}
def once(cmd):
    a=resource.getrusage(resource.RUSAGE_CHILDREN); t=time.perf_counter()
    subprocess.run(cmd,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,check=True)
    w=time.perf_counter()-t; b=resource.getrusage(resource.RUSAGE_CHILDREN)
    return w,b.ru_utime-a.ru_utime,b.ru_stime-a.ru_stime
res={k:[] for k in V}
def rounds(prefix,n):
    ks=[k for k in V if k.startswith(prefix)]
    for k in ks: once(V[k])
    for _ in range(n):
        random.shuffle(ks)
        for k in ks: res[k].append(once(V[k]))
print('load before',os.getloadavg())
rounds('cached',int(sys.argv[1])); rounds('scratch',int(sys.argv[2]))
print('load after ',os.getloadavg())
print(f"{'':32}{'n':>4}{'best':>9}{'median':>9}{'worst':>9}{'user':>8}{'system':>8}   (ms)")
for k,r in res.items():
    w=[x[0]*1e3 for x in r]
    print(f"{k:32}{len(r):>4}{min(w):>9.0f}{st.median(w):>9.0f}{max(w):>9.0f}{st.median(x[1] for x in r)*1e3:>8.0f}{st.median(x[2] for x in r)*1e3:>8.0f}")
json.dump(res,open(B+'/out/bench-%d.json'%time.time(),'w'))
