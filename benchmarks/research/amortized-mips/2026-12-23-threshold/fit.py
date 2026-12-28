# Native list assignment; half precision stored key labels. CPU single-thread BLAS, separate split.
import numpy as np,json,hashlib,sys
from scipy.special import expit
from pathlib import Path
from sklearn.linear_model import Ridge
from sklearn.preprocessing import StandardScaler
P=Path('.'); mode=sys.argv[1]; NF=1000
rng=np.random.default_rng(20261223)
x=np.fromfile('x.bin',np.float32).reshape(-1,256)[:,:200].astype(np.float16).astype(np.float32)
docs=np.fromfile('docs.bin','<u4'); offsets=np.fromfile('offsets.bin','<u4').astype(int)
size=np.diff(offsets); C=len(size); assert np.all(size>0)
x=x[docs]; ix=offsets[:-1]
def load(split):
 q=np.fromfile(f'q{split}.bin',np.float32).reshape(-1,256)[:,:200]
 norm=np.linalg.norm(q,axis=1); assert np.all(norm>0)
 return q/norm[:,None],np.fromfile(f'native_{split}.bin',np.float32).reshape(len(q),C)/norm[:,None]
def labels(q,expanded=False):
 # Target thresholds from the exact top-30 gap using double-precision scores.
 theta=[]; hard=[]; mx=[]; hinge=[]; soft=[]; threshold=[]
 for start in range(0,len(q),25):
  z=(q[start:start+25].astype(np.float64) @ x.astype(np.float64).T).astype(np.float32)
  top=np.partition(z,-31,axis=1)[:,-31:]; top.sort(axis=1); t=(top[:,0]+top[:,1])/2
  assert np.all(top[:,1]>top[:,0])
  theta.extend(t); hard.extend(np.add.reduceat((z>t[:,None]).astype(np.float32),ix,axis=1)/size)
  mx.extend(np.maximum.reduceat(z,ix,axis=1))
  if expanded:
   # More-than-top-k positives at lower thresholds, and near misses above gap.
   for delta in [-0.65,-0.3,-0.12,0,0.12,0.3,0.65]:
    u=t+delta; d=z-u[:,None]
    hinge.append(np.add.reduceat(np.maximum(d,0),ix,axis=1)/size)
    soft.append(np.add.reduceat(expit(d/0.12),ix,axis=1)/size)
    threshold.append(np.c_[q[start:start+25],u])
 return np.array(theta),np.array(hard,np.float32),np.array(mx,np.float32),([np.concatenate(a).astype(np.float32) for a in (hinge,soft,threshold)] if expanded else None)
def thresh_features(q,native):
 return np.c_[q, np.sort(native,axis=1)[:,[-1,-2,-4,-8,-16,-32,-64]],native.mean(axis=1),native.std(axis=1)]
def fit_mlp(name,Z,Y):
 # Common 201->128->C architecture, Adam with fixed steps and minibatch sequence.
 # Per-objective standard deviation for numerical scaling, not per-list rescaling.
 scale=max(float(Y.std()),1e-8); center=float(Y.mean())
 Y=(Y-center)/scale
 gen=np.random.default_rng(707)
 W1=gen.standard_normal((Z.shape[1],128),dtype=np.float32)*np.sqrt(np.float32(2/Z.shape[1]))
 b1=np.zeros(128,np.float32)
 W2=gen.standard_normal((128,C),dtype=np.float32)*np.sqrt(np.float32(1/128))
 b2=np.zeros(C,np.float32)
 ps=[W1,b1,W2,b2]; ms=[np.zeros_like(p) for p in ps]; vs=[np.zeros_like(p) for p in ps]
 for i in range(1,1501):
  sel=gen.integers(len(Z),size=64)
  A=Z[sel]; U=np.maximum(A@W1+b1,0); E=(U@W2+b2)-Y[sel]
  V=E*np.float32(2/E.size); D=(V@W2.T)*(U>0)
  grads=[A.T@D,D.sum(axis=0),U.T@V,V.sum(axis=0)]
  for p,m,v,g in zip(ps,ms,vs,grads):
   m[:]=.9*m+.1*g;v[:]=.999*v+.001*g*g
   p-=np.float32(.001)*m/(1-.9**i)/(np.sqrt(v/(1-.999**i))+1e-8)
  if i in [1,500,1000,1500]: print(name,i,float(np.mean(E*E)),flush=True)
 np.savez(f'{name}.npz',W1=W1,b1=b1,W2=W2,b2=b2,scale=scale,center=center)
