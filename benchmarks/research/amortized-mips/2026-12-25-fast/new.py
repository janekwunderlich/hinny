import numpy as np,gzip
from pathlib import Path
o=np.load('split.npz');prev=np.load('fresh_ids.npy')
ids=np.random.default_rng(20261225).choice(np.setdiff1d(np.arange(300000,400000),np.r_[o['queries'],prev]),1000,replace=False)
pos={int(v):i for i,v in enumerate(ids)};out=np.zeros((1000,256),np.float32)
with gzip.open('glove.gz','rt') as f:
 assert len(next(f).split())==2
 for i,s in enumerate(f):
  if i in pos:out[pos[i],:200]=np.fromstring(s.split(' ',1)[1],sep=' ',dtype=np.float32)
assert np.all(np.linalg.norm(out,axis=1)>0)
p=Path(str(__import__('pathlib').Path(__import__('os').environ.get('HINNY_RESEARCH_ARCHIVE', str(__import__('pathlib').Path(__file__).resolve().parent.parent))) / '2026-12-23-threshold'))
old=[np.fromfile(p/f,np.float32).reshape(-1,256) for f in ('x.bin','qdev.bin','qtest.bin')]+[np.fromfile('qfresh.bin',np.float32).reshape(-1,256)]
assert len({r.tobytes() for a in [*old,out] for r in a})==sum(len(a) for a in old)+len(out)
np.save('new_ids.npy',ids);out.tofile('qnew.bin');print('1000 distinct IDs and byte distinct')
