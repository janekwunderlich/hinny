import numpy as np,json,sys,hashlib
from scipy.special import ndtr,ndtri
from scipy.stats import rankdata
from pathlib import Path
C=316;D=200;N=50000
size=np.diff(np.fromfile('offsets.bin','<u4').astype(int))
table=ndtr(np.arange(1025,dtype=np.float32)/128).astype(np.float32)
# cumulative normal table only for root, rank K1 standardized scores directly.
def cdf(z):
 a=np.minimum(np.abs(z)*128,1023.9999)
 i=a.astype(np.int32)
 # upper-tail directly (avoid catastrophic cancellation)
 t=table[i]+(table[i+1]-table[i])*(a-i)
 return np.where(z>=0,t,1-t)
# use separate lower tail table for accuracy at extreme z
tail=ndtr(-np.arange(1025,dtype=np.float32)/128).astype(np.float32)
def cdf(z):
 a=np.minimum(np.abs(z)*128,1023.9999)
 i=a.astype(np.int32);t=tail[i]+(tail[i+1]-tail[i])*(a-i)
 return np.where(z>=0,1-t,t)
def load(split):
 q=np.fromfile(f'q{split}.bin','<f4').reshape(-1,256)[:,:D].copy()
 l=np.linalg.norm(q,axis=1);q/=l[:,None]
 nat=np.fromfile(f'native_{split}.bin','<f4').reshape(len(q),C)/l[:,None]
 apple=np.fromfile(f'apple_{split}.bin','<f4').reshape(len(q),C)
 return q,nat,apple
def rank(p):return (rankdata(p,axis=1)/C).astype(np.float32)
def project(q,K,r):
 s=np.load(f'sketch_{K}.npz')
 w=s['weights'];a=s['axes'][:,-r:] if r else np.empty((C,0,D))
 ev=s['eig'][:,-r:] if r else np.empty((C,0))
 f=s['floor']+s['eig'][:,:8-r].sum(1)/(D-r)
 mu=(q@s['means'].reshape(-1,D).T).reshape(len(q),C,K)
 var=np.broadcast_to(f[None,:],(len(q),C)).copy()
 if r:
  z=(q@a.reshape(-1,D).T).reshape(len(q),C,r);var+=(z*z*ev[None,:,:]).sum(-1)
 avg=(s['sd']**2*w).sum(1)/size
 sd=s['sd'][None,:,:]*np.sqrt(var/avg[None,:])[:,:,None]
 return mu,sd,w
def predict(mu,sd,w,scale,iters):
 sd=np.maximum(sd*scale,.005)
 # analytic root bracket: a single sufficiently large component establishes lower bound.
 zl=np.where(w>30,ndtri(np.maximum(1-30/w,1e-8)),-np.inf)
 lo=(mu+sd*zl).max((1,2))
 hi=(mu+sd*np.float32(ndtri(1-30/N))).max((1,2))
 lo=np.where(np.isfinite(lo),lo,(mu-8*sd).min((1,2)))
 for _ in range(iters):
  mid=(lo+hi)/2
  cnt=(cdf((mu-mid[:,None,None])/sd)*w[None,:,:]).sum((1,2))
  lo=np.where(cnt>30,mid,lo);hi=np.where(cnt>30,hi,mid)
 t=(lo+hi)/2;z=(mu-t[:,None,None])/sd
 p=z[:,:,0] if mu.shape[-1]==1 else (cdf(z)*w[None,:,:]).sum(-1)/size
 return p
def curve(p,count):
 order=np.argsort(-p,axis=1,kind='stable')
 hits=np.take_along_axis(count,order,axis=1).cumsum(1)/30
 rows=size[order].cumsum(1)/N
 result=[]
 for cap in [.30,.55,.65]:
  b=(rows<=cap).sum(1)
  result.append(float(np.where(b>0,hits[np.arange(len(b)),np.maximum(0,b-1)],0).mean()))
 return result
def run_dev():
 q,nat,apple=load('val');count=np.load('dev_truth.npz')['count']*size
 rn=rank(nat);rows=[]; cache={}
 for K in [1,4,8]:
  for r in [0,2,4,8]:
   mu,sd,w=project(q,K,r)
   # zero scale not tested; width fixed from previous dev, additional 1.0.
   for scale in [.65,1.0]:
    for steps in [0,4,8]:
     p=rank(predict(mu,sd,w,scale,steps))
     for blend in [.75,1.0]:
      a=blend*p+(1-blend)*rn
      c=curve(a,count);name=f'k{K}r{r}s{scale}i{steps}b{blend}'
      spec=dict(name=name,K=K,r=r,scale=scale,steps=steps,blend=blend,curve=c,score=np.mean(c))
      rows.append(spec);cache[name]=a
  print('screened',K,flush=True)
 rows.sort(key=lambda a:a['score'],reverse=True)
 # separate complexity classes. Select by dev coverage, not fresh.
 selected=[]
 for k,rmax in [(1,0),(1,2),(1,8),(4,2),(4,8),(8,8)]:
  selected.append(next(a for a in rows if a['K']==k and a['r']<=rmax))
 names=['native','apple']+[a['name'] for a in selected]
 np.stack([nat,apple]+[cache[a['name']] for a in selected]).astype('<f4').tofile('priorities_val.bin')
 Path('screen.json').write_text(json.dumps(dict(names=names,selected=selected,rows=rows),indent=2))
 Path('budgets_val.txt').write_text('96 112 128 144 160 176 192 208 224 240 260 280 300 316')
 print(json.dumps(selected,indent=2),flush=True)
def fresh():
 f=json.loads(Path('freeze.json').read_text())
 for name,h in f['hashes'].items():assert hashlib.file_digest(open(name,'rb'),'sha256').hexdigest()==h,name
 q,nat,apple=load('new');rn=rank(nat);pred=[nat,apple]
 for a in f['selected']:
  mu,sd,w=project(q,a['K'],a['r'])
  p=rank(predict(mu,sd,w,a['scale'],a['steps']))
  pred.append(a['blend']*p+(1-a['blend'])*rn)
 np.stack(pred).astype('<f4').tofile('priorities_new.bin')
 Path('budgets_new.txt').write_text(' '.join(map(str,f['budgets'])))
if __name__=='__main__':
 if sys.argv[1]=='dev':run_dev()
 else:fresh()
