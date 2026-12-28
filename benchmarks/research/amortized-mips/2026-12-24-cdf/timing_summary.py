import numpy as np,json
from pathlib import Path
d=np.genfromtxt('timing_fresh.csv',delimiter=',',names=True,dtype=np.int64); assert len(d)==9000
f=np.genfromtxt('scans_fresh.csv',delimiter=',',names=True,dtype=np.int64)
result=[]
for a,name,mode,b in [(0,'native',0,192),(1,'sketch8',4,160),(2,'sketch16',5,144)]:
 p=d[d['model']==a]
 a0=np.stack([p[p['round']==r]['ns'] for r in (1,2,3)]);rt=np.stack([p[p['round']==r]['route_ns'] for r in (1,2,3)])
 q=np.median(a0,axis=0)/1e3;route=np.median(rt,axis=0)/1e3
 b0=p[p['round']==1];prev=f[(f['mode']==mode)&(f['budget']==b)]
 assert np.array_equal(b0['q'],np.arange(1000));assert np.array_equal(prev['q'],np.arange(1000))
 out=dict(name=name,latency_us=np.quantile(q,[.5,.99]).tolist(),route_us=np.quantile(route,[.5,.99]).tolist(),recall=float(b0['hits'].mean()/30),codes=float(b0['scanned'].mean()/50000),all_rank_exact=float(np.mean(b0['rank_mismatches']==0)),rank_entries_mismatched=int(b0['rank_mismatches'].sum()),native_scan_parity={k:float(np.mean(b0[k]==prev[k])) for k in ['scanned','reranked','hits']})
 result.append(out)
 print(out)
Path('timing_summary.json').write_text(json.dumps(result,indent=2))
