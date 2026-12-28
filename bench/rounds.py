# Races in single rounds and sorts them by how idle the Mac was just before and just after each one.
# rounds.py collect: until there are 30 quiet and 30 busy rounds, or 5 hours have passed.
# rounds.py show: the summary so far. Every round is kept in $TU_BENCH/out/rounds.jsonl.
import json,os,random,re,resource,statistics as st,subprocess,sys,time
B=os.environ['TU_BENCH']; os.makedirs(B+'/out',exist_ok=True); F=B+'/out/rounds.jsonl'; E=dict(os.environ,HOME=B+'/home')
BREW=['/opt/homebrew/bin/tu','daily','--only','claude','--json','--no-history-db','--no-history-overrides','--no-antigravity','--offline']
P=dict(E,TWIN_PLAIN_THREADS='1'); T,L,N=B+'/tu-twin',B+'/tu-blood',B+'/tu-final'
V={'scratch rust tu 1.14.0':(BREW+['--no-incremental-cache'],E),'scratch twin, plain threads':([T,'--no-cache'],P),'scratch twin':([T,'--no-cache'],E),'scratch blood, same design':([L,'--json','--no-cache','--stat-each'],E),'scratch blood, final':([N,'--json','--no-cache'],E),
 'cached  rust tu 1.14.0':(BREW,E),'cached  twin, plain threads':([T],P),'cached  twin':([T],E),'cached  blood, same design':([L,'--json','--stat-each'],E),'cached  blood, final':([N,'--json'],E)}
def idle():
    o=subprocess.run(['top','-l','2','-s','1','-n','0'],capture_output=True,text=True).stdout
    return float(re.findall(r'([\d.]+)% idle',o)[-1])
def kind(r): return 'quiet' if min(r['idle'])>=70 else 'busy' if max(r['idle'])<=35 else 'between'
def rows(): return [json.loads(l) for l in open(F)] if os.path.exists(F) else []
def show():
    R=rows(); print({k:sum(kind(r)==k for r in R) for k in ('quiet','busy','between')})
    for k in ('quiet','busy'):
        rs=[r for r in R if kind(r)==k]
        if len(rs)<4: continue
        print(f"\n{k:30}{'quarter':>9}{'median':>9}{'3/4':>7}   times faster than tu, same round")
        for v in V:
            q=st.quantiles([r['ms'][v] for r in rs]); base=v[:8]+'rust tu 1.14.0'
            print(f"{v:30}{q[0]:>9.0f}{q[1]:>9.0f}{q[2]:>7.0f}{st.median(r['ms'][base]/r['ms'][v] for r in rs):>9.2f}")
if sys.argv[1]=='show': show(); sys.exit()
end=time.time()+(float(sys.argv[2]) if len(sys.argv)>2 else 5*3600)
for v in V: subprocess.run(V[v][0],env=V[v][1],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,check=True)
while time.time()<end:
    n={k:sum(kind(r)==k for r in rows()) for k in ('quiet','busy')}
    if min(n.values())>=30: break
    a=idle()
    if (a>=70 and n['quiet']>=30) or (a<=35 and n['busy']>=30) or 35<a<70: time.sleep(20); continue
    ms={}
    for v in random.sample(list(V),len(V)):
        t=time.perf_counter(); subprocess.run(V[v][0],env=V[v][1],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,check=True); ms[v]=(time.perf_counter()-t)*1e3
    with open(F,'a') as f: f.write(json.dumps({'idle':[a,idle()],'ms':ms})+'\n')
    time.sleep(4 if a>=70 else 40)
show()
