import numpy as np,json,hashlib
from pathlib import Path
from scipy.special import ndtri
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
Path('timing_budgets.txt').write_text(' '.join(str(z['budget']) for z in selected['0.99']))
size=np.diff(np.fromfile('offsets.bin','<u4').astype(int))
for i,a in enumerate(s['selected']):
 k=a['K'];r=a['r'];full=a['full'];m=np.load(f'shared_{k}.npz')
 w=m['weights'];avg=(m['sd']**2*w).sum(1)/size
 A=m['projected'][:,:r,:r]
 floor=np.maximum((m['trace']-np.trace(A,axis1=1,axis2=2))/(200-r),1e-12)
 if full:
  ij=np.triu_indices(r);mat=A[:,ij[0],ij[1]].copy();mat[:,ij[0]!=ij[1]]*=2
 else:mat=np.diagonal(A,axis1=1,axis2=2)
 zl=np.where(w>30,ndtri(np.maximum(1-30/w,1e-8)),-np.inf)
 arrays=[[k,r,int(full),a['scale'],a['steps'],a['blend'],ndtri(1-30/50000)],m['means'],m['basis'][:,:r].T,w,m['sd'],floor,mat,avg,zl,1/size]
 np.concatenate([np.asarray(v).ravel() for v in arrays]).astype('<f4').tofile(f'packed_{i}.bin')
files=['x.bin','qtoday.bin','qval.bin','today_ids.npy','split.npz','fresh_ids.npy','new_ids.npy','offsets.bin','docs.bin','fast.py','shared.py','harness.rs','timed26.rs','patch26.py','export_apple.py','apple_state.pkl','apple_val.bin','apple_native.bin','native_val.bin','screen.json','freeze26.py','scans_val.csv','timing_budgets.txt','tail.bin','fresh26.py','fast_0.bin','fast_4.bin']+[f'sketch_{k}.npz' for k in [1,4,8]]+[f'shared_{k}.npz' for k in [1,4,8]]+[f'packed_{i}.bin' for i in range(len(s['selected']))]
hashes={f:hashlib.file_digest(open(f,'rb'),'sha256').hexdigest() for f in files}
Path('freeze.json').write_text(json.dumps(dict(names=s['names'],selected=s['selected'],budgets=budgets,targets=selected,hashes=hashes),indent=2))
print(json.dumps(selected,indent=2))
