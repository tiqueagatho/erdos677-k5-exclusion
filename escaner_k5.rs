// Escaner k=5: stdin = registros 36B ORDENADOS [M(n,5) 32B BE][n 4B BE].
// Replica EXACTAMENTE el conteo del verificador RAM: dentro de un bloque de M igual,
// con los n ascendentes, para cada nuevo n compara con todos los p previos:
//   n>=p+5 -> disjoint ; si no -> overlap.
use std::io::{self,Read};
fn main(){
    let stdin=io::stdin(); let mut h=stdin.lock();
    let mut rec=[0u8;36];
    let mut cur_key=[0u8;32]; let mut have=false;
    let mut group:Vec<u32>=Vec::new();
    let mut disjoint:u64=0; let mut overlap:u64=0;
    loop {
        match h.read_exact(&mut rec){ Ok(())=>{}, Err(_)=>break }
        let key=&rec[0..32]; let n=u32::from_be_bytes([rec[32],rec[33],rec[34],rec[35]]);
        if !have || key!=&cur_key[..] {
            flush(&group,&mut disjoint,&mut overlap);
            cur_key.copy_from_slice(key); have=true; group.clear();
        }
        group.push(n);
    }
    flush(&group,&mut disjoint,&mut overlap);
    println!("colisiones_disjuntas={} solapadas={}", disjoint, overlap);
}
fn flush(g:&Vec<u32>, disj:&mut u64, ovl:&mut u64){
    // g ya viene ascendente (sort por clave+n). O(bloque^2) pero bloques son tiny.
    for i in 0..g.len(){
        let n=g[i] as u64;
        for j in 0..i { let p=g[j] as u64; if n>=p+5 { *disj+=1; } else { *ovl+=1; } }
    }
}
