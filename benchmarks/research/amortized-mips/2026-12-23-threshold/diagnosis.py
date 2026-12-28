import numpy as np
from pathlib import Path
x=np.fromfile('x.bin',np.float32).reshape(-1,256)[:,:200].astype(np.float16).astype(np.float32)
docs=np.fromfile('docs.bin','<u4'); offsets=np.fromfile('offsets.bin','<u4').astype(int);size=np.diff(offsets);x=x[docs]
data=np.load('dev_truth.npz'); theta=data['theta'];pred=data['threshold'];counts=data['count']*size
q=np.fromfile('qval.bin',np.float32).reshape(-1,256)[:,:200]; q/=np.linalg.norm(q,axis=1,keepdims=True)
strata={}; coverage={}; counts_err=[]
for tname,t in [('oracle',theta),('pred',pred)]:
 for h in [0,.08,.16,.32,.64]:
  allcounts=[]
  for i in range(0,len(q),25):
   z=q[i:i+25]@x.T
   u=t[i:i+25,None]
   if not h: v=(z>u).astype(np.float32)
   else: v=np.clip((z-u+h)/(2*h),0,1)
   c=np.add.reduceat(v,offsets[:-1],axis=1)
   allcounts.append(c)
  a=np.concatenate(allcounts)
  # Mean count per list, approximate ranking target not exact knapsack.
  o=np.argsort(-a/size,axis=1)
  s=np.take_along_axis(counts,o,axis=1).cumsum(1)/30
  w=size[o].cumsum(1)/50000
  # Row cap exact prefix; compare actual prefix fraction; not scanner.
  out={}
  for frac in [.1,.3,.55]:
   b=np.sum(w<=frac,axis=1)
   v=np.where(b>0,s[np.arange(len(b)),np.maximum(0,b-1)],0)
   out[str(frac)]=float(v.mean())
  print(tname,h,'mean predicted total count',a.sum(1).mean(),'mean abs total err',abs(a.sum(1)-30).mean(),'candidate recall',out)
