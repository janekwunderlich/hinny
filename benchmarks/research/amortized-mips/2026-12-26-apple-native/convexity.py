import numpy as np,json
from pathlib import Path
a=np.fromfile('apple_native.bin','<f4').astype('f8');at=0
def take(n):
 global at
 z=a[at:at+n];at+=n;return z
n,out,dim=take(3).astype(int)
w0=take(out*dim).reshape(out,dim);b0=take(out)
layers=[]
for _ in range(n):
 o,i=take(2).astype(int)
 w=take(o*i).reshape(o,i);x=take(o*dim).reshape(o,dim);b=take(o);layers.append((w,x,b))
assert at==len(a)
def act(x):return .1*x+.9*np.logaddexp(0,50*x)/50
def base(x):
 z=act(x@w0.T+b0)
 for i,(w,y,b) in enumerate(layers):
  z=z@w.T+b+x@y.T
  if i+1<n:z=act(z)
 return z
def hom(x):
 norm=np.linalg.norm(x,axis=1,keepdims=True)
 return norm*base(x/norm)
q=np.fromfile('qval.bin','<f4').reshape(-1,256)[:,:200].astype('f8');q/=np.linalg.norm(q,axis=1,keepdims=True)
ref=np.fromfile('apple_val.bin','<f4').reshape(-1,316)
e=np.max(abs(hom(q)-ref));assert e<1e-4
g=np.random.default_rng(20261226);i=g.integers(len(q),size=2500);j=g.integers(len(q),size=2500)
# avoid exact antipodal/identical, random pairs only from dev; not fresh model selection.
x=q[i];y=q[j];mid=(x+y)/2
def audit(fn,label):
 d=fn(mid)-(fn(x)+fn(y))/2
 ii,cl=np.unravel_index(d.argmax(),d.shape);result=dict(name=label,max_gap=float(d[ii,cl]),positive_gt_1e4=int((d>1e-4).sum()),pairs_with_violation=int((d.max(1)>1e-4).sum()),total=int(d.size),source_i=int(i[ii]),source_j=int(j[ii]),cluster=int(cl),left=float(fn(mid[ii:ii+1])[0,cl]),right=float((fn(x[ii:ii+1])[0,cl]+fn(y[ii:ii+1])[0,cl])/2))
 return result
r=[audit(base,'raw'),audit(hom,'homogenized')]
print('f64 max score diff vs JAX',e);print(json.dumps(r,indent=2));Path('convexity.json').write_text(json.dumps(r,indent=2))
