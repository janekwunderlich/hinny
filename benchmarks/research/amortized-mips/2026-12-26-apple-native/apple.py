import sys,os,pickle,numpy as np
from pathlib import Path
import jax,jax.numpy as jnp,optax
from flax import nnx
import types
package=types.ModuleType("amips");package.__path__=[str(Path("../ml-amips/src/amips").resolve())];sys.modules["amips"]=package
from amips import models,config
mode=sys.argv[1]
C=len(np.fromfile('offsets.bin','<u4'))-1
cfg=config.Config()
cfg.model.depth=4; cfg.model.parameters_fraction=.05;cfg.model.supportnet_homogenize=True
model=models.create_model(cfg,num_keys=50000,dim=200,num_cls=C,rngs=nnx.Rngs(707))
print('Apple local params',models.count_params(model),flush=True)
if mode=='fit':
 dat=np.load('apple_fit.npz')
 q=jnp.asarray(dat['q']); y=jnp.asarray(dat['mx'])
 optimizer=nnx.Optimizer(model,optax.adam(.001),wrt=nnx.Param)
 @nnx.jit
 def step(m,opt,q,y):
  def loss(m): return jnp.mean((m(q)-y)**2)
  v,g=nnx.value_and_grad(loss)(m)
  opt.update(m,g)
  return v
 gen=np.random.default_rng(707)
 for i in range(1,1501):
  idx=gen.integers(len(q),size=64)
  val=step(model,optimizer,q[idx],y[idx])
  if i in (1,500,1000,1500):print(i,float(val),flush=True)
 # state structure can be restored from a freshly constructed identical model.
 state=nnx.state(model)
 with open('apple_state.pkl','wb') as f: pickle.dump(jax.tree.map(np.asarray,state),f)
elif mode in ('test','fresh','new','replay'):
 with open('apple_state.pkl','rb') as f: state=pickle.load(f)
 nnx.update(model,state)
else: raise ValueError(mode)
split='val' if mode in ('fit','replay') else mode
q=np.fromfile(f'q{split}.bin',np.float32).reshape(-1,256)[:,:200]
q=q/np.linalg.norm(q,axis=1,keepdims=True)
pred=np.asarray(model(jnp.asarray(q)),dtype=np.float32)
if mode=='replay':
 old=np.fromfile('apple_val.bin',np.float32).reshape(pred.shape)
 print('replay Apple max abs difference',float(np.max(abs(old-pred))))
 assert np.max(abs(old-pred)) < 2e-5
else:pred.tofile(f'apple_{split}.bin')
print('pred shape',pred.shape,flush=True)
