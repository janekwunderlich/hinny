import numpy as np
def augment(names,pred):
 names=list(names); out=list(pred)
 def rank(a):
  # percentiles, high = better. Ranges otherwise incomparable.
  return np.argsort(np.argsort(a,axis=1,kind='stable'),axis=1,kind='stable').astype(np.float32)/(a.shape[1]-1)
 native=rank(pred[names.index('native')])
 for source in ['hinge_pred_0.64','max_common','hard_density']:
  rr=rank(pred[names.index(source)])
  for w in [.25,.5,.75]:
   names.append(f'mix_{source}_{w}');out.append((1-w)*native+w*rr)
 return names,np.stack(out).astype(np.float32)
if __name__=='__main__':
 names=np.load('dev_names.npy'); C=len(np.fromfile('offsets.bin','<u4'))-1
 p=np.fromfile('priorities_val.bin',np.float32).reshape(len(names),500,C)
 n,p=augment(names,p);np.save('dev_names.npy',n);p.tofile('priorities_val.bin')
