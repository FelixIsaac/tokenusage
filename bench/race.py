# The three-way race: wall time (best and median) and involuntary context switches, taking turns in random order.
import os,random,resource,statistics as st,subprocess,sys,time
B=os.environ['TU_BENCH']; E=dict(os.environ,HOME=B+'/home')
RF=['--only','claude','--json','--no-history-db','--no-history-overrides','--no-antigravity','--offline']; BREW='/opt/homebrew/bin/tu'
P=dict(E,TWIN_PLAIN_THREADS='1')
V={'scratch rust tu 1.14.0':([BREW,'daily',*RF,'--no-incremental-cache'],E),'scratch twin, plain threads':([B+'/tu-twin','--no-cache'],P),
 'scratch twin':([B+'/tu-twin','--no-cache'],E),'scratch blood per file':([B+'/tu-blood','--json','--no-cache','--stat-each'],E),'scratch blood':([B+'/tu-blood','--json','--no-cache'],E),
 'cached  rust tu 1.14.0':([BREW,'daily',*RF],E),'cached  twin, plain threads':([B+'/tu-twin'],P),'cached  twin':([B+'/tu-twin'],E),'cached  blood per file':([B+'/tu-blood','--json','--stat-each'],E),'cached  blood':([B+'/tu-blood','--json'],E)}
R={k:[] for k in V}
def go(p,n):
    ks=[k for k in V if k.startswith(p)]
    for _ in range(n):
        random.shuffle(ks)
        for k in ks:
            a=resource.getrusage(resource.RUSAGE_CHILDREN); t=time.perf_counter()
            subprocess.run(V[k][0],env=V[k][1],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,check=True)
            w=time.perf_counter()-t; b=resource.getrusage(resource.RUSAGE_CHILDREN)
            R[k].append((w*1e3,b.ru_nivcsw-a.ru_nivcsw,(b.ru_utime+b.ru_stime-a.ru_utime-a.ru_stime)*1e3))
print('load',[round(x) for x in os.getloadavg()]); go('scratch',int(sys.argv[1])); go('cached',int(sys.argv[2])); print('load',[round(x) for x in os.getloadavg()])
print(f"{'':30}{'n':>4}{'best ms':>9}{'quarter':>9}{'median':>9}{'3/4':>7}{'cpu ms':>9}{'pushed off':>12}")
for k,r in R.items(): print(f"{k:30}{len(r):>4}{min(x[0] for x in r):>9.0f}{st.quantiles([x[0] for x in r])[0]:>9.0f}{st.median(x[0] for x in r):>9.0f}{st.quantiles([x[0] for x in r])[2]:>7.0f}{st.median(x[2] for x in r):>9.0f}{st.median(x[1] for x in r):>12.0f}")
