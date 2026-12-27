# Instructions, cycles and peak memory per run, from /usr/bin/time -l. Median of n runs, taking turns.
import os,re,statistics as st,subprocess,sys
B=os.path.dirname(os.path.abspath(__file__)); env=dict(os.environ,HOME=B+'/home')
RF=['--only','claude','--json','--no-history-db','--no-history-overrides','--no-antigravity']
BREW='/opt/homebrew/bin/tu'
V={'cached  rust tu 1.14.0':[BREW,'daily',*RF],'cached  rust twin':[B+'/tu-twin'],'cached  blood per file':[B+'/tu-blood','--json','--stat-each'],'cached  blood':[B+'/tu-blood','--json'],
 'scratch rust tu 1.14.0':[BREW,'daily',*RF,'--no-incremental-cache'],'scratch rust twin':[B+'/tu-twin','--no-cache'],'scratch blood per file':[B+'/tu-blood','--json','--no-cache','--stat-each'],'scratch blood':[B+'/tu-blood','--json','--no-cache']}
R={k:[] for k in V}
for _ in range(int(sys.argv[1])):
    for k,c in V.items():
        e=subprocess.run(['/usr/bin/time','-l',*c],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True).stderr
        R[k].append([int(re.search(r'(\d+)\s+'+w,e)[1]) for w in ('instructions retired','cycles elapsed','peak memory footprint')])
print(f"{'':26}{'G instr':>9}{'G cycles':>10}{'peak MB':>9}")
for k,r in R.items(): print(f"{k:26}{st.median(x[0] for x in r)/1e9:>9.2f}{st.median(x[1] for x in r)/1e9:>10.2f}{st.median(x[2] for x in r)/1e6:>9.0f}")
