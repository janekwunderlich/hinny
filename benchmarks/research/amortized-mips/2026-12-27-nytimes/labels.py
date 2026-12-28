import numpy as np
from sklearn.cluster import KMeans
from scipy.special import ndtri,ndtr
from pathlib import Path
from time import perf_counter
x=np.fromfile('x.bin','f4').reshape(-1,256).astype('f2').astype('f4')
docs=np.fromfile('docs.bin','u4');off=np.fromfile('offsets.bin','u4').astype(int)
x=x[docs];sizes=np.diff(off); C=len(sizes)
q=np.fromfile('qfit.bin','f4').reshape(-1,256); q/=np.linalg.norm(q,axis=1,keepdims=True)
print('lists and quantiles',C,np.quantile(sizes,[0,.5,1]),flush=True)
def target(q,mode):
 mx=np.empty((len(q),C),'f4'); ix=np.empty((len(q),C),'i4'); count=np.empty((len(q),C),'i4')
 for i in range(0,len(q),64):
  z=q[i:i+64].astype('f8')@x.astype('f8').T
  top=np.argpartition(z,-30,axis=1)[:,-30:]
  m=np.zeros(z.shape,dtype='i1'); np.put_along_axis(m,top,1,axis=1)
  count[i:i+len(z)]=np.add.reduceat(m,off[:-1],axis=1)
  for c in range(C):
   a=z[:,off[c]:off[c+1]]; ids=a.argmax(1); ix[i:i+len(a),c]=ids+off[c]; mx[i:i+len(a),c]=a[np.arange(len(a)),ids]
 np.savez(mode+'.npz',q=q,mx=mx,ix=ix,count=count)
 return ix
ix=target(q,'fit')
val=np.fromfile('qval.bin','f4').reshape(-1,256);val/=np.linalg.norm(val,axis=1,keepdims=True)
target(val,'val')
# Frequency witnesses: highest fit winner counts, stable key index tie. Duplicate padding if tiny lists.
ws=[]
for c in range(C):
 freq=np.bincount(ix[:,c]-off[c],minlength=sizes[c])
 ids=np.argsort(-freq,kind='stable')[:16]+off[c]
 if len(ids)<16:ids=np.resize(ids,16)
 ws.append(x[ids])
np.array(ws,'f4').tofile('witness.bin')
for K in [1,4]:
 means=np.zeros((C,K,256),'f4'); w=np.zeros((C,K),'f4'); sd=np.zeros((C,K),'f4')
 for c in range(C):
  a=x[off[c]:off[c+1]]; k=min(K,len(a))
  labels=np.zeros(len(a),int) if k==1 else KMeans(n_clusters=k,n_init=3,random_state=707, max_iter=50).fit_predict(a)
  for j in range(k):
   b=a[labels==j]
   if not len(b):continue
   means[c,j]=b.mean(0); w[c,j]=len(b);sd[c,j]=np.sqrt(np.mean((b-means[c,j])**2))
  for j in range(k,K):
   means[c,j]=means[c,0];sd[c,j]=sd[c,0]
 np.savez(f'sketch_{K}.npz',means=means,w=w,sd=sd)
print('labels and sketches done',flush=True)
