import numpy as np
from scipy.special import ndtr
rng=np.random.default_rng(26);maxgap=0;maxratio=0
for _ in range(10000):
 d=int(rng.integers(3,16));r=int(rng.integers(1,d));U=np.linalg.qr(rng.normal(size=(d,r)))[0];P=U@U.T;Q=np.eye(d)-P
 X=rng.normal(size=(d,d));S=X@X.T
 A=U.T@S@U;a=np.trace(Q@S)/(d-r);H=U@A@U.T+a*Q
 B=rng.normal(size=(r,r));B=B@B.T;b=float(abs(rng.normal()))
 R=U@B@U.T+b*Q;assert np.linalg.norm(S-H,'fro')<=np.linalg.norm(S-R,'fro')+1e-9
 q=rng.normal(size=d);q/=np.linalg.norm(q);v=q@S@q;vv=q@H@q;z=U.T@q
 assert abs(vv-(z@A@z+a*(1-z@z)))<1e-8
 err=abs(v-vv);assert err<=np.linalg.norm(S-H,'fro')+1e-9
 m,t=rng.normal(size=2);delta=abs(ndtr((m-t)/np.sqrt(v))-ndtr((m-t)/np.sqrt(vv)))
 bnd=abs(np.log(vv/v))/(2*np.sqrt(2*np.pi*np.e))
 assert delta<=bnd+1e-12
 if bnd>1e-10:maxratio=max(maxratio,delta/bnd)
print('10000 PSD projection and model-density bound checks; max actual/bound',maxratio)
