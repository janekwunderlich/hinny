from pathlib import Path
s=Path('timed26.rs').read_text()
b=r'''
#[link(name="scipy_openblas-6cdc3b4a")]
unsafe extern "C" {
 fn scipy_cblas_sgemv(layout:i32,trans:i32,m:i32,n:i32,alpha:f32,a:*const f32,lda:i32,x:*const f32,incx:i32,beta:f32,y:*mut f32,incy:i32);
 fn scipy_openblas_set_num_threads(n:i32);
}
fn gemv(a:&[f32],x:&[f32],y:&mut [f32],beta:f32) {
 let m=y.len();let n=x.len();assert_eq!(a.len(),m*n);
 unsafe{scipy_cblas_sgemv(101,111,m as i32,n as i32,1.,a.as_ptr(),n as i32,x.as_ptr(),1,beta,y.as_mut_ptr(),1);}
}
impl Apple{
 fn predict_blas(&self,raw:&[f32])->Vec<f32>{
  let len=vector::dot(raw,raw).sqrt();let mut q:Vec<f32>=raw[..200].iter().map(|x|x/len).collect();
  let norm=vector::dot(&q,&q).sqrt();for x in &mut q{*x/=norm;}
  let mut z=self.b0.clone();gemv(&self.wx0,&q,&mut z,1.);for x in &mut z{*x=soft_leaky(*x);}
  for (i,l) in self.layers.iter().enumerate(){
   let last=i+1==self.layers.len();let mut next=l.bias.clone();gemv(&l.w,&z,&mut next,1.);gemv(&l.x,&q,&mut next,1.);
   for x in &mut next{*x=if last{norm*(*x)}else{soft_leaky(*x)};}z=next;
  }
  z
 }
}
'''
s=s.replace('struct AppleLayer',b+'\nstruct AppleLayer',1)
s=s.replace('let scores:Vec<u8>=data.queries.iter().flat_map(|q|apple.predict(q).iter()', 'unsafe{scipy_openblas_set_num_threads(1);}\n let scores:Vec<u8>=data.queries.iter().flat_map(|q|apple.predict_blas(q).iter()')
s=s.replace('format!("apple_rust_{split}.bin")','format!("apple_blas_{split}.bin")')
s=s.replace('let budgets:Vec<usize>=std::fs::read_to_string(dir.join("timing_budgets.txt"))','unsafe{scipy_openblas_set_num_threads(1);}\n let mut budgets:Vec<usize>=std::fs::read_to_string(dir.join("timing_budgets.txt"))')
s=s.replace('let apple=Apple::new(&dir.join("apple_native.bin"));\n let compact','budgets.push(budgets[1]);\n let apple=Apple::new(&dir.join("apple_native.bin"));\n let compact')
s=s.replace('(0..budgets.len()-4)','(0..4)')
s=s.replace('3=>(Some(k8.predict(q,&table)),k8.blend),_=>','3=>(Some(k8.predict(q,&table)),k8.blend),8=>(Some(apple.predict_blas(q)),1.),_=>')
s=s.replace('format!("timing_{split}.csv")','format!("timing_blas_{split}.csv")')
Path('timed_blas.rs').write_text(s)
