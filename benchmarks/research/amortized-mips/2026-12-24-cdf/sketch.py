import os,sys,numpy as np,json,time,hashlib
from scipy.special import ndtr,log_ndtr
from scipy.stats import rankdata
from sklearn.cluster import KMeans
from pathlib import Path
D=Path('.'); C=316; n=50000; dim=200; N=1000
off=np.fromfile('offsets.bin','<u4').astype(int); size=np.diff(off); assert len(size)==C
docs=np.fromfile('docs.bin','<u4')
x=np.fromfile('x.bin',np.float32).reshape(-1,256)[:,:dim].astype(np.float16).astype(np.float32)[docs]
def load(split):
 q=np.fromfile(f'q{split}.bin',np.float32).reshape(-1,256)[:,:dim].copy()
 norm=np.linalg.norm(q,axis=1); q/=norm[:,None]
 native=np.fromfile(f'native_{split}.bin',np.float32).reshape(len(q),C)/norm[:,None]; return q,native
def threshold(q,native):
 w=np.load('threshold_model.npz')
 F=np.c_[q,np.sort(native,axis=1)[:,[-1,-2,-4,-8,-16,-32,-64]],native.mean(axis=1),native.std(axis=1)]
 return ((F-w['mean'])/w['std'])@w['coef']+w['intercept']
def prep(K):
 means=[]; weights=[]; sds=[]; residuals=[]; floor=[]; axes=[]; eig=[]
 for j in range(C):
  rows=x[off[j]:off[j+1]]
  if K==1:
   c=rows.mean(0,keepdims=True); a=np.zeros(len(rows),int)
  else:
   model=KMeans(n_clusters=K,n_init=1,random_state=20261224+j,max_iter=30).fit(rows)
   a=model.labels_;c=model.cluster_centers_
  r=rows-c[a]; w=np.bincount(a,minlength=K)
  assert np.all(w>0)
  sd=np.sqrt(np.bincount(a,weights=np.sum(r*r,axis=1),minlength=K)/w/dim)
  cov=r.T@r/len(r); ev,V=np.linalg.eigh(cov)
  L=8; f=max((np.trace(cov)-ev[-L:].sum())/(dim-L),1e-12)
  means.append(c);weights.append(w);sds.append(np.maximum(sd,0.005));floor.append(f);axes.append(V[:,-L:].T);eig.append(np.maximum(ev[-L:]-f,0))
 np.savez(f'sketch_{K}.npz',means=np.array(means,dtype=np.float32),weights=np.array(weights,dtype=np.float32),sd=np.array(sds,dtype=np.float32),floor=np.array(floor,dtype=np.float32),axes=np.array(axes,dtype=np.float32),eig=np.array(eig,dtype=np.float32))
def predict_base(q,native,K,anis,scale,theta_mode):
 s=np.load(f'sketch_{K}.npz'); NQ=len(q)
 mu=(q@s['means'].reshape(-1,dim).T).reshape(NQ,C,K)
 sd=np.broadcast_to(s['sd'][None,:,:],mu.shape).copy()
 if anis:
  z=(q@s['axes'].reshape(-1,dim).T).reshape(NQ,C,8)
  v=s['floor'][None,:]+(z*z*s['eig'][None,:,:]).sum(-1)
  avg=(s['sd']**2*s['weights']).sum(-1)/size
  sd*=np.sqrt(v/np.maximum(avg[None,:],1e-12))[:,:,None]
 sd=np.maximum(sd*scale,0.005)
 w=s['weights'][None,:,:]/size[None,:,None]
 if theta_mode=='fixed':
  tau=threshold(q,native)
 else:
  lo=(mu-8*sd).min((1,2));hi=(mu+8*sd).max((1,2))
  for _ in range(18):
   mid=(lo+hi)/2; total=(ndtr((mu-mid[:,None,None])/sd)*s['weights'][None,:,:]).sum((1,2))
   lo=np.where(total>30,mid,lo);hi=np.where(total>30,hi,mid)
  tau=(lo+hi)/2
 # log domain avoids zero/underflow ties for high tail threshold.
 from scipy.special import logsumexp
 return logsumexp(log_ndtr((mu-tau[:,None,None])/sd)+np.log(w),axis=2).astype(np.float32),tau
def rank(a):return rankdata(a,axis=1)/C
def hitcurve(scores,count):
 ordered=np.argsort(-scores,axis=1,kind='stable'); hits=np.take_along_axis(count,ordered,axis=1).cumsum(1)/30
 rows=size[ordered].cumsum(1)/n; result=[]
 for f in [.10,.30,.55,.65]:
  b=np.sum(rows<=f,axis=1);result.append(float(np.where(b>0,hits[np.arange(len(b)),np.maximum(0,b-1)],0).mean()))
 return result
def eval_dev():
 q,native=load('val');truth=np.load('dev_truth.npz');count=truth['count']*size
 apple=np.fromfile('apple_val.bin',np.float32).reshape(len(q),C)
 rows=[]; allpred={}
 for name,p in [('native',native),('apple',apple)]:
  rows.append({'name':name,'curve':hitcurve(p,count)});allpred[name]=p
 for K in [1,4,8,16]:
  prep(K)
  for anis in [False,True]:
   for sd in [.65,1.,1.5]:
    for th in ['fixed','self']:
     pred,t=predict_base(q,native,K,anis,sd,th);rk=rank(pred); rn=rank(native)
     for w in [.25,.5,.75,1.]:
      name=f'k{K}_a{int(anis)}_s{sd}_t{th}_w{w}'
      p=w*rk+(1-w)*rn
      a=hitcurve(p,count)
      rows.append(dict(name=name,curve=a,K=K,anis=anis,scale=sd,theta=th,blend=w,threshold_rmse=float(np.sqrt(np.mean((t-truth['theta'])**2)))))
      allpred[name]=p.astype(np.float32)
  print('finished K',K,flush=True)
 rows.sort(key=lambda x:np.mean(x['curve'][1:]),reverse=True)
 # Screening on dev only: choose best each K (under same row cap); plus native Apple. Native scan calibrates budgets.
 best=[next(x for x in rows if x.get('K')==k) for k in [1,4,8,16]]
 names=['native','apple']+[x['name'] for x in best]
 np.stack([allpred[i] for i in names]).astype(np.float32).tofile('priorities_val.bin')
 Path('budgets_val.txt').write_text('8 16 24 32 48 64 96 128 144 160 176 192 208 224 240 260 280 300 316')
 Path('screen.json').write_text(json.dumps({'best':best,'names':names,'rows':rows},indent=2))
 print(json.dumps({'best':best,'base':[r for r in rows if r['name'] in ('native','apple')]},indent=2),flush=True)
def eval_fresh():
 frozen=json.loads(Path('freeze.json').read_text())
 for f,h in frozen['hashes'].items():assert hashlib.file_digest(open(f,'rb'),'sha256').hexdigest()==h,f
 q,native=load('fresh');apple=np.fromfile('apple_fresh.bin',np.float32).reshape(len(q),C)
 pred=[native,apple]
 for spec in frozen['best']:
  p,_=predict_base(q,native,spec['K'],spec['anis'],spec['scale'],spec['theta'])
  w=spec['blend'];p=w*rank(p)+(1-w)*rank(native);pred.append(p)
 np.stack(pred).astype(np.float32).tofile('priorities_fresh.bin')
 Path('budgets_fresh.txt').write_text(' '.join(map(str,frozen['budgets'])))
if __name__=='__main__':
 if sys.argv[1]=='dev':eval_dev()
 else:eval_fresh()
