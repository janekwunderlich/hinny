exec(open('apple27.py').read().split("if sys.argv[1]=='fit':")[0])
import time
m=init()
with open('apple_grad.pkl','rb') as f:nnx.update(m,pickle.load(f))
v=np.load('val.npz');x=np.fromfile('x.bin','f4').reshape(-1,256).astype('f2').astype('f4')[np.fromfile('docs.bin','u4')]
rng=np.random.default_rng(17); B=4
q=jnp.asarray(v['q'][:B]);t=jnp.asarray(x[v['ix'][:B]])
sign=jnp.asarray(rng.choice(np.array([-1,1],'f4'),size=q.shape)/16)
@nnx.jit
def exact(m,q,t):
 def loss(m):
  jac=jax.vmap(jax.jacfwd(lambda z:m(z)))(q)
  return jnp.mean((jac-t)**2)
 return nnx.value_and_grad(loss)(m)
@nnx.jit
def stochastic(m,q,t,v):
 def loss(m):
  _,jv=jax.jvp(lambda z:m(z),(q,),(v,))
  tv=jnp.einsum('bcd,bd->bc',t,v)
  return jnp.mean((jv-tv)**2)
 return nnx.value_and_grad(loss)(m)
def sync(v):return jax.block_until_ready(v)
for name,fn,args in [('exact',exact,(m,q,t)),('jvp',stochastic,(m,q,t,sign))]:
 start=time.perf_counter();result=sync(fn(*args));print(name,'compile+first',time.perf_counter()-start,'loss',float(result[0]),flush=True)
 times=[]
 for i in range(8):
  start=time.perf_counter();sync(fn(*args));times.append(time.perf_counter()-start)
 print(name,'median ms',np.median(times)*1e3,'all',[round(z*1e3,3) for z in times],flush=True)
