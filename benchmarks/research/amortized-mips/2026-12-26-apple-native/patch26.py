from pathlib import Path
s=Path('timing_harness.rs').read_text()
p=s.index('fn timed(data:')
end=s.index('fn main()',p)
custom=r'''
struct AppleLayer { dim:usize, out:usize, w:Vec<f32>, x:Vec<f32>, bias:Vec<f32> }
struct Apple { wx0:Vec<f32>, b0:Vec<f32>, layers:Vec<AppleLayer> }
#[inline] fn soft_leaky(x:f32)->f32 {
 let u=50.*x;0.1*x+0.9*(u.max(0.)+(-u.abs()).exp().ln_1p())/50.
}
impl Apple {
 fn new(path:&std::path::Path)->Self{
  let a=floats(path);let mut at=0;let mut take=|n:usize|{let v=a[at..at+n].to_vec();at+=n;v};
  let h=take(3);let n=h[0] as usize;let out=h[1] as usize;assert_eq!(h[2] as usize,200);
  let wx0=take(out*200);let b0=take(out);let mut layers=Vec::new();let mut dim=out;
  for _ in 0..n {let h=take(2);let out=h[0] as usize;assert_eq!(dim,h[1] as usize);
   let w=take(out*dim);let x=take(out*200);let bias=take(out);layers.push(AppleLayer{dim,out,w,x,bias});dim=out;}
  assert_eq!(at,a.len());Self{wx0,b0,layers}
 }
 fn predict(&self,raw:&[f32])->Vec<f32>{
  let len=vector::dot(raw,raw).sqrt();let mut q:Vec<f32>=raw[..200].iter().map(|x|x/len).collect();
  let norm=vector::dot(&q,&q).sqrt();for x in &mut q{*x/=norm;}
  let mut z:Vec<f32>=self.wx0.chunks_exact(200).zip(&self.b0).map(|(w,b)|soft_leaky(vector::dot(w,&q)+b)).collect();
  for (i,l) in self.layers.iter().enumerate(){
   let last=i+1==self.layers.len();let mut next=Vec::with_capacity(l.out);
   for j in 0..l.out {let val=(vector::dot(&z,&l.w[j*l.dim..(j+1)*l.dim])+l.bias[j])+vector::dot(&q,&l.x[j*200..(j+1)*200]);
    next.push(if last{norm*val}else{soft_leaky(val)});}
   z=next;
  }
  z
 }
}
struct SharedSketch { k:usize,r:usize,full:bool,scale:f32,steps:usize,blend:f32,means:Vec<f32>,basis:Vec<f32>,w:Vec<f32>,sd:Vec<f32>,floor:Vec<f32>,mat:Vec<f32>,avg:Vec<f32>,zl:Vec<f32>,zh:f32,inv_n:Vec<f32> }
impl SharedSketch{
 fn new(path:&std::path::Path,c:usize)->Self{
  let a=floats(path);let mut at=0;let mut take=|n:usize|{let v=a[at..at+n].to_vec();at+=n;v};
  let h=take(7);let k=h[0] as usize;let r=h[1] as usize;let full=h[2]!=0.;let scale=h[3];let steps=h[4] as usize;let blend=h[5];let zh=h[6];
  let m=if full{r*(r+1)/2}else{r};let means=take(c*k*200);let basis=take(r*200);let w=take(c*k);let sd=take(c*k);let floor=take(c);let mat=take(c*m);let avg=take(c);let zl=take(c*k);let inv_n=take(c);assert_eq!(at,a.len());
  Self{k,r,full,scale,steps,blend,means,basis,w,sd,floor,mat,avg,zl,zh,inv_n}
 }
 fn predict(&self,raw:&[f32],table:&[f32])->Vec<f32>{
  let norm=vector::dot(raw,raw).sqrt();let q:Vec<f32>=raw[..200].iter().map(|x|x/norm).collect();
  let k=self.k;let r=self.r;let c=self.avg.len();let mu:Vec<f32>=self.means.chunks_exact(200).map(|x|vector::dot(&q,x)).collect();
  let z:Vec<f32>=self.basis.chunks_exact(200).map(|x|vector::dot(&q,x)).collect();let left=(1.-vector::dot(&z,&z)).max(0.);
  let v:Vec<f32>=if self.full{(0..r).flat_map(|i| (i..r).map(|j|z[i]*z[j]).collect::<Vec<_>>()).collect()}else{z.iter().map(|z|z*z).collect()};
  let m=v.len();let mut sd=Vec::with_capacity(c*k);let mut inv=Vec::with_capacity(c*k);
  for i in 0..c {
   let var=(vector::dot(&v,&self.mat[i*m..(i+1)*m])+left*self.floor[i]).max(1e-12);
   let f=(var/self.avg[i]).sqrt()*self.scale;
   for j in 0..k {let s=(self.sd[i*k+j]*f).max(0.005);sd.push(s);inv.push(s.recip());}
  }
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::NEG_INFINITY);
  for j in 0..mu.len(){lo=lo.max(mu[j]+sd[j]*self.zl[j]);hi=hi.max(mu[j]+sd[j]*self.zh);}
  if !lo.is_finite() {lo=(0..mu.len()).map(|j|mu[j]-8.*sd[j]).fold(f32::INFINITY,f32::min);}
  for _ in 0..self.steps {
   let t=(lo+hi)*0.5;let mut cnt=0.;for j in 0..mu.len(){cnt+=self.w[j]*cdf((mu[j]-t)*inv[j],table);}if cnt>30. {lo=t;} else {hi=t;}
  }
  let t=(lo+hi)*0.5;
  let scores:Vec<f32>=if k==1 {(0..c).map(|i|(mu[i]-t)*inv[i]).collect()} else {(0..c).map(|i| (0..k).map(|j|{let a=i*k+j;self.w[a]*cdf((mu[a]-t)*inv[a],table)}).sum::<f32>()*self.inv_n[i]).collect()};
  let mut ix:Vec<usize>=(0..c).collect();ix.sort_by(|&i,&j|scores[i].total_cmp(&scores[j]).then(i.cmp(&j)));
  let mut rank=vec![0.;c];let mut start=0;while start<c {let mut end=start+1;while end<c && scores[ix[end]]==scores[ix[start]]{end+=1;}
   let val=(start+1+end) as f32*0.5/c as f32;for &i in &ix[start..end]{rank[i]=val;}start=end;}
  rank
 }
}
fn apple_check(data:&Data,dir:&std::path::Path,split:&str){
 let apple=Apple::new(&dir.join("apple_native.bin"));
 let scores:Vec<u8>=data.queries.iter().flat_map(|q|apple.predict(q).iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()).collect();
 std::fs::write(dir.join(format!("apple_rust_{split}.bin")),scores).unwrap();
}
fn timed(data:&Data,layout:&Layout,dir:&std::path::Path,split:&str){
 let qn=data.queries.len();let c=layout.longest.len();let table=floats(&dir.join("tail.bin"));
 let budgets:Vec<usize>=std::fs::read_to_string(dir.join("timing_budgets.txt")).unwrap().split_whitespace().map(|v|v.parse().unwrap()).collect();
 let apple=Apple::new(&dir.join("apple_native.bin"));
 let compact=FastSketch::new(&dir.join("fast_0.bin"),c);let k8=FastSketch::new(&dir.join("fast_4.bin"),c);
 let sketches:Vec<_>=(0..budgets.len()-4).map(|i|SharedSketch::new(&dir.join(format!("packed_{i}.bin")),c)).collect();
 let mut w=std::io::BufWriter::new(std::fs::File::create(dir.join(format!("timing_{split}.csv"))).unwrap());use std::io::Write as _;
 writeln!(w,"model,round,q,ns,route_ns,scanned,reranked,hits").unwrap();
 for round in 0..4{
  let lim=if round==0 {100.min(qn)} else {qn};for qi in 0..lim{
   for m in 0..budgets.len(){
    let a=(m+round+qi)%budgets.len();let q=&data.queries[qi];let start=Instant::now();let qr=data.rotation.apply(q);
    let (pred,blend)=match a{0=>(None,1.),1=>(Some(apple.predict(q)),1.),2=>(Some(compact.predict(q,&table)),compact.blend),3=>(Some(k8.predict(q,&table)),k8.blend),_=>(Some(sketches[a-4].predict(q,&table)),sketches[a-4].blend)};
    BLEND.with(|v|v.set(blend));PRIORITY.with(|v|*v.borrow_mut()=pred);
    let route_ns=start.elapsed().as_nanos();let mut top=Nearest::new(K);layout.search(q,&qr,budgets[a],LIBRARY,&mut top,None);
    let ns=start.elapsed().as_nanos();let scanned=top.estimated;let reranked=top.reranked;
    let hits=top.into_sorted().iter().filter(|(_,d)|data.truth[qi].contains(&(*d as u32))).count();
    if round>0{writeln!(w,"{a},{round},{qi},{ns},{route_ns},{scanned},{reranked},{hits}").unwrap();}
   }
  }
 }
}
'''
s=s[:p]+custom+s[end:]
s=s.replace('if mode=="timing" {timed','if mode=="apple_check" {apple_check(&data,dir,split);return;}\n    if mode=="timing" {timed')
Path('timed26.rs').write_text(s)
