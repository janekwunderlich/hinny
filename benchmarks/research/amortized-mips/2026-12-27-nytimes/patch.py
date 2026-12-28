from pathlib import Path
src=Path(str(__import__('pathlib').Path(__import__('os').environ.get('HINNY_RESEARCH_ARCHIVE', str(__import__('pathlib').Path(__file__).resolve().parent.parent))) / '2026-12-26-apple-native/timed26.rs')).read_text()
i=src.index('struct FastSketch')
j=src.index('fn main()',i)
s=src[i:j].replace('200','256').replace('.max(0.005)','.max(0.00005)')
start=s.index('fn apple_check')
s=s[:start]+'''fn apple_check(data:&Data,dir:&std::path::Path,split:&str){
 for name in ["score","grad"] {
  let apple=Apple::new(&dir.join(format!("apple_native_{name}.bin")));
  let scores:Vec<u8>=data.queries.iter().flat_map(|q|apple.predict(q).iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()).collect();
  std::fs::write(dir.join(format!("apple_rust_{name}_{split}.bin")),scores).unwrap();
 }
}
fn timed(data:&Data,layout:&Layout,dir:&std::path::Path,split:&str){
 let qn=data.queries.len();let c=layout.longest.len();let table=floats(&dir.join("tail.bin"));
 let budgets:Vec<usize>=std::fs::read_to_string(dir.join("timing_budgets.txt")).unwrap().split_whitespace().map(|v|v.parse().unwrap()).collect();
 let apple=Apple::new(&dir.join("apple_native_score.bin"));let grad=Apple::new(&dir.join("apple_native_grad.bin"));
 let compact=FastSketch::new(&dir.join("fast_0.bin"),c);let k4=FastSketch::new(&dir.join("fast_1.bin"),c);
 let witnesses=floats(&dir.join("witness.bin"));assert_eq!(witnesses.len(),c*16*DIMS);
 let mut w=std::io::BufWriter::new(std::fs::File::create(dir.join(format!("timing_{split}.csv"))).unwrap());use std::io::Write as _;
 writeln!(w,"model,round,q,ns,route_ns,scanned,reranked,hits").unwrap();
 for round in 0..4{
  let lim=if round==0 {100.min(qn)} else {qn};for qi in 0..lim{
   for m in 0..budgets.len(){
    let a=(m+round+qi)%budgets.len();let q=&data.queries[qi];let start=Instant::now();let qr=data.rotation.apply(q);
    let (pred,blend)=match a{0=>(None,1.),1=>(Some(apple.predict(q)),1.),2=>(Some(grad.predict(q)),1.),3=>(Some(compact.predict(q,&table)),compact.blend),4=>(Some(k4.predict(q,&table)),k4.blend),5=>(Some(witnesses.chunks_exact(16*DIMS).map(|x|x.chunks_exact(DIMS).map(|v|vector::dot(v,q)).fold(f32::NEG_INFINITY,f32::max)).collect()),1.),_=>panic!()};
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
src=src[:i]+s+src[j:]
Path('../hinny/crates/hinny/examples/nytimes.rs').write_text(src)
Path('harness.rs').write_text(src)