def infer(name,Z):
 w=np.load(f'{name}.npz')
 return ((np.maximum(Z@w['W1']+w['b1'],0)@w['W2']+w['b2'])*w['scale']+w['center']).astype(np.float32)
def setup(q,t,cond=False):
 # unit query scaled by sqrt d for conditioning; threshold standardized from fit only.
 s=np.load('th_scale.npy')
 u=(t-s[0])/s[1] if cond else np.zeros(len(q),dtype=np.float32)
 return np.c_[np.sqrt(np.float32(200))*q,u].astype(np.float32)
def estimate(q,native):
 w=np.load('threshold_model.npz')
 return ((thresh_features(q,native)-w['mean'])/w['std'])@w['coef']+w['intercept']
def prediction(q,native,theta=None):
 est=estimate(q,native)
 predictions=[native,infer('max',setup(q,est)),infer('hard',setup(q,est))]
 names=['native','max_common','hard_density']
 for t,tag in [(est,'pred')]+([] if theta is None else [(theta,'oracle')]):
  predictions.append(infer('soft',setup(q,t,True)));names.append('soft_'+tag)
  for h in [.08,.16,.32,.64]:
   d=(infer('hinge',setup(q,t-h,True))-infer('hinge',setup(q,t+h,True)))/(2*h)
   predictions.append(d);names.append(f'hinge_{tag}_{h}')
 return names,np.stack(predictions).astype(np.float32),est
if mode=='fit':
 q,native=load('dev')
 t,hard,mx,ex=labels(q[:NF],True)
 print('theta fit quantiles',np.quantile(t,[0,.1,.5,.9,1]),'lists',C,'size',np.quantile(size,[0,.5,1]),flush=True)
 np.savez("apple_fit.npz",q=q[:NF],mx=mx)
 assert np.allclose(hard@size,30)
 np.save('th_scale.npy',np.array([t.mean(),t.std()],np.float32))
 h,s,z=ex
 tdev,hd,md,_=labels(q[NF:])
 F=thresh_features(q,native); scaler=StandardScaler().fit(F[:NF]); V=scaler.transform(F)
 scores=[]
 for alpha in [0.1,1,10,100,1000]:
  model=Ridge(alpha=alpha).fit(V[:NF],t)
  err=np.mean((model.predict(V[NF:])-tdev)**2)
  scores.append((err,alpha,model))
 err,alpha,model=min(scores,key=lambda r:r[0])
 np.savez('threshold_model.npz',mean=scaler.mean_,std=scaler.scale_,coef=model.coef_,intercept=model.intercept_)
 print('threshold dev rmse',np.sqrt(err),'alpha',alpha,flush=True)
 fit_mlp('max',setup(q[:NF],t),mx)
 fit_mlp('hard',setup(q[:NF],t),hard)
 fit_mlp('soft',setup(z[:,:200],z[:,200],True),s)
 fit_mlp('hinge',setup(z[:,:200],z[:,200],True),h)
 names,pred,est=prediction(q[NF:],native[NF:],tdev)
 # primary tuning uses dev only (fit never included in native scan calibration).
 np.savez('dev_truth.npz',theta=tdev,count=hd,threshold=est)
 np.save('dev_names.npy',names)
 pred.tofile('priorities_val.bin')
 # val export is exact sub-slice of dev, still separate file.
 qraw=np.fromfile('qdev.bin',np.float32).reshape(-1,256)
 qraw[NF:].tofile('qval.bin')
 Path('budgets_val.txt').write_text('8 16 24 32 48 64 96 128 160 192 240 300 350')
elif mode=='test':
 frozen=json.loads(Path('frozen.json').read_text())
 for f,h in frozen['hashes'].items(): assert hashlib.file_digest(open(f,'rb'),'sha256').hexdigest()==h
 q,native=load('test')
 # Prediction first, no test truth or exact gap accessed. Use only dev-selected models.
 names,pred,est=prediction(q,native)
 from augment import augment
 names,pred=augment(names,pred)
 names.append('apple'); pred=np.concatenate([pred,np.fromfile('apple_test.bin',np.float32).reshape(1,len(q),C)],axis=0)
 sel=[names.index(x) for x in frozen['test_names']]
 pred[sel].tofile('priorities_test.bin')
 Path('budgets_test.txt').write_text(' '.join(map(str,frozen['test_budgets'])))
 np.save('test_threshold_pred.npy',est)
elif mode=='truth-test':
 q,native=load('test')
 t,count,mx,_=labels(q)
 print('test threshold rmse',float(np.sqrt(np.mean((t-np.load('test_threshold_pred.npy'))**2))))
 np.savez('test_truth.npz',theta=t,count=count)
