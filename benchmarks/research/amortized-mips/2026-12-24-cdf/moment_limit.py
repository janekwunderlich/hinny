from fractions import Fraction as F
from functools import reduce
from math import lcm, prod
# Nodes straddling t=0; remaining m distinct fixed nodes to the left.
# Add common endpoints, fixed positive weights scaled to integers: supports equal on every q.
def example(m,e):
 nodes=[F(-i) for i in range(m,0,-1)]+[-e,e]
 w=[1/prod(x-y for y in nodes if y!=x) for x in nodes]
 assert all(sum(v*x**j for v,x in zip(w,nodes))==0 for j in range(m+1))
 pos=sum(v for v in w if v>0)
 P=[max(v,0)/pos for v in w];Q=[max(-v,0)/pos for v in w]
 # Common anchor atoms with total mass e placed at endpoints -m-1,+1.
 nodes=[F(-m-1),*nodes,F(1)]
 P=[e/2,*[(1-e)*p for p in P],e/2]
 Q=[e/2,*[(1-e)*p for p in Q],e/2]
 L=lcm(*[v.denominator for v in P+Q]);p=[int(v*L) for v in P];q=[int(v*L) for v in Q]
 assert sum(p)==sum(q)==L
 assert all(sum(a*x**j for a,x in zip(p,nodes))==sum(b*x**j for b,x in zip(q,nodes)) for j in range(m+1))
 assert p[0]>0 and q[0]>0 and p[-1]>0 and q[-1]>0
 a=sum(v for v,x in zip(p,nodes) if x>0);b=sum(v for v,x in zip(q,nodes) if x>0)
 return L,F(abs(a-b),L),F(a,L),F(b,L)
for m in range(1,13):
 for e in [F(1,10),F(1,100),F(1,1000),F(1,10000)]:
  L,gap,a,b=example(m,e)
  print(m,e,'rows',L,'gap',float(gap),'tail',float(a),float(b))
  if e==F(1,10000) and m<=8:assert gap>F(99,100)
for m in range(1,13):
 e=F(1,10**(m+6)); L,gap,a,b=example(m,e);assert gap>F(999,1000)
 print('adaptive',m,e,'rows',L,'gap',float(gap))
