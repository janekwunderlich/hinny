# Load the same model definitions without executing train/heldout path.
exec(open('apple27.py').read().split("if sys.argv[1]=='fit':")[0])
val=np.load('val.npz')
qs=val['q'];ix=val['ix']; y=val['mx']; x=np.fromfile('x.bin','f4').reshape(-1,256).astype('f2').astype('f4')[np.fromfile('docs.bin','u4')]
rng=np.random.default_rng(20261227)
sel=rng.choice(len(qs),16,replace=False)
q=qs[sel]
for name in ['score','grad']:
 m=init()
 with open(f'apple_{name}.pkl','rb') as f:nnx.update(m,pickle.load(f))
 p=np.fromfile(f'apple_{name}_val.bin','f4').reshape(y.shape)
 print(name,'dev score MSE',np.mean((p-y)**2),'top1 list match',np.mean(p.argmax(1)==y.argmax(1)),flush=True)
 jac=jax.jit(jax.vmap(jax.jacfwd(lambda a:m(a))))
 J=np.asarray(jac(jnp.asarray(q))); T=x[ix[sel]]; E=J-T
 exact=np.mean(E*E)
 # Rademacher projection estimator, per-query fixed analytic covariance.
 # All 16 validation queries, 64 independent direction draws each, no tune on this diagnostic.
 A=np.einsum('bci,bcj->bij',E.astype('f8'),E.astype('f8'))/C
 d=256
 true_var=2*((A*A).sum((1,2))-(np.diagonal(A,axis1=1,axis2=2)**2).sum(1))/(d*d)
 vs=rng.choice([-1.,1.],size=(len(sel),512,d))/np.sqrt(d)
 est=np.einsum('bki,bij,bkj->bk',vs,A,vs)
 print(name,'gradient MSE on 16 dev queries',float(exact),'sample estimate',est.mean(),'var predicted',true_var.mean(),'var empirical',est.var(1).mean(),flush=True)
