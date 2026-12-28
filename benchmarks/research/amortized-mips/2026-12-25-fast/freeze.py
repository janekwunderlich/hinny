import numpy as np,json,hashlib
from pathlib import Path
from scipy.special import ndtri,ndtr
s=json.loads(Path('screen.json').read_text())
d=np.genfromtxt('scans_val.csv',delimiter=',',names=True,dtype=np.int64)
assert len(d)==len(s['names'])*14*500,len(d)
selected={}
for target in [.98,.99]:
 out=[]
 for m,name in enumerate(s['names']):
  a=[]
  for b in np.unique(d['budget']):
   rows=d[(d['mode']==m)&(d['budget']==b)]
   assert len(rows)==500
   a.append(dict(name=name,budget=int(b),recall=float(rows['hits'].mean()/30),codes=float(rows['scanned'].mean()/50000)))
  out.append(min([z for z in a if z['recall']>=target],key=lambda z:z['codes']))
 selected[str(target)]=out
budgets=sorted({r['budget'] for rows in selected.values() for r in rows})
Path('timing_budgets.txt').write_text(' '.join(str(z['budget']) for i,z in enumerate(selected['0.99']) if i!=1))
size=np.diff(np.fromfile('offsets.bin','<u4').astype(int))
ndtr(-np.arange(1025,dtype=np.float32)/128).astype('<f4').tofile('tail.bin')
for i,a in enumerate(s['selected']):
 k=a['K'];r=a['r'];m=np.load(f'sketch_{k}.npz')
 w=m['weights'];avg=(m['sd']**2*w).sum(1)/size
 f=m['floor']+m['eig'][:,:8-r].sum(1)/(200-r)
 zl=np.where(w>30,ndtri(np.maximum(1-30/w,1e-8)),-np.inf)
 axes=m['axes'][:,-r:] if r else np.empty((316,0,200));ev=m['eig'][:,-r:] if r else np.empty((316,0))
 arrays=[[k,r,a['scale'],a['steps'],a['blend'],ndtri(1-30/50000)],m['means'],axes,w,m['sd'],f,ev,avg,zl,1/size]
 np.concatenate([np.asarray(v).ravel() for v in arrays]).astype('<f4').tofile(f'fast_{i}.bin')
files=['x.bin','qnew.bin','qval.bin','new_ids.npy','split.npz','fresh_ids.npy','qfresh.bin','offsets.bin','docs.bin','fast.py','harness.rs','timing_harness.rs','timing_patch.py','apple.py','apple_state.pkl','apple_val.bin','native_val.bin','screen.json','freeze.py','scans_val.csv','timing_budgets.txt','tail.bin','new.py']+[f'sketch_{k}.npz' for k in [1,4,8]]+[f'fast_{i}.bin' for i in range(len(s['selected']))]
hashes={f:hashlib.file_digest(open(f,'rb'),'sha256').hexdigest() for f in files}
Path('freeze.json').write_text(json.dumps(dict(names=s['names'],selected=s['selected'],budgets=budgets,targets=selected,hashes=hashes),indent=2))
print(json.dumps(selected,indent=2))
