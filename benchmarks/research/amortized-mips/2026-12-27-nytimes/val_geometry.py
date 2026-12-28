import numpy as np
from scipy.stats import spearmanr
from pathlib import Path
D=256; N=50000
o=np.fromfile('offsets.bin','u4').astype(int); s=np.diff(o); C=len(s)
f=np.load('fit.npz');v=np.load('val.npz')
ix=f['ix']; q=v['q']; x=np.fromfile('x.bin','f4').reshape(-1,D).astype('f2').astype('f4')[np.fromfile('docs.bin','u4')]
w=np.fromfile('witness.bin','f4').reshape(C,16,D)
matches=[]
for i in range(C):
 a=v['ix'][:,i]-o[i]; freq=np.bincount(ix[:,i]-o[i],minlength=s[i]); pick=np.argsort(-freq,kind='stable')[:16]
 matches.append(np.isin(a,pick).mean())
print('list winner coverage by fitted witnesses',np.mean(matches),'median unique fit winner fraction',np.median([len(set(ix[:,i]))/s[i] for i in range(C)]))
print('top30 hit lists quantile',np.quantile((v['count']>0).sum(1),[0,.1,.5,.9,1]))
count=v['count'];p=np.fromfile('priorities_val.bin','f4').reshape(-1,len(q),C)
pred=[*p,v['mx'],count,count/s]
for name,z in zip(['native','apple-score','apple-grad','compact','mixture4','witness16','exact max','oracle count','oracle density'],pred):
 order=np.argsort(-z,axis=1,kind='stable')
 hits=np.take_along_axis(count,order,axis=1).cumsum(1)/30
 rows=s[order].cumsum(1)/N
 c=[]
 for cap in [.15,.3,.55]:
  b=(rows<=cap).sum(1)
  c.append(np.where(b>0,hits[np.arange(len(b)),np.maximum(0,b-1)],0).mean())
 req=(hits<.99).sum(1)
 # All 30 needed for per-query 99%: not the same target as mean recall.
 print(name,'coverage at caps',np.round(c,5),'mean per-query all-30 row cost',rows[np.arange(len(q)),req].mean(),'top1 max list match',np.mean(z.argmax(1)==v['mx'].argmax(1)))
