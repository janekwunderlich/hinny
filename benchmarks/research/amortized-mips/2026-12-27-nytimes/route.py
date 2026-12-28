import numpy as np,json,hashlib,sys
from scipy.special import ndtri,ndtr
from scipy.stats import rankdata
from pathlib import Path
N,D=50000,256
size=np.diff(np.fromfile('offsets.bin','u4').astype(int));C=len(size)
table=ndtr(-np.arange(1025,dtype='f4')/128).astype('f4')
def cdf(z):
 a=np.minimum(np.abs(z)*128,1023.9999); i=a.astype('i4'); t=table[i]+(table[i+1]-table[i])*(a-i)
 return np.where(z>=0,1-t,t)
def rank(p):return (rankdata(p,axis=1)/C).astype('f4')
def load(split):
 q=np.fromfile(f'q{split}.bin','f4').reshape(-1,D);q/=np.linalg.norm(q,axis=1,keepdims=True)
 a=[np.fromfile(f'native_{split}.bin','f4').reshape(len(q),C)]+[np.fromfile(f'apple_{n}_{split}.bin','f4').reshape(len(q),C) for n in ['score','grad']]
 return q,a
def model(q,K,scale,steps,blend,nat):
 s=np.load(f'sketch_{K}.npz');w=s['w']; sd=np.maximum(s['sd']*scale,.00005)
 mu=(q@s['means'].reshape(-1,D).T).reshape(-1,C,K)
 zl=np.where(w>30,ndtri(np.maximum(1-30/np.maximum(w,1),1e-8)),-np.inf)
 zh=ndtri(1-30/N)
 lo=(mu+sd*zl).max((1,2));hi=(mu+sd*zh).max((1,2))
 lo=np.where(np.isfinite(lo),lo,(mu-8*sd).min((1,2)))
 for _ in range(steps):
  mid=(lo+hi)/2;cnt=(cdf((mu-mid[:,None,None])/sd)*w).sum((1,2))
  lo=np.where(cnt>30,mid,lo);hi=np.where(cnt>30,hi,mid)
 z=(mu-((lo+hi)/2)[:,None,None])/sd
 p=z[:,:,0] if K==1 else (cdf(z)*w).sum(-1)/size
 return blend*rank(p)+(1-blend)*rank(nat)
def wit(q):
 w=np.fromfile('witness.bin','f4').reshape(C*16,D);return (q@w.T).reshape(-1,C,16).max(2)
def curve(p,count):
 order=np.argsort(-p,axis=1,kind='stable')
 hits=np.take_along_axis(count,order,axis=1).cumsum(1)/30
 rows=size[order].cumsum(1)/N
 result=[]
 for cap in [.15,.30,.55]:
  b=(rows<=cap).sum(1)
  result.append(float(np.where(b>0,hits[np.arange(len(b)),np.maximum(0,b-1)],0).mean()))
 return result
def packed(i,a):
 K=a['K'];s=np.load(f'sketch_{K}.npz'); w=s['w'];sd=s['sd'];avg=(sd*sd*w).sum(1)/size
 zl=np.where(w>30,ndtri(np.maximum(1-30/np.maximum(w,1),1e-8)),-np.inf)
 arrays=[[K,0,a['scale'],a['steps'],a['blend'],ndtri(1-30/N)],s['means'],[],w,sd,avg,[],avg,zl,1/size]
 np.concatenate([np.asarray(v).ravel() for v in arrays]).astype('f4').tofile(f'fast_{i}.bin')
if sys.argv[1]=='dev':
 q,a=load('val');count=np.load('val.npz')['count']; chosen=[]; records=[]
 for K in [1,4]:
  rows=[]
  for width in [.5,.65,1.,1.5]:
   for steps in [4,8]:
    for blend in [.5,.75,1.]:
     p=model(q,K,width,steps,blend,a[0]); cr=curve(p,count)
     rows.append((np.mean(cr),dict(K=K,scale=width,steps=steps,blend=blend,curve=cr)))
  # stable deterministic selection
  best=max(rows,key=lambda r:r[0])[1];chosen.append(best);records.extend([z[1] for z in rows])
  a.append(model(q,**{key:best[key] for key in ['K','scale','steps','blend']},nat=a[0]))
  packed(len(chosen)-1,best)
 a.append(wit(q)); names=['native','apple_score','apple_grad','compact','mixture4','witness16']
 np.stack(a).astype('f4').tofile('priorities_val.bin')
 Path('screen.json').write_text(json.dumps(dict(names=names,selected=chosen,all=records),indent=2))
 Path('budgets_val.txt').write_text('8 16 24 32 40 48 64 80 96 112 128 144 160 176 192 224 256 288 316')
 table.tofile('tail.bin'); print('selected',chosen)
elif sys.argv[1]=='freeze':
 screen=json.loads(Path('screen.json').read_text());r=np.genfromtxt('scans_val.csv',delimiter=',',names=True,dtype='i8')
 targets={}
 for target in [.98,.99]:
  selected=[]
  for i,name in enumerate(screen['names']):
   arms=[]
   for b in np.unique(r['budget']):
    z=r[(r['mode']==i)&(r['budget']==b)];assert len(z)==500
    arms.append(dict(name=name,budget=int(b),recall=float(z['hits'].mean()/30),codes=float(z['scanned'].mean()/N)))
   good=[e for e in arms if e['recall']>=target]
   selected.append(min(good,key=lambda e:e['codes']) if good else max(arms,key=lambda e:e['recall']))
  targets[str(target)]=selected
 Path('timing_budgets.txt').write_text(' '.join(str(e['budget']) for e in targets['0.99']))
 files=['x.bin','qfit.bin','qval.bin','qtest.bin','split.npz','offsets.bin','docs.bin','apple_score.pkl','apple_grad.pkl','apple_native_score.bin','apple_native_grad.bin','apple_score_val.bin','apple_grad_val.bin','fast_0.bin','fast_1.bin','witness.bin','tail.bin','screen.json','scans_val.csv','timing_budgets.txt','route.py','harness.rs','apple27.py']
 hashes={k:hashlib.file_digest(open(k,'rb'),'sha256').hexdigest() for k in files}
 Path('frozen.json').write_text(json.dumps(dict(**screen,targets=targets,hashes=hashes),indent=2))
 print(json.dumps(targets,indent=2))
elif sys.argv[1]=='test':
 f=json.loads(Path('frozen.json').read_text())
 for k,h in f['hashes'].items():assert hashlib.file_digest(open(k,'rb'),'sha256').hexdigest()==h,k
 q,a=load('test')
 for best in f['selected']:a.append(model(q,**{key:best[key] for key in ['K','scale','steps','blend']},nat=a[0]))
 a.append(wit(q));np.stack(a).astype('f4').tofile('priorities_test.bin')
 Path('budgets_test.txt').write_text(' '.join(map(str,sorted({e['budget'] for v in f['targets'].values() for e in v}))))
