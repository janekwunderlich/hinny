from pathlib import Path
p=Path('../hinge-hinny/crates/hinny/examples/mips_ablation.rs')
src=p.read_text().replace('const K: usize = 10;','const K: usize = 30;')
src=src.replace('fn new(n: usize, queries: usize, spread: Spread) -> Data {\n        let all = if spread.recommended { recommended(n, queries) } else { generate(n + queries, spread) };','fn from_all(n: usize, all: Vec<f32>) -> Data {')
src=src.replace('    fn from_all(n: usize, all: Vec<f32>) -> Data {','    fn new(n: usize, queries: usize, spread: Spread) -> Data { Self::from_all(n, if spread.recommended { recommended(n, queries) } else { generate(n + queries, spread) }) }\n    fn from_all(n: usize, all: Vec<f32>) -> Data {')
# Only the priority ordering changes. Native exact upper, suffix, scanner and rerank untouched.
src=src.replace('fn search(&self, q:', 'fn search(&self, q:',1)
src=src.replace('        let nearer = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));','''        if let Some(priority) = PRIORITY.with(|v| v.borrow().clone()) {
            for (value, c) in &mut order { *value = -priority[*c]; }
        }
        let nearer = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));''',1)
a=src.index('fn main() {')
b=src.index('/// What each part of the bounds',a)
src=src[:a]+'''thread_local! { static PRIORITY: std::cell::RefCell<Option<Vec<f32>>> = std::cell::RefCell::new(None); }
fn floats(path:&std::path::Path) -> Vec<f32> {
    std::fs::read(path).unwrap().chunks_exact(4).map(|x| f32::from_le_bytes(x.try_into().unwrap())).collect()
}
fn main() {
    let args:Vec<_>=std::env::args().collect();
    let dir=std::path::Path::new(&args[1]); let split=&args[2]; let mode=&args[3];
    let mut all=floats(&dir.join("x.bin")); let n=all.len()/DIMS;
    all.extend(floats(&dir.join(format!("q{split}.bin"))));
    let data=Data::from_all(n,all);
    let rows=data.rows();
    let built=vector::build_by(&rows,DIMS,SEED,1,None,None,n,Metric::Dot,Clustering::default());
    let layout=Layout::new(&data,&built,&|d|data.rotated(d),Encoding::Orthogonal,Route::Promise,true).with_axes(&data,MAX_AXES,vector::ROUTE);
    let lists=layout.longest.len();
    println!("n={n}, lists={lists}, split={split}, queries={}",data.queries.len());
    let path=dir.join("offsets.bin");
    let offsets:Vec<u8>=layout.offsets.iter().flat_map(|u|u.to_le_bytes()).collect();
    let docs:Vec<u8>=layout.docs.iter().flat_map(|u|u.to_le_bytes()).collect();
    if path.exists(){assert_eq!(std::fs::read(&path).unwrap(),offsets);assert_eq!(std::fs::read(dir.join("docs.bin")).unwrap(),docs);}
    else {std::fs::write(path,offsets).unwrap();std::fs::write(dir.join("docs.bin"),docs).unwrap();}
    // Original native priority (positive = high).
    let priorities:Vec<f32>=data.queries_rotated.iter().flat_map(|qr| {
         let qq=vector::dot(qr,qr);let length=qq.sqrt();
         (0..lists).map(move |c| {
            let a=Approach::new(vector::dot(qr,&layout.centroids[c*layout.p..(c+1)*layout.p]),layout.summaries.centroid_sq[c],qq);
            let len=layout.longest[c]*length;let up=(len.min(layout.list_spans[c].most(a.product,a.across))+ROUNDING*len).next_up();
            -vector::ROUTE.key(&a,layout.list_spans[c],layout.longest[c],up,length,layout.p)
         }).collect::<Vec<_>>()
    }).collect();
    std::fs::write(dir.join(format!("native_{split}.bin")),priorities.iter().flat_map(|f|f.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    if mode=="export" {return;}
    if mode=="check" {
      let places=places(&layout); let view=library(&data,&built,&layout,&places);
      for b in [8,64,316] {check_against_library(&data,&built,&layout,&view,b);println!("native parity {b}: {} queries",data.queries.len());}
      return;
    }
    let choices=floats(&dir.join(format!("priorities_{split}.bin")));
    let qn=data.queries.len(); assert_eq!(choices.len()%(qn*lists),0);
    let mut w=std::io::BufWriter::new(std::fs::File::create(dir.join(format!("scans_{split}.csv"))).unwrap());
    use std::io::Write as _;
    writeln!(w,"mode,budget,q,scanned,reranked,hits").unwrap();
    let budgets:Vec<usize>=std::fs::read_to_string(dir.join(format!("budgets_{split}.txt"))).unwrap().split_whitespace().map(|x|x.parse().unwrap()).collect();
    for (model,pred) in choices.chunks_exact(qn*lists).enumerate(){
      for &budget in &budgets{
        for qi in 0..qn{
          PRIORITY.with(|v| *v.borrow_mut()=if model==0{None}else{Some(pred[qi*lists..(qi+1)*lists].to_vec())});
          let mut top=Nearest::new(K);
          layout.search(&data.queries[qi],&data.queries_rotated[qi],budget,LIBRARY,&mut top,None);
          let (scanned,reranked)=(top.estimated,top.reranked);
          let hits=top.into_sorted().iter().filter(|(_,d)|data.truth[qi].contains(&(*d as u32))).count();
          writeln!(w,"{model},{budget},{qi},{scanned},{reranked},{hits}").unwrap();
        }
      }
    }
}
''' +src[b:]
# closure owns layout otherwise, bind shared reference
src=src.replace('let priorities:Vec<f32>=','let lr=&layout;\n    let priorities:Vec<f32>=').replace('let qq=vector::dot(qr,qr);let length=qq.sqrt();\n         (0..lists).map(move |c| {','let qq=vector::dot(qr,qr);let length=qq.sqrt(); let layout=lr;\n         (0..lists).map(move |c| {')
p.write_text(src)
