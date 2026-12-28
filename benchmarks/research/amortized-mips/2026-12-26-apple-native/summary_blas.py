import json,numpy as np
from pathlib import Path
a=np.fromfile('apple_blas_today.bin','<f4').reshape(-1,316);b=np.fromfile('apple_today.bin','<f4').reshape(a.shape)
p=dict(mae=float(np.mean(abs(a-b))),max=float(np.max(abs(a-b))),exact_rank=float(np.mean(np.all(np.argsort(a,axis=1)==np.argsort(b,axis=1),axis=1))),top1=float(np.mean(a.argmax(1)==b.argmax(1))))
assert p['max']<1e-4
f=json.loads(Path('freeze.json').read_text());d=np.genfromtxt('scans_today.csv',delimiter=',',names=True,dtype=np.int64);t=np.genfromtxt('timing_blas_today.csv',delimiter=',',names=True,dtype=np.int64)
assert len(t)==27000
out=[];raw=[]
for i in range(9):
 a=t[t['model']==i];a=a[np.lexsort((a['round'],a['q']))];assert len(a)==3000
 j=i if i<8 else 1;rr=d[(d['mode']==j)&(d['budget']==f['targets']['0.99'][j]['budget'])]
 for k in ['hits','scanned','reranked']: assert np.all(a[k].reshape(1000,3)==a[k].reshape(1000,3)[:,:1]),(i,k)
 ms=np.median(a['ns'].reshape(1000,3),1)/1000;route=np.median(a['route_ns'].reshape(1000,3),1)/1000;raw.append(ms)
 out.append(dict(name=f['names'][i] if i<8 else 'apple_blas',p50_us=float(np.median(ms)),p99_us=float(np.quantile(ms,.99)),route_p50_us=float(np.median(route)),actual_recall=float(a['hits'].mean()/30),actual_codes=float(a['scanned'].mean()/50000),hit_parity=float(np.mean(a['hits'].reshape(1000,3)[:,0]==rr['hits'])),code_parity=float(np.mean(a['scanned'].reshape(1000,3)[:,0]==rr['scanned']))))
ix=np.random.default_rng(26).integers(0,1000,(5000,1000))
for i,a in enumerate(out):
 for j,name in [(0,'native'),(1,'apple_simd'),(8,'apple_blas')]:
  ratio=raw[i]/raw[j];a[name+'_paired_ratio']=float(np.median(ratio));a[name+'_paired_ratio_CI']=list(np.quantile(np.median(ratio[ix],1),[.025,.975]))
print('BLAS score parity',p)
for a in out: print(a['name'],round(a['p50_us'],3),round(a['p99_us'],3),round(a['route_p50_us'],3),round(a['actual_recall']*100,4),round(a['actual_codes']*100,4),a['hit_parity'],a['code_parity'],round(a['apple_blas_paired_ratio'],4))
Path('blas_results.json').write_text(json.dumps(dict(score_parity=p,rows=out),indent=2))
