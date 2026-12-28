import numpy as np,json
from pathlib import Path
f=json.loads(Path('freeze.json').read_text());d=np.genfromtxt('scans_new.csv',delimiter=',',names=True,dtype=np.int64)
t=np.genfromtxt('timing_new.csv',delimiter=',',names=True,dtype=np.int64)
res={};allr={}
for target,plans in f['targets'].items():
 rows=[]
 for i,p in enumerate(plans):
  a=d[(d['mode']==i)&(d['budget']==p['budget'])];assert len(a)==1000 and np.all(a['q']==np.arange(1000))
  rows.append(dict(name=p['name'],budget=p['budget'],recall=float(a['hits'].mean()/30),codes=float(a['scanned'].mean()/50000),rerank=float(a['reranked'].mean()),tail_lt90=float((a['hits']<27).mean())))
  allr[target,i]=a
 res[target]=rows
# Paired bootstrap relative to native and Apple for all arms.
rng=np.random.default_rng(25);ix=rng.integers(0,1000,(5000,1000))
for i,p in enumerate(res['0.99']):
 a=allr['0.99',i]
 for j,name in [(0,'native'),(1,'apple')]:
  b=allr['0.99',j]
  p[name+'_recall_delta_ci_pp']=list(np.quantile((a['hits']-b['hits'])[ix].mean(1)/30*100,[.025,.975]))
  p[name+'_codes_delta_ci_pp']=list(np.quantile((a['scanned']-b['scanned'])[ix].mean(1)/50000*100,[.025,.975]))
timing=[]
for j,i in enumerate([0,2,3,4,5,6]):
 a=t[t['model']==j];assert len(a)==3000
 a=a[np.lexsort((a['round'],a['q']))]
 rr=allr['0.99',i];assert np.array_equal(a['q'].reshape(1000,3)[:,0],rr['q'])
 for prop in ['hits','scanned','reranked']:assert np.all(a[prop].reshape(1000,3)==a[prop].reshape(1000,3)[:,:1])
 ms=np.median(a['ns'].reshape(1000,3),1)/1000;route=np.median(a['route_ns'].reshape(1000,3),1)/1000
 timing.append(dict(name=f['names'][i],p50_us=float(np.median(ms)),p99_us=float(np.quantile(ms,.99)),route_p50_us=float(np.median(route)),actual_recall=float(a['hits'].mean()/30),actual_codes=float(a['scanned'].mean()/50000),parity_hits=float(np.mean(a['hits'].reshape(1000,3)[:,0]==rr['hits'])),parity_codes=float(np.mean(a['scanned'].reshape(1000,3)[:,0]==rr['scanned'])),parity_rerank=float(np.mean(a['reranked'].reshape(1000,3)[:,0]==rr['reranked'])),paired_p50_ratio=float(np.median(ms/base)) if j else 1.0))
 if j==0:base=ms
res['timing']=timing
Path('results.json').write_text(json.dumps(res,indent=2))
for target in ['0.98','0.99']:
 print(target)
 for a in res[target]:print(a['name'],a['budget'],round(a['recall']*100,4),round(a['codes']*100,4),round(a['rerank'],1),a['tail_lt90'])
print(json.dumps(timing,indent=2))
