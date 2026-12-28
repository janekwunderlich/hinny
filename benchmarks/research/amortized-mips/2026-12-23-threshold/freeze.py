import numpy as np,json,hashlib
from pathlib import Path
names=list(np.load('dev_names.npy'))+['apple']
data=np.genfromtxt('scans_val.csv',delimiter=',',names=True,dtype=np.int64)
N=50000; K=30
by={}
for i,n in enumerate(names):
 rows=data[data['mode']==i]
 by[n]=[]
 for b in sorted(set(rows['budget'])):
  a=rows[rows['budget']==b]
  assert len(a)==500
  by[n].append(dict(b=int(b),r=float(a['hits'].mean()/K),s=float(a['scanned'].mean()/N)))
def choose(n,target):
 a=[z for z in by[n] if z['r']>=target]
 return min(a,key=lambda z:z['s']) if a else max(by[n],key=lambda z:z['r'])
best=min([n for n in names if n.startswith('hinge_pred')],key=lambda n:choose(n,.98)['s'] if choose(n,.98)['r']>=.98 else np.inf)
mix=[]
for src in ['hinge_pred_0.64','max_common','hard_density']:
 mix.append(min([n for n in names if n.startswith('mix_'+src+'_')],key=lambda n:choose(n,.98)['s'] if choose(n,.98)['r']>=.98 else np.inf))
sel=['native','max_common','hard_density','soft_pred',best,*mix,'apple']
targets=[.9,.98,.99]
selection={n:{str(t):choose(n,t) for t in targets} for n in sel}
for n in names:
 print(n, [(t,choose(n,t)) for t in targets],flush=True)
# Freeze before first scoring test. No test threshold/labels involved.
files=['fit.py','apple.py','augment.py','freeze.py','prep.py','make_harness.py','split.npz','th_scale.npy','threshold_model.npz','max.npz','hard.npz','soft.npz','hinge.npz','apple_state.pkl','offsets.bin','docs.bin','dev_names.npy','scans_val.csv','x.bin']
h={f:hashlib.file_digest(open(f,'rb'),'sha256').hexdigest() for f in files}
out=dict(test_names=sel,test_budgets=sorted(set(z['b'] for d in selection.values() for z in d.values())),selection=selection,hashes=h)
Path('frozen.json').write_text(json.dumps(out,indent=2))
Path('dev_curves.json').write_text(json.dumps(by,indent=2))
print('frozen',sel,out['test_budgets'],flush=True)
