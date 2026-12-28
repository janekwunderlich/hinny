import json,numpy as np
from pathlib import Path
f=json.loads(Path('frozen.json').read_text()); names=f['names']
r=np.genfromtxt('scans_test.csv',delimiter=',',names=True,dtype='i8')
out={}
for target,arms in f['targets'].items():
 d={}
 for i,a in enumerate(arms):
  z=r[(r['mode']==i)&(r['budget']==a['budget'])]; assert len(z)==1000
  d[a['name']]=dict(budget=a['budget'],recall=z['hits'].mean()/30,codes=z['scanned'].mean()/50000,rerank=z['reranked'].mean()/50000,below90=np.mean(z['hits']<27),all30=np.mean(z['hits']==30))
 print('heldout',target,json.dumps(d,indent=2));out[target]=d
for n in ['score','grad']:
 a=np.fromfile(f'apple_{n}_test.bin','f4').reshape(1000,-1)
 b=np.fromfile(f'apple_rust_{n}_test.bin','f4').reshape(a.shape)
 print('Apple port',n,'max score error',np.max(np.abs(a-b)),'top1',np.mean(a.argmax(1)==b.argmax(1)),'full rank agreement',np.mean(np.all(a.argsort(1)==b.argsort(1),axis=1)))
 assert np.max(np.abs(a-b))<2e-5
 if Path('timing_run1.csv').exists():
  z=np.genfromtxt('timing_run1.csv',delimiter=',',names=True,dtype='i8');k=1 if n=='score' else 2
  pre=r[(r['mode']==k)&(r['budget']==f['targets']['0.99'][k]['budget'])]
  for rnd in [1,2,3]:
   cur=z[(z['model']==k)&(z['round']==rnd)]
   print(n,'actual parity',rnd,{c:int(np.count_nonzero(cur[c]!=pre[c])) for c in ['hits','scanned','reranked']})
rng=np.random.default_rng(221)
arms=f['targets']['0.99'];arr=[]
for i,a in enumerate(arms):
 z=r[(r['mode']==i)&(r['budget']==a['budget'])];arr.append(z)
ix=rng.integers(1000,size=(2000,1000))
for i in range(1,len(arr)):
 d=(arr[i]['hits']-arr[0]['hits'])/30;dc=(arr[i]['scanned']-arr[0]['scanned'])/50000
 print(names[i],'vs native paired recall delta/95%',float(d.mean()),np.quantile(d[ix].mean(1),[.025,.975]),'code delta/95%',float(dc.mean()),np.quantile(dc[ix].mean(1),[.025,.975]))
for p in sorted(Path('.').glob('timing_run*.csv')):
 z=np.genfromtxt(p,delimiter=',',names=True,dtype='i8');t={}
 for i,name in enumerate(names):
  a=z[z['model']==i];assert len(a)==3000
  q=a['ns'].reshape(3,-1); route=a['route_ns'].reshape(3,-1)
  med=np.median(q,axis=0)/1000
  t[name]=dict(p50=float(np.median(med)),p99=float(np.quantile(med,.99)),route_p50=float(np.median(np.median(route,axis=0))/1000),recall=a['hits'].mean()/30,codes=a['scanned'].mean()/50000)
  pre=arr[i]
  print(p.name,name,'output different per query', {c:int(np.count_nonzero(a[a['round']==1][c]!=pre[c])) for c in ['hits','scanned','reranked']})
 out[p.name]=t; print(p.name,json.dumps(t,indent=2))
Path('results.json').write_text(json.dumps(out,indent=2))
