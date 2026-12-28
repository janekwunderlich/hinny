import gzip,numpy as np,hashlib,json
from pathlib import Path
rng=np.random.default_rng(20261223)
# New fixed corpus; separate tail vocabulary for query sampling, not a distribution-independent benchmark.
ids=rng.choice(300000,50000,replace=False)
qids=rng.choice(np.arange(300000,400000),2500,replace=False)
ix=np.r_[ids,qids]; pos={int(i):j for j,i in enumerate(ix)}
arr=np.zeros((len(ix),256),np.float32); filled=set()
with gzip.open('glove.gz','rt',encoding='utf8') as f:
    for i,line in enumerate(f):
        if i==0 and len(line.split())==2: break
    else: raise RuntimeError('header')
    for i,line in enumerate(f):
        if i in pos:
            a=np.fromstring(line.split(' ',1)[1],sep=' ',dtype=np.float32)
            assert a.shape==(200,)
            arr[pos[i],:200]=a; filled.add(i)
assert len(filled)==len(ix)
assert len(set(row.tobytes() for row in arr))==len(ix)
arr[:len(ids)].tofile('x.bin')
arr[len(ids):].tofile('q.bin')
np.savez('split.npz',keys=ids,queries=qids)
# Sequester test bytes from model fit script (test data not scored before freeze).
arr[len(ids):len(ids)+1500].tofile('qdev.bin')
arr[len(ids)+1500:].tofile('qtest.bin')
print('corpus',len(ids),'queries',len(qids),'source hash',hashlib.file_digest(open('glove.gz','rb'),'sha256').hexdigest(),flush=True)
