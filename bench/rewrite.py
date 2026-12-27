# Does the cache notice a log that was rewritten, not just appended to? Each case is compared with a run without a cache.
import json,os,subprocess,tempfile,time
B=os.environ['TU_BENCH']
def line(i,out,day='2026-12-01'): return json.dumps({'type':'assistant','timestamp':f'{day}T10:00:00Z','requestId':f'r{i}','message':{'id':f'm{i}','model':'claude-sonnet-4-5','usage':{'input_tokens':10,'output_tokens':out,'cache_read_input_tokens':0,'cache_creation_input_tokens':0}}})+'\n'
A=''.join(line(i,100) for i in range(5))
cases={'grew':A+line(9,7),'cut short':A[:len(line(0,100))*2],'rewritten, same size':''.join(line(i+10,300) for i in range(5)).replace('"r1','"r').replace('"m1','"m'),'rewritten, longer':''.join(line(i,555) for i in range(20,29)),'emptied':'','deleted':None}
T=['--only','claude','--json','--no-history-db','--no-history-overrides','--no-antigravity','--offline']
P={'blood':([B+'/tu-final','daily','--json'],'--no-cache'),'rust tu':(['/opt/homebrew/bin/tu','daily',*T],'--no-incremental-cache')}
for name,after in cases.items():
    row=[]
    for p,(cmd,fresh) in P.items():
        with tempfile.TemporaryDirectory(dir=B,prefix='rw.') as d:
            os.makedirs(d+'/.claude/projects/x'); os.makedirs(d+'/Library/Caches/tokenusage'); f=d+'/.claude/projects/x/a.jsonl'
            env=dict(os.environ,HOME=d); run=lambda *a: json.loads(subprocess.run([*cmd,*a],env=env,capture_output=True,text=True).stdout or '{"totals":{"output_tokens":0}}')['totals']['output_tokens']
            open(f,'w').write(A); run(); time.sleep(.05)
            if after is None: os.unlink(f)
            else: open(f,'w').write(after)
            c,w=run(),run(fresh); row.append(f"{p}: {'ok' if c==w else f'WRONG {c}, should be {w}'}")
    print(f"{name:22}",' | '.join(row))
