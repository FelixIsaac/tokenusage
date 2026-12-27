# Cut every log at a random byte, run (fills the cache), restore the full log, run again, compare with a fresh run.
import os,random,subprocess,sys,json
B=os.path.dirname(os.path.abspath(__file__)); H=B+'/grow'; random.seed(7)
env=dict(os.environ,HOME=H)
def run(*a): return subprocess.run([B+'/tu-blood','daily','--json',*a],env=env,capture_output=True,check=True).stdout
logs=[os.path.join(r,f) for r,_,fs in os.walk(H+'/.claude/projects') for f in fs if f.endswith('.jsonl')]
full={p:open(p,'rb').read() for p in logs}
fresh=run('--no-cache')
for turn in range(3):
    for p in logs:
        d=full[p]; open(p,'wb').write(d[:random.randrange(len(d)+1)])
    run()
    for p in logs: open(p,'wb').write(full[p])
    got=run(); print('round',turn,len(logs),'logs grown, same as fresh:',got==fresh)
