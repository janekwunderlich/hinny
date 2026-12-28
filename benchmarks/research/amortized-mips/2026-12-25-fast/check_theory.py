import numpy as np
from scipy.special import ndtr,ndtri
from scipy.optimize import brentq
from fast import cdf
g=np.random.default_rng(20261225);count=0;stable=0;worst=0
for _ in range(5000):
 n=g.integers(2,40);w=g.integers(1,500,n);W=w.sum();k=g.uniform(.0001,.9999)*W;m=g.normal(size=n)*3;s=np.exp(g.uniform(-3,2,n))
 globalq=m+s*ndtri(1-k/W);q1=m+s*ndtri(np.maximum(1-k/w,1e-15));q1[w<=k]=-np.inf
 lo=max(globalq.min(),q1.max());hi=globalq.max()
 T=lambda t:(w*ndtr((m-t)/s)).sum()-k
 assert T(lo)>=-1e-9 and T(hi)<=1e-9
 t=brentq(T,lo-1e-10,hi+1e-10)
 assert lo-1e-9<=t<=hi+1e-9
 pairs=(m[:,None]-lo)/s[:,None]-(m[None,:]-lo)/s[None,:]
 p2=(m[:,None]-hi)/s[:,None]-(m[None,:]-hi)/s[None,:]
 pt=(m[:,None]-t)/s[:,None]-(m[None,:]-t)/s[None,:]
 cert=(pairs>1e-10)&(p2>1e-10)
 assert np.all(pt[cert]>0)
 stable+=cert.sum();count+=n*(n-1)//2
 z=g.uniform(-10,10,1000).astype('f4');worst=max(worst,np.max(abs(cdf(z)-ndtr(z.astype('f8')))))
print(f'5000 brackets; {stable} certified pair orders out of {count}; max CDF absolute error on 5M sampled f32 z {worst:.9g}')
