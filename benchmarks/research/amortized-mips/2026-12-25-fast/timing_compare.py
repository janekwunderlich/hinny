import numpy as np,json
from pathlib import Path
out=[]
for f in ['timing_run1.csv','timing_run2.csv']:
 d=np.genfromtxt(f,delimiter=',',names=True,dtype=np.int64)
 runs=[]
 for i in range(6):
  a=d[d['model']==i];a=a[np.lexsort((a['round'],a['q']))];runs.append(np.median(a['ns'].reshape(1000,3),1)/1000)
 a,b=runs[:2];ratio=b/a;idx=np.random.default_rng(25).integers(0,1000,(5000,1000))
 out.append(dict(run=f,native_p50=np.median(a),compact_p50=np.median(b),native_p99=np.quantile(a,.99),compact_p99=np.quantile(b,.99),median_pair_ratio=np.median(ratio),ratio_ci=list(np.quantile(np.median(ratio[idx],1),[.025,.975])),faster_query_fraction=np.mean(b<a)))
print(json.dumps(out,indent=2));Path('timing_compare.json').write_text(json.dumps(out,indent=2))
