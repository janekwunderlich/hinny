from pathlib import Path
s=Path('harness.rs').read_text()
p=s.index('fn main() {',s.index('thread_local!'))
custom=r'''
#[link(name = "m")]
unsafe extern "C" { fn erfc(x: f64) -> f64; }
#[inline] fn surv(z:f32)->f64 { unsafe { 0.5*erfc(-(z as f64)*std::f64::consts::FRAC_1_SQRT_2) } }
struct CdfSketch { k:usize, means:Vec<f32>, weights:Vec<f32>, sd:Vec<f32>, floor:Vec<f32>, axes:Vec<f32>, eig:Vec<f32>, avg:Vec<f32>, n:Vec<f32> }
impl CdfSketch {
 fn new(path:&std::path::Path,k:usize,c:usize)->Self {
  let a=floats(path);
  let mut at=0; let mut take=|n:usize|{let v=a[at..at+n].to_vec();at+=n;v};
  let means=take(c*k*200);let weights=take(c*k);let sd=take(c*k);let floor=take(c);let axes=take(c*8*200);let eig=take(c*8);assert_eq!(at,a.len());
  let n:Vec<f32>=weights.chunks_exact(k).map(|x|x.iter().sum()).collect();
  let avg:Vec<f32>=(0..c).map(|i|(0..k).map(|j|sd[i*k+j].powi(2)*weights[i*k+j]).sum::<f32>()/n[i]).collect();
  Self{k,means,weights,sd,floor,axes,eig,avg,n}
 }
 fn predict(&self,raw:&[f32])->Vec<f32> {
  let l=vector::dot(raw,raw).sqrt();let q:Vec<f32>=raw[..200].iter().map(|x|x/l).collect();
  let k=self.k;let c=self.n.len();
  let mu:Vec<f32>=self.means.chunks_exact(200).map(|x|vector::dot(&q,x)).collect();
  let mut sd=Vec::with_capacity(c*k);
  for i in 0..c {
   let mut var=self.floor[i];
   for j in 0..8 {
    let a=(i*8+j)*200;let z=vector::dot(&q,&self.axes[a..a+200]);var+=z*z*self.eig[i*8+j];
   }
   let factor=(var/self.avg[i].max(1e-12)).sqrt()*0.65;
   for j in 0..k {sd.push((self.sd[i*k+j]*factor).max(0.005));}
  }
  let mut lo=f32::INFINITY;let mut hi=f32::NEG_INFINITY;
  for (&m,&s) in mu.iter().zip(&sd) {lo=lo.min(m-8.*s);hi=hi.max(m+8.*s);}
  for _ in 0..18 {
   let mid=(lo+hi)/2.;
   let sum: f64=(0..mu.len()).map(|j| self.weights[j] as f64*surv((mu[j]-mid)/sd[j])).sum();
   if sum>30. {lo=mid;} else {hi=mid;}
  }
  let tau=(lo+hi)/2.;
  let scores:Vec<f64>=(0..c).map(|i| (0..k).map(|j| {let p=i*k+j;self.weights[p] as f64*surv((mu[p]-tau)/sd[p])}).sum::<f64>()/self.n[i] as f64).collect();
  let mut ix:Vec<usize>=(0..c).collect();ix.sort_by(|&i,&j|scores[i].total_cmp(&scores[j]).then(i.cmp(&j)));
  let mut ranks=vec![0.;c];for (r,&i) in ix.iter().enumerate(){ranks[i]=(r+1) as f32/c as f32;}
  ranks
 }
}
fn timed(data:&Data,layout:&Layout,dir:&std::path::Path,split:&str){
 let qn=data.queries.len();let c=layout.longest.len();
 let s8=CdfSketch::new(&dir.join("sketch_8.bin"),8,c);let s16=CdfSketch::new(&dir.join("sketch_16.bin"),16,c);
 let pre=floats(&dir.join(format!("priorities_{}.bin",split)));
 // Frozen .99 dev budgets, no tuning. Native/8/16 all use same underlying native search.
 let mut w=std::io::BufWriter::new(std::fs::File::create(dir.join(format!("timing_{}.csv",split))).unwrap());use std::io::Write as _;
 writeln!(w,"model,round,q,ns,route_ns,scanned,reranked,hits,rank_mismatches").unwrap();
 // Warm every arm and use interleaved rotating arm order to reduce temporal drift.
 for round in 0..4 {
  let lim=if round==0 {100.min(qn)} else {qn};
  for qi in 0..lim {
   for m in 0..3 {
    let a=(m+round+qi)%3;let budget=[192,160,144][a];let q=&data.queries[qi];
    let start=Instant::now();let qr=data.rotation.apply(q);
    let pred=match a {0=>None,1=>Some(s8.predict(q)),_=>Some(s16.predict(q))};
    PRIORITY.with(|v|*v.borrow_mut()=pred.clone());
    let route_ns=start.elapsed().as_nanos();
    let mut top=Nearest::new(K);layout.search(q,&qr,budget,LIBRARY,&mut top,None);
    let ns=start.elapsed().as_nanos();let scanned=top.estimated;let reranked=top.reranked;
    let hits=top.into_sorted().iter().filter(|(_,d)|data.truth[qi].contains(&(*d as u32))).count();
    let mismatch=pred.as_ref().map(|p|{let mode=[0,4,5][a];let refp=&pre[(mode*qn+qi)*c..(mode*qn+qi+1)*c];p.iter().zip(refp).filter(|(x,y)|(**x-**y).abs()>0.5/c as f32).count()}).unwrap_or(0);
    if round>0 {writeln!(w,"{a},{round},{qi},{ns},{route_ns},{scanned},{reranked},{hits},{mismatch}").unwrap();}
   }
  }
 }
}
'''
s=s[:p]+custom+s[p:]
s=s.replace('if mode=="export" {return;}','if mode=="export" {return;}\n    if mode=="timing" {timed(&data,&layout,dir,split);return;}')
Path('timing_harness.rs').write_text(s)
