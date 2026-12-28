import json,numpy as np
from pathlib import Path
f=json.loads(Path('freeze.json').read_text()); d=np.genfromtxt('scans_fresh.csv',delimiter=',',names=True,dtype=np.int64)
assert len(d)==len(f['names'])*len(f['budgets'])*1000
rng=np.random.default_rng(20261224)
result={}
for target,plans in f['selected'].items():
 print('target',target)
 h=[];c=[];out=[]
 for m,(p,name) in enumerate(zip(plans,f['names'])):
  sel=d[(d['mode']==m)&(d['budget']==p['budget'])]
  assert np.array_equal(sel['q'],np.arange(1000))
  hits=sel['hits']/30;code=sel['scanned']/50000
  h.append(hits);c.append(code)
  r=dict(name=name,budget=p['budget'],recall=float(hits.mean()),codes=float(code.mean()),p05=float(np.quantile(hits,.05)),worst=float(hits.min()),dev=p)
  out.append(r);print(name,p['budget'],'recall',r['recall'],'codes',r['codes'],'p05',r['p05'],'worst',r['worst'])
 for m in range(2,len(h)):
  dif=h[m]-h[1];cdif=c[m]-c[1];idx=rng.integers(0,1000,size=(3000,1000))
  print('paired',f['names'][m],'minus Apple recall',dif.mean(),np.quantile(dif[idx].mean(1),[.025,.975]),'codes',cdif.mean(),np.quantile(cdif[idx].mean(1),[.025,.975]))
 result[target]=out
Path('results.json').write_text(json.dumps(result,indent=2))
