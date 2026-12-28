import numpy as np
from scipy.linalg import hadamard
rng=np.random.default_rng(37)
d=16; C=7; E=rng.normal(size=(C,d)); B=E.T@E/C; H=hadamard(d)/np.sqrt(d)
truth=np.sum(E*E)/(C*d); var0=2*((B*B).sum()-(B.diagonal()**2).sum())/d**2
for m in [1,4,8,16]:
 vals=[]
 for i in range(15000):
  V=rng.choice([-1,1],size=(d,1))*H
  ai=np.sum((E@V)**2,axis=0)/C
  assert abs(ai.mean()-truth)<1e-10
  vals.append(ai[rng.choice(d,size=m,replace=False)].mean())
 print(m,'mean',np.mean(vals),'expected',truth,'variance empirical',np.var(vals),'theoretical',var0*(d-m)/(m*(d-1)))
 assert abs(np.mean(vals)-truth)<.03
 if m<d: assert abs(np.var(vals)/(var0*(d-m)/(m*(d-1)))-1)<.06
 else:assert np.var(vals)<1e-25
