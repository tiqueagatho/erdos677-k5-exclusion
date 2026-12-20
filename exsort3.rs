// exsort3: <in.bin> <out.bin>  merge k-way heap. Registros 36B. ORDENA POR REGISTROS.
use std::fs::File; use std::io::{Read,Write,BufReader,BufWriter};
const R:usize=36;
fn flush_chunk(recs:&mut Vec<[u8;R]>, tmps:&mut Vec<String>){
    recs.sort_unstable();
    let name=format!("/home/ronin/scratch/exsort_tmp_{}.bin",tmps.len());
    // serializo
    let mut wf=BufWriter::with_capacity(1<<24,File::create(&name).unwrap());
    for r in recs.iter(){ wf.write_all(r).unwrap(); }
    wf.flush().unwrap(); tmps.push(name);
}
fn chunked_sort(path:&str, chunk_recs:usize)->Vec<String>{
    let f=File::open(path).unwrap(); let mut br=BufReader::with_capacity(1<<24,f);
    let mut tmps:Vec<String>=Vec::new(); let mut buf:Vec<[u8;R]>=Vec::with_capacity(chunk_recs); let mut tmp=[0u8;R];
    loop{ match br.read_exact(&mut tmp){Ok(())=>{},Err(_)=>break} buf.push(tmp);
        if buf.len()>=chunk_recs { flush_chunk(&mut buf,&mut tmps); } }
    if !buf.is_empty(){ flush_chunk(&mut buf,&mut tmps); } tmps
}
struct Cur{ r:BufReader<File> }
impl Cur{ fn read(&mut self)->Option<[u8;R]>{ let mut t=[0u8;R]; match self.r.read_exact(&mut t){Ok(())=>Some(t),Err(_)=>None} } }
fn sift_down(heap:&mut Vec<([u8;R],usize)>, mut i:usize){
    let n=heap.len();
    loop{ let l=2*i+1; let r=2*i+2; let mut s=i;
        if l<n && heap[l].0<heap[s].0{s=l;} if r<n && heap[r].0<heap[s].0{s=r;}
        if s==i{break;} heap.swap(i,s); i=s; }
}
fn main(){
    let inp=std::env::args().nth(1).unwrap(); let outp=std::env::args().nth(2).unwrap();
    let tmps=chunked_sort(&inp, 80_000_000);
    let mut curs:Vec<Cur>=tmps.iter().map(|p|Cur{r:BufReader::with_capacity(1<<22,File::open(p).unwrap())}).collect();
    let mut heap:Vec<([u8;R],usize)>=Vec::new();
    for i in 0..curs.len(){ if let Some(r)=curs[i].read(){ heap.push((r,i)); } }
    let mut h=heap.len()/2; while h>0{h-=1;sift_down(&mut heap,h);}
    let mut of=BufWriter::with_capacity(1<<24,File::create(&outp).unwrap());
    while !heap.is_empty(){
        let (rec,i)=heap[0]; of.write_all(&rec).unwrap();
        match curs[i].read(){ Some(nxt)=>{heap[0]=(nxt,i);sift_down(&mut heap,0);},
            None=>{let last=heap.len()-1;heap.swap(0,last);heap.pop();if !heap.is_empty(){sift_down(&mut heap,0);}} }
    }
    of.flush().unwrap();
    for p in tmps{ let _=std::fs::remove_file(p); }
}
