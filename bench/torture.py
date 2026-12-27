# Random changes to a small tree of logs. After every batch, a run with the cache must equal a run without it.
# torture.py BATCHES: most batches backdate folder times so that they count as settled; every tenth waits for real.
import itertools,json,os,random,shutil,subprocess,sys,tempfile,time
B=os.environ['TU_BENCH']; EXE=os.environ.get('TU_EXE',B+'/tu-blood'); random.seed(int(sys.argv[2]) if len(sys.argv)>2 else 5); n=itertools.count(1)
def line(day=None):
    i=next(n); return json.dumps({'type':'assistant','timestamp':f'2026-12-{day or random.randint(1,27):02}T10:00:00Z','requestId':f'r{i}','message':{'id':f'm{i}','model':random.choice(['claude-sonnet-4-5','claude-opus-4-5']),'usage':{'input_tokens':i%97+1,'output_tokens':random.randint(1,900)}}})+'\n'
def text(k): return ''.join(line() for _ in range(k))
with tempfile.TemporaryDirectory(dir=B,prefix='rw.') as H:
    R=H+'/.claude/projects'; os.makedirs(R+'/a/b'); os.makedirs(R+'/c'); os.makedirs(H+'/Library/Caches/tokenusage'); env=dict(os.environ,HOME=H)
    def run(*a): p=subprocess.run([EXE,'daily','--json',*a],env=env,capture_output=True,text=True); assert p.returncode==0,p.stderr[-600:]; return p.stdout
    dirs=lambda: [d for d,_,_ in os.walk(R)]; files=lambda: [os.path.join(d,f) for d,_,fs in os.walk(R) for f in fs if f.endswith('.jsonl')]
    def new(): open(f'{random.choice(dirs())}/{next(n)}.jsonl','w').write(text(random.randint(0,4)))
    def add(f): open(f,'a').write(text(random.randint(1,3)))
    def part(f): l=line(); open(f,'a').write(l[:random.randrange(len(l))])
    def cut(f): d=open(f).read(); open(f,'w').write(d[:random.randrange(len(d)+1)])
    def redo(f): open(f,'w').write(text(random.randint(0,6)))
    def same(f): d=open(f).read(); edited.add(f); open(f,'w').write(d.replace('"output_tokens": 1','"output_tokens": 2')); 
    def move(f): os.rename(f,f'{random.choice(dirs())}/{next(n)}.jsonl')
    def newdir(): d=f'{random.choice(dirs())}/d{next(n)}'; os.mkdir(d); open(d+'/x.jsonl','w').write(text(2))
    def movedir():
        ds=dirs()[1:]
        if ds: d=random.choice(ds); os.rename(d,f'{R}/m{next(n)}')
    def dropdir():
        ds=dirs()[1:]
        if len(ds)>3: shutil.rmtree(random.choice(ds))
    for _ in range(6): new()
    bad=0; clock=int(time.time())-10**7; seen={}
    for b in range(int(sys.argv[1])):
        did=[]; edited=set(); touched=set()
        for _ in range(random.randint(1,4)):
            op=random.choice([new,new,add,add,add,part,cut,redo,same,move,os.unlink,newdir,movedir,dropdir]); did.append(op.__name__)
            if op in (new,newdir,movedir,dropdir): op()
            elif files():
                f=random.choice(files())
                if op is same and f in touched or f in edited: continue
                touched.add(f); op(f)
        if b%10==9: time.sleep(1.1)
        else:
            for d in dirs():
                m=os.stat(d).st_mtime_ns
                if seen.get(d)!=m: clock+=1; os.utime(d,(clock,clock)); seen[d]=os.stat(d).st_mtime_ns
        c,f=run(),run('--no-cache')
        if c!=f:
            bad+=1; print('batch',b,did,'differs'); C,F=(json.loads(x)['totals'] for x in (c,f)); print('  cached',C,'\n  fresh ',F)
            if os.environ.get('KEEP') and bad==1: shutil.copytree(H,os.environ['KEEP'],symlinks=True); open(os.environ['KEEP']+'/c.json','w').write(c); open(os.environ['KEEP']+'/f.json','w').write(f)
        if bad>4: break
    print(b+1,'batches,',len(files()),'logs at the end,',bad,'wrong')
