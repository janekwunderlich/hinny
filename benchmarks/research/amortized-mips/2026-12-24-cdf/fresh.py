import numpy as np,gzip,hashlib
from pathlib import Path
old=np.load('split.npz')
rng=np.random.default_rng(20261224)
ids=rng.choice(np.setdiff1d(np.arange(300000,400000),old['queries']),1000,replace=False)
pos={int(v):i for i,v in enumerate(ids)}
out=np.zeros((len(ids),256),np.float32)
with gzip.open('glove.gz','rt') as f:
 assert len(next(f).split())==2
 for i,s in enumerate(f):
  if i in pos:
   out[pos[i],:200]=np.fromstring(s.split(' ',1)[1],sep=' ',dtype=np.float32)
assert np.all(np.linalg.norm(out,axis=1)>0)
orig=Path(str(__import__('pathlib').Path(__import__('os').environ.get('HINNY_RESEARCH_ARCHIVE', str(__import__('pathlib').Path(__file__).resolve().parent.parent))) / '2026-12-23-threshold'))
prev=[np.fromfile(orig/f,np.float32).reshape(-1,256) for f in ('x.bin','qdev.bin','qtest.bin')]
assert len({r.tobytes() for a in [*prev,out] for r in a})==sum(len(a) for a in prev)+len(out)
np.save('fresh_ids.npy',ids);out.tofile('qfresh.bin')
print('verified 1000 new query IDs and byte-distinct from previous corpus/queries')
