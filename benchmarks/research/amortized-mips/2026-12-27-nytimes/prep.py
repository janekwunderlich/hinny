import h5py,numpy as np,hashlib
rng=np.random.default_rng(20261227)
def norm(a):
 a=np.asarray(a,np.float32); n=np.linalg.norm(a,axis=1); assert np.all(n>0); return a/n[:,None]
with h5py.File('../nytimes.h5','r') as f:
 print('source',[(k,v.shape,v.dtype) for k,v in f.items()],dict(f.attrs),flush=True)
 k=f['train'][:]; q=f['test'][:]
 ids=[]; rows=[]; seen=set()
 for i in rng.permutation(len(k)):
  if not np.isfinite(k[i]).all() or np.linalg.norm(k[i])==0: continue
  x=norm(k[i:i+1])[0]; b=x.astype('f2').tobytes()
  if b not in seen:
   ids.append(i); rows.append(x); seen.add(b)
  if len(ids)==50000:break
 qids=[]; qrows=[]
 for i in rng.permutation(len(q)):
  if not np.isfinite(q[i]).all() or np.linalg.norm(q[i])==0: continue
  x=norm(q[i:i+1])[0]; b=x.astype('f2').tobytes()
  if b not in seen:
   qids.append(i); qrows.append(x); seen.add(b)
  if len(qids)==5000:break
 assert len(qids)==5000
 x=np.array(rows,np.float32); q=np.array(qrows,np.float32)
 x.tofile('x.bin'); q[:3500].tofile('qfit.bin'); q[3500:4000].tofile('qval.bin'); q[4000:].tofile('qtest.bin')
 np.savez('split.npz',keys=ids,queries=qids)
 print('norm quantiles stored keys',np.quantile(np.linalg.norm(x.astype('f2').astype('f4'),axis=1),[0,.5,1]))
 print('dataset SHA256',hashlib.file_digest(open('../nytimes.h5','rb'),'sha256').hexdigest())
