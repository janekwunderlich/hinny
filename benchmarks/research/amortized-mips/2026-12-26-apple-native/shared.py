import numpy as np,json,sys,hashlib
from pathlib import Path
from scipy.special import ndtri
import fast as f
C=f.C;D=f.D;n=f.N;size=f.size
off=np.fromfile('offsets.bin','<u4').astype(int)
docs=np.fromfile('docs.bin','<u4')
def prep(k):
 s=np.load(f'sketch_{k}.npz');m=s['means']
 x=np.fromfile('x.bin','<f4').reshape(-1,256)[:,:D].astype(np.float16).astype(np.float32)[docs]
 covs=[];scatter=np.zeros((D,D),np.float64);ties=0
 for i in range(C):
  rows=x[off[i]:off[i+1]]
  ix=np.argmin(((rows[:,None,:]-m[i][None,:,:])**2).sum(-1),1)
  res=rows-m[i][ix];ties+=int(np.abs(np.bincount(ix,minlength=k)-s['weights'][i]).sum())
  mat=res.T@res/len(res);covs.append(mat)
  scatter+=mat*len(res)
 cov=np.array(covs)
 ev,U=np.linalg.eigh(scatter);U=U[:,-32:][:,::-1].copy().astype('f4')
 A=U.T[None,:,:]@cov@U[None,:,:];tr=np.trace(cov,axis1=1,axis2=2)
 np.savez(f'shared_{k}.npz',basis=U,projected=A,trace=tr,means=m,weights=s['weights'],sd=s['sd'])
 print('K',k,'assignment count abs deviations',ties,'global trace fraction top32',np.trace(A,axis1=1,axis2=2).dot(size)/tr.dot(size),flush=True)
def project(q,k,r,full):
 s=np.load(f'shared_{k}.npz');w=s['weights'];A=s['projected'][:,:r,:r];U=s['basis'][:,:r]
 z=q@U
 floor=np.maximum((s['trace']-np.trace(A,axis1=1,axis2=2))/(D-r),1e-12)
 if full:
  ij=np.triu_indices(r);v=z[:,ij[0]]*z[:,ij[1]];weights=A[:,ij[0],ij[1]].copy();weights[:,ij[0]!=ij[1]]*=2
  var=v@weights.T
 else:var=(z*z)@np.diagonal(A,axis1=1,axis2=2).T
 var+=np.maximum(1-(z*z).sum(1),0)[:,None]*floor[None,:]
 avg=(s['sd']**2*w).sum(1)/size
 sd=s['sd'][None,:,:]*np.sqrt(np.maximum(var,1e-12)/avg[None,:])[:,:,None]
 mu=(q@s['means'].reshape(-1,D).T).reshape(len(q),C,k)
 return mu,sd,w
def old(q,nat):
 mu,sd,w=f.project(q,1,0)
 a=.75*f.rank(f.predict(mu,sd,w,1.0,4))+.25*f.rank(nat)
 mu,sd,w=f.project(q,8,8)
 b=f.rank(f.predict(mu,sd,w,.65,4))
 return a,b
def dev():
 q,nat,apple=f.load('val');count=np.load('dev_truth.npz')['count']*size;rn=f.rank(nat)
 base=old(q,nat);rows=[];cache={}
 for k in [1,4,8]:
  prep(k)
  for r in [4,8,16,32]:
   for full in [False,True]:
    mu,sd,w=project(q,k,r,full)
    for scale in [.65,1.]:
     for steps in [4,8]:
      p=f.rank(f.predict(mu,sd,w,scale,steps))
      for blend in [.75,1.]:
       a=blend*p+(1-blend)*rn;cv=f.curve(a,count)
       name=f'k{k}r{r}full{int(full)}s{scale}i{steps}b{blend}'
       spec=dict(name=name,K=k,r=r,full=full,scale=scale,steps=steps,blend=blend,curve=cv,score=np.mean(cv))
       rows.append(spec);cache[name]=a
  print('done',k,flush=True)
 rows.sort(key=lambda a:a['score'],reverse=True)
 # fixed distinct complexity classes, one best each
 sel=[next(a for a in rows if a['K']==k and a['full']==full and a['r']<=rmax) for k,full,rmax in [(1,False,32),(4,False,32),(4,True,16),(8,True,16)]]
 names=['native','apple','compact_old','k8_old']+[a['name'] for a in sel]
 np.stack([nat,apple,*base]+[cache[a['name']] for a in sel]).astype('<f4').tofile('priorities_val.bin')
 Path('screen.json').write_text(json.dumps(dict(names=names,selected=sel,rows=rows),indent=2))
 Path('budgets_val.txt').write_text('96 112 128 144 160 176 192 208 224 240 260 280 300 316')
 print(json.dumps(sel,indent=2),flush=True)
def predict():
 z=json.loads(Path('freeze.json').read_text())
 for name,h in z['hashes'].items():assert hashlib.file_digest(open(name,'rb'),'sha256').hexdigest()==h,name
 q,nat,apple=f.load('today');rn=f.rank(nat);pred=[nat,apple,*old(q,nat)]
 for a in z['selected']:
  mu,sd,w=project(q,a['K'],a['r'],a['full'])
  p=f.rank(f.predict(mu,sd,w,a['scale'],a['steps']));pred.append(a['blend']*p+(1-a['blend'])*rn)
 np.stack(pred).astype('<f4').tofile('priorities_today.bin')
 Path('budgets_today.txt').write_text(' '.join(map(str,z['budgets'])))
if __name__=='__main__':
 if sys.argv[1]=='dev':dev()
 else:predict()
