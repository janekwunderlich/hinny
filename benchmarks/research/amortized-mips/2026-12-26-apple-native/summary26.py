import numpy as np,json
from pathlib import Path
f=json.loads(Path('freeze.json').read_text());d=np.genfromtxt('scans_today.csv',delimiter=',',names=True,dtype=np.int64)
a=np.fromfile('apple_rust_today.bin','<f4').reshape(-1,316);b=np.fromfile('apple_today.bin','<f4').reshape(a.shape)
parity=dict(mae=float(np.mean(abs(a-b))),max=float(np.max(abs(a-b))),exact_ranks=float(np.mean(np.all(np.argsort(a,axis=1)==np.argsort(b,axis=1),axis=1))),top1=float(np.mean(a.argmax(1)==b.argmax(1))))
assert parity['max']<1e-4
res={'apple_score_parity':parity};allr={}
for target,plans in f['targets'].items():
 rows=[]
 for i,p in enumerate(plans):
  a=d[(d['mode']==i)&(d['budget']==p['budget'])];assert len(a)==1000 and np.all(a['q']==np.arange(1000))
  rows.append(dict(name=p['name'],budget=p['budget'],recall=float(a['hits'].mean()/30),codes=float(a['scanned'].mean()/50000),rerank=float(a['reranked'].mean()),tail_lt90=float((a['hits']<27).mean())))
  allr[target,i]=a
 res[target]=rows
rng=np.random.default_rng(26);ix=rng.integers(0,1000,(5000,1000))
for i,p in enumerate(res['0.99']):
 a=allr['0.99',i]
 for j,name in [(0,'native'),(1,'apple')]:
  b=allr['0.99',j]
  p[name+'_recall_delta_ci_pp']=list(np.quantile((a['hits']-b['hits'])[ix].mean(1)/30*100,[.025,.975]))
  p[name+'_codes_delta_ci_pp']=list(np.quantile((a['scanned']-b['scanned'])[ix].mean(1)/50000*100,[.025,.975]))
for path in ['timing_run1.csv','timing_run2.csv']:
 if not Path(path).exists():continue
 t=np.genfromtxt(path,delimiter=',',names=True,dtype=np.int64);timing=[];raw=[]
 for i in range(8):
  a=t[t['model']==i];assert len(a)==3000;a=a[np.lexsort((a['round'],a['q']))]
  rr=allr['0.99',i];assert np.array_equal(a['q'].reshape(1000,3)[:,0],rr['q'])
  for prop in ['hits','scanned','reranked']:assert np.all(a[prop].reshape(1000,3)==a[prop].reshape(1000,3)[:,:1])
  ms=np.median(a['ns'].reshape(1000,3),1)/1000;route=np.median(a['route_ns'].reshape(1000,3),1)/1000
  raw.append(ms)
  timing.append(dict(name=f['names'][i],p50_us=float(np.median(ms)),p99_us=float(np.quantile(ms,.99)),route_p50_us=float(np.median(route)),actual_recall=float(a['hits'].mean()/30),actual_codes=float(a['scanned'].mean()/50000),parity_hits=float(np.mean(a['hits'].reshape(1000,3)[:,0]==rr['hits'])),parity_codes=float(np.mean(a['scanned'].reshape(1000,3)[:,0]==rr['scanned'])),parity_rerank=float(np.mean(a['reranked'].reshape(1000,3)[:,0]==rr['reranked']))))
 for i,p in enumerate(timing):
  for j,n in [(0,'native'),(1,'apple')]:
   ratio=raw[i]/raw[j]
   p[n+'_median_pair_ratio']=float(np.median(ratio))
   p[n+'_ratio_ci']=list(np.quantile(np.median(ratio[ix],1),[.025,.975]))
 res[path]=timing
Path('results.json').write_text(json.dumps(res,indent=2))
print('apple scores',parity)
for target in ['0.98','0.99']:
 print(target)
 for a in res[target]:print(a['name'],a['budget'],round(a['recall']*100,4),round(a['codes']*100,4),round(a['rerank'],1),a['tail_lt90'])
for k in ['timing_run1.csv','timing_run2.csv']:
 if k in res:
  print(k)
  for a in res[k]:print(a['name'],round(a['p50_us'],2),round(a['p99_us'],2),round(a['route_p50_us'],2),round(a['actual_recall']*100,4),round(a['actual_codes']*100,4),a['parity_hits'],a['parity_codes'],round(a['apple_median_pair_ratio'],4))
