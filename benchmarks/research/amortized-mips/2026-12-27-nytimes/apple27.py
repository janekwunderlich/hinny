import sys,types,pickle,os
from pathlib import Path
import numpy as np
import jax,jax.numpy as jnp,optax
from flax import nnx
# Package namespace shim to bypass unrelated optional OTT modules, not replace actual ICNN code.
for name,base in [('amips','../ml-amips/src/amips'),('ott','../ott/src/ott'),('ott.neural','../ott/src/ott/neural'),('ott.neural.networks','../ott/src/ott/neural/networks'),('ott.neural.networks.layers','../ott/src/ott/neural/networks/layers')]:
 p=types.ModuleType(name);p.__path__=[str(Path(base).resolve())];sys.modules[name]=p
from amips import models,config
C=len(np.fromfile('offsets.bin','u4'))-1
cfg=config.Config();cfg.model.depth=4;cfg.model.parameters_fraction=.05;cfg.model.supportnet_homogenize=True
def init():return models.create_model(cfg,num_keys=50000,dim=256,num_cls=C,rngs=nnx.Rngs(707))
def export(m,name):
 net=m.model
 wx=np.asarray(net.wx0.kernel[...],dtype='f4').T;b=np.asarray(net.wx0.bias[...],dtype='f4')
 a=[np.array([len(net.wz_layers),*wx.shape],dtype='f4'),wx,b]
 for wx,wz in zip(net.wx_layers,net.wz_layers,strict=True):
  W=np.asarray(wz._get_positive_kernel(),dtype='f4').T; X=np.asarray(wx.kernel[...],dtype='f4').T; B=np.asarray(wz.bias[...],dtype='f4')
  assert wx.bias is None and W.shape[0]==X.shape[0]==len(B)
  a += [np.array(W.shape,'f4'),W,X,B]
 np.concatenate([x.ravel() for x in a]).astype('f4').tofile(f'apple_native_{name}.bin')
def pred(m,name,split):
 q=np.fromfile(f'q{split}.bin','f4').reshape(-1,256);q=q/np.linalg.norm(q,axis=1,keepdims=True)
 v=np.asarray(m(jnp.asarray(q)),dtype='f4')
 v.tofile(f'apple_{name}_{split}.bin')
def save(m,name):
 with open(f'apple_{name}.pkl','wb') as f:pickle.dump(jax.tree.map(np.asarray,nnx.state(m)),f)
 export(m,name);pred(m,name,'val')
if sys.argv[1]=='fit':
 dat=np.load('fit.npz');q=dat['q'];mx=dat['mx'];idx=dat['ix']
 x=np.fromfile('x.bin','f4').reshape(-1,256).astype('f2').astype('f4')[np.fromfile('docs.bin','u4')]
 for name in ['score','grad']:
  m=init(); ema=models.EMA(m,decay=.97); opt=nnx.Optimizer(m,optax.adam(.001),wrt=nnx.Param)
  print(name,'params',models.count_params(m),jax.__version__,flush=True)
  @nnx.jit
  def score_step(m,opt,q,y):
   def loss(m):return jnp.mean((m(q)-y)**2)
   v,g=nnx.value_and_grad(loss)(m);opt.update(m,g);return v
  @nnx.jit
  def grad_step(m,opt,ema,q,y,v,t):
   def loss(m):
    p,jv=jax.jvp(lambda z:m(z),(q,),(v,))
    ls=jnp.mean((p-y)**2); lg=jnp.mean((jv-t)**2)
    neg=sum(jnp.mean(jnp.square(jnp.minimum(wz.kernel[...],0.))) for wz in m.model.wz_layers)
    return .01*ls+lg+.01*neg,(ls,lg,neg)
   (l,aux),g=nnx.value_and_grad(loss,has_aux=True)(m);opt.update(m,g);ema.update(m);return l,aux
  rng=np.random.default_rng(707); steps=2000 if name=='grad' else 1500
  vrng=np.random.default_rng(710)
  for i in range(1,steps+1):
   a=rng.integers(len(q),size=64)
   if name=='score': l=score_step(m,opt,q[a],mx[a]); aux=()
   else:
    v=vrng.choice(np.array([-1.,1.],dtype='f4'),size=(64,256))/16
    t=np.einsum('bcd,bd->bc',x[idx[a]],v)
    l,aux=grad_step(m,opt,ema,q[a],mx[a],v,t)
   if i in [1,250,500,1000,1500,2000]:print(name,i,float(l),[float(z) for z in aux],flush=True)
  save(m if name=='score' else ema.model,name)
else:
 for name in ['score','grad']:
  m=init()
  with open(f'apple_{name}.pkl','rb') as f:nnx.update(m,pickle.load(f))
  pred(m,name,'test')
