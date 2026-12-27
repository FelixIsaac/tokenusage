# Reads from disk: every run gets a fresh copy-on-write clone, whose files macOS doesn't have in memory yet.
import os,random,re,shutil,statistics as st,subprocess,sys,tempfile
B=os.environ['TU_BENCH']; RF=['daily','--only','claude','--json','--no-history-db','--no-history-overrides','--no-antigravity','--offline','--no-incremental-cache']
V={'rust tu 1.14.0':['/opt/homebrew/bin/tu',*RF],'blood, final':[B+'/tu-final','--json','--no-cache']}
R={}
for n in range(int(sys.argv[1])):
    for k in random.sample(list(V),len(V)):
        with tempfile.TemporaryDirectory(dir=B,prefix='cold.') as d:
            os.makedirs(d+'/.claude'); os.makedirs(d+'/Library/Caches')
            subprocess.run(['cp','-cR',B+'/home/.claude/projects',d+'/.claude/projects'],check=True)
            shutil.copytree(B+'/home/Library/Caches/tokenusage',d+'/Library/Caches/tokenusage',ignore=shutil.ignore_patterns('parse-cache*'))
            for state in ('disk','memory'):
                e=subprocess.run(['/usr/bin/time','-l',*V[k]],env=dict(os.environ,HOME=d),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True).stderr
                m=re.search(r'([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys',e); R.setdefault((state,k),[]).append([float(x) for x in m.groups()])
print(f"{'':28}{'best s':>8}{'median':>8}{'user':>7}{'sys':>7}")
for s in ('disk','memory'):
    for k in V: r=R[s,k]; print(f"{s:8}{k:20}{min(x[0] for x in r):>8.2f}"+''.join(f"{st.median(x[i] for x in r):>{w}.2f}" for i,w in ((0,8),(1,7),(2,7))))
