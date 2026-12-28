import numpy as np,types,sys,pickle
from pathlib import Path
import jax,jax.numpy as jnp
from flax import nnx
package=types.ModuleType("amips");package.__path__=[str(Path("../ml-amips/src/amips").resolve())];sys.modules["amips"]=package
from amips import models,config
cfg=config.Config();cfg.model.depth=4;cfg.model.parameters_fraction=.05;cfg.model.supportnet_homogenize=True
model=models.create_model(cfg,num_keys=50000,dim=200,num_cls=316,rngs=nnx.Rngs(707))
with open('apple_state.pkl','rb') as f: nnx.update(model,pickle.load(f))
assert models.count_params(model)==568284
net=model.model
assert net.pos_def_potentials is None
wx0=np.asarray(net.wx0.kernel[...],dtype='f4').T; b0=np.asarray(net.wx0.bias[...],dtype='f4')
a=[np.array([len(net.wz_layers),*wx0.shape],dtype='f4'),wx0,b0]
for wx,wz in zip(net.wx_layers,net.wz_layers,strict=True):
 assert wx is not None and wx.bias is None
 W=np.asarray(wz._get_positive_kernel(),dtype='f4').T
 X=np.asarray(wx.kernel[...],dtype='f4').T
 B=np.asarray(wz.bias[...],dtype='f4')
 assert W.shape[0]==X.shape[0]==len(B)
 a += [np.array([*W.shape],dtype='f4'),W,X,B]
 print('layer',W.shape,X.shape,B.shape,'min wz',W.min())
np.concatenate([x.ravel() for x in a]).astype('<f4').tofile('apple_native.bin')
for split in sys.argv[1:] or ['val']:
 q=np.fromfile(f'q{split}.bin','<f4').reshape(-1,256)[:,:200];q=q/np.linalg.norm(q,axis=1,keepdims=True)
 pred=np.asarray(model(jnp.asarray(q)),dtype=np.float32)
 if split=='val':
  old=np.fromfile('apple_val.bin','<f4').reshape(pred.shape)
  e=np.max(np.abs(old-pred));print('val replay max abs',e);assert e<2e-5
 else:pred.astype('<f4').tofile(f'apple_{split}.bin')
print('params',models.count_params(model),'bytes',Path('apple_native.bin').stat().st_size)
