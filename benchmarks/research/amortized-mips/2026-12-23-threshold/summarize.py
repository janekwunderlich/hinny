import numpy as np,json
from pathlib import Path
f=json.loads(Path('frozen.json').read_text())
d=np.genfromtxt('scans_test.csv',delimiter=',',names=True,dtype=np.int64)
assert len(d)==len(f['test_names'])*len(f['test_budgets'])*1000
N=50000;K=30
def rows(n,b):
 a=d[(d['mode']==f['test_names'].index(n))&(d['budget']==b)]
 assert len(a)==1000 and np.array_equal(a['q'],np.arange(1000))
 return a
def result(a): return {'recall':float(a['hits'].mean()/K),'scan':float(a['scanned'].mean()/N),'rerank':float(a['reranked'].mean()/N),'min_recall':float(a['hits'].min()/K),'p05_recall':float(np.quantile(a['hits']/K,.05))}
for t in [.9,.98,.99]:
 print('\nTarget',t)
 for n in f['test_names']:
  b=f['selection'][n][str(t)]['b'];print(n,b,result(rows(n,b)))
# paired-query bootstrap on native vs blend at same selected dev 98 target; Apple vs native at dev-target 98.
rng=np.random.default_rng(20261223)
def compare(a,b,t=.98):
 aa=rows(a,f['selection'][a][str(t)]['b'])
 bb=rows(b,f['selection'][b][str(t)]['b'])
 delta=(aa['hits']-bb['hits'])/K
 diffscan=(aa['scanned']-bb['scanned'])/N
 samples=rng.integers(0,len(delta),size=(10000,len(delta)))
 y=delta[samples].mean(axis=1)
 s=diffscan[samples].mean(axis=1)
 return {'pair':[a,b],'target':t,'diff_recall_pp':float(delta.mean()*100),'ci95_pp':(np.quantile(y,[.025,.975])*100).tolist(),'diff_scan_pp':float(diffscan.mean()*100),'scan_ci95_pp':(np.quantile(s,[.025,.975])*100).tolist()}
pairs=[compare('apple','native'),compare('hinge_pred_0.64','hard_density'),compare('mix_hinge_pred_0.64_0.25','native'),compare('mix_hinge_pred_0.64_0.25','mix_max_common_0.25'),compare('apple','mix_hinge_pred_0.64_0.25')]
print('\nPairs',json.dumps(pairs,indent=2));Path('paired.json').write_text(json.dumps(pairs,indent=2))
