import numpy as np,json,hashlib
from pathlib import Path
plan=json.loads(Path('screen.json').read_text())
d=np.genfromtxt('scans_val.csv',delimiter=',',names=True,dtype=np.int64)
assert len(d)==6*19*500, len(d)
selected={}
for target in [.98,.99]:
 out=[]
 for m,name in enumerate(plan['names']):
  a=[]
  for b in np.unique(d['budget']):
   rows=d[(d['mode']==m)&(d['budget']==b)]
   assert len(rows)==500
   a.append(dict(budget=int(b),recall=float(rows['hits'].mean()/30),codes=float(rows['scanned'].mean()/50000)))
  opts=[r for r in a if r['recall']>=target]; assert opts
  out.append(min(opts,key=lambda z:z['codes']))
 selected[str(target)]=out
budgets=sorted({r['budget'] for rows in selected.values() for r in rows})
hashes={}
for f in ['x.bin','qfresh.bin','qdev.bin','qval.bin','fresh_ids.npy','split.npz','docs.bin','offsets.bin','sketch.py','harness.rs','apple.py','apple_state.pkl','threshold_model.npz','screen.json','freeze.py','scans_val.csv','native_val.bin','apple_val.bin']+[f'sketch_{k}.npz' for k in [1,4,8,16]]:
 hashes[f]=hashlib.file_digest(open(f,'rb'),'sha256').hexdigest()
Path('freeze.json').write_text(json.dumps(dict(best=plan['best'],names=plan['names'],budgets=budgets,selected=selected,hashes=hashes),indent=2))
print(json.dumps(selected,indent=2))
