from pathlib import Path
s=Path('harness.rs').read_text()
p=s.index('fn main() {',s.index('thread_local!'))
custom=r'''
thread_local! { static BLEND: std::cell::Cell<f32> = std::cell::Cell::new(1.0); }
struct FastSketch { k:usize,r:usize,scale:f32,steps:usize,blend:f32,means:Vec<f32>,axes:Vec<f32>,w:Vec<f32>,sd:Vec<f32>,floor:Vec<f32>,eig:Vec<f32>,avg:Vec<f32>,zl:Vec<f32>,zh:f32,inv_n:Vec<f32> }
#[inline] fn cdf(z:f32,table:&[f32])->f32 {
 let a=(z.abs()*128.).min(1023.9999); let i=a as usize;
 let v=table[i]+(table[i+1]-table[i])*(a-i as f32);
 if z>=0. {1.-v} else {v}
}
impl FastSketch {
 fn new(path:&std::path::Path,c:usize)->Self{
  let a=floats(path);let mut at=0;let mut take=|n:usize|{let v=a[at..at+n].to_vec();at+=n;v};
  let h=take(6);let k=h[0] as usize;let r=h[1] as usize;let scale=h[2];let steps=h[3] as usize;let blend=h[4];let zh=h[5];
  let means=take(c*k*200);let axes=take(c*r*200);let w=take(c*k);let sd=take(c*k);let floor=take(c);let eig=take(c*r);let avg=take(c);let zl=take(c*k);let inv_n=take(c);assert_eq!(at,a.len());
  Self{k,r,scale,steps,blend,means,axes,w,sd,floor,eig,avg,zl,zh,inv_n}
 }
 fn predict(&self,raw:&[f32],table:&[f32])->Vec<f32>{
  let norm=vector::dot(raw,raw).sqrt();let q:Vec<f32>=raw[..200].iter().map(|x|x/norm).collect();
  let k=self.k;let r=self.r;let c=self.avg.len();
  let mu:Vec<f32>=self.means.chunks_exact(200).map(|x|vector::dot(&q,x)).collect();
  let mut sd=Vec::with_capacity(c*k);let mut inv=Vec::with_capacity(c*k);
  for i in 0..c {
   let mut var=self.floor[i];
   for j in 0..r {let a=(i*r+j)*200;let z=vector::dot(&q,&self.axes[a..a+200]);var+=z*z*self.eig[i*r+j];}
   let f=(var/self.avg[i]).sqrt()*self.scale;
   for j in 0..k {let s=(self.sd[i*k+j]*f).max(0.005);sd.push(s);inv.push(s.recip());}
  }
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::NEG_INFINITY);
  for j in 0..mu.len(){lo=lo.max(mu[j]+sd[j]*self.zl[j]);hi=hi.max(mu[j]+sd[j]*self.zh);}
  if !lo.is_finite() {lo=(0..mu.len()).map(|j|mu[j]-8.*sd[j]).fold(f32::INFINITY,f32::min);}
  for _ in 0..self.steps {
   let t=(lo+hi)*0.5;let mut cnt=0.;
   for j in 0..mu.len(){cnt+=self.w[j]*cdf((mu[j]-t)*inv[j],table);}
   if cnt>30. {lo=t;} else {hi=t;}
  }
  let t=(lo+hi)*0.5;
  let scores:Vec<f32>=if k==1 {(0..c).map(|i|(mu[i]-t)*inv[i]).collect()} else {(0..c).map(|i| (0..k).map(|j|{let a=i*k+j;self.w[a]*cdf((mu[a]-t)*inv[a],table)}).sum::<f32>()*self.inv_n[i]).collect()};
  let mut ix:Vec<usize>=(0..c).collect();ix.sort_by(|&i,&j|scores[i].total_cmp(&scores[j]).then(i.cmp(&j)));
  let mut rank=vec![0.;c];let mut start=0;while start<c {let mut end=start+1;while end<c && scores[ix[end]]==scores[ix[start]] {end+=1;}
   let val=(start+1+end) as f32*0.5/c as f32;for &i in &ix[start..end]{rank[i]=val;}start=end;}
  rank
 }
}
fn timed(data:&Data,layout:&Layout,dir:&std::path::Path,split:&str){
 let qn=data.queries.len();let c=layout.longest.len();let table=floats(&dir.join("tail.bin"));
 let budgets:Vec<usize>=std::fs::read_to_string(dir.join("timing_budgets.txt")).unwrap().split_whitespace().map(|v|v.parse().unwrap()).collect();
 let sketches:Vec<_>=(0..budgets.len()-1).map(|i|FastSketch::new(&dir.join(format!("fast_{i}.bin")),c)).collect();
 let mut w=std::io::BufWriter::new(std::fs::File::create(dir.join(format!("timing_{split}.csv"))).unwrap());use std::io::Write as _;
 writeln!(w,"model,round,q,ns,route_ns,scanned,reranked,hits").unwrap();
 for round in 0..4{
  let lim=if round==0 {100.min(qn)} else {qn};for qi in 0..lim{
   for m in 0..budgets.len(){
    let a=(m+round+qi)%budgets.len();let q=&data.queries[qi];let start=Instant::now();let qr=data.rotation.apply(q);
    let pred=if a==0{None}else{Some(sketches[a-1].predict(q,&table))};
    BLEND.with(|v|v.set(if a==0{1.}else{sketches[a-1].blend}));
    PRIORITY.with(|v|*v.borrow_mut()=pred);
    let route_ns=start.elapsed().as_nanos();let mut top=Nearest::new(K);layout.search(q,&qr,budgets[a],LIBRARY,&mut top,None);
    let ns=start.elapsed().as_nanos();let scanned=top.estimated;let reranked=top.reranked;
    let hits=top.into_sorted().iter().filter(|(_,d)|data.truth[qi].contains(&(*d as u32))).count();
    if round>0{writeln!(w,"{a},{round},{qi},{ns},{route_ns},{scanned},{reranked},{hits}").unwrap();}
   }
  }
 }
}
'''
s=s[:p]+custom+s[p:]
s=s.replace('if mode=="export" {return;}','if mode=="export" {return;}\n    if mode=="timing" {timed(&data,&layout,dir,split);return;}')
s=s.replace('for (value, c) in &mut order { *value = -priority[*c]; }','''let blend=BLEND.with(|v|v.get());
            if blend<1.0 {
                order.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                let mut start=0;while start<lists {let mut end=start+1;while end<lists && order[end].0==order[start].0 {end+=1;}
                    let r=(start+1+end) as f32*0.5/lists as f32;for (value,c) in &mut order[start..end] {*value=-(blend*priority[*c]+(1.-blend)*r);}start=end;}
            } else {for (value, c) in &mut order { *value = -priority[*c]; }}''')
Path('timing_harness.rs').write_text(s)
