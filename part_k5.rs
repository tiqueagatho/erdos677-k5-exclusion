// part_k5 <N> <BUCKETS> : barrido k=5 particionado, decision por valor exacto recompiendo.
use std::fs::File; use std::io::{Read,Write,BufReader,BufWriter};
use std::collections::HashMap;
type U256=[u64;4];
fn from_u64(x:u64)->U256{[x,0,0,0]}
fn mod_u64(a:&U256,m:u64)->u64{if m==0{return 0}let mut r:u128=0;let mm=m as u128;for i in (0..4).rev(){r=(r<<64)|(a[i] as u128);r%=mm;}r as u64}
fn div_u64(a:&U256,m:u64)->U256{let mut q=[0u64;4];let mut r:u128=0;let mm=m as u128;for i in (0..4).rev(){let c=(r<<64)|(a[i] as u128);q[i]=(c/mm) as u64;r=c%mm;}q}
fn mul_u64(a:&U256,m:u64)->U256{let mut r=[0u64;4];let mut c:u128=0;let mm=m as u128;for i in 0..4{let cur=(a[i] as u128)*mm+c;r[i]=cur as u64;c=cur>>64;}r}
fn gcd64(mut a:u64,mut b:u64)->u64{while b!=0{let t=a%b;a=b;b=t;}a}
fn gcd_u256_u64(a:&U256,x:u64)->u64{let r=mod_u64(a,x);gcd64(x,r)}
#[inline] fn m5(n:u64)->U256{let mut l=from_u64(1);for j in 1..=5u64{let x=n+j;let g=gcd_u256_u64(&l,x);let d=div_u64(&l,g);l=mul_u64(&d,x);}l}
#[inline] fn eq256(a:&U256,b:&U256)->bool{a[0]==b[0]&&a[1]==b[1]&&a[2]==b[2]&&a[3]==b[3]}
#[inline] fn hash64(a:&U256)->u64{let mut h:u64=0x9E3779B97F4A7C15;for &limb in a.iter(){let mut z=limb^h;z=(z^(z>>30)).wrapping_mul(0xBF58476D1CE4E5B9);z=(z^(z>>27)).wrapping_mul(0x94D049BB133111EB);z^=z>>31;h=z;}h}
fn rd_u64(r:&[u8])->u64{let mut a=[0u8;8];a.copy_from_slice(&r[0..8]);u64::from_le_bytes(a)}
fn rd_u32(r:&[u8])->u32{let mut a=[0u8;4];a.copy_from_slice(&r[0..4]);u32::from_le_bytes(a)}
fn main(){
    let n_max:u64=std::env::args().nth(1).unwrap().parse().unwrap();
    let b:usize=std::env::args().nth(2).unwrap().parse().unwrap();
    let mut writers:Vec<BufWriter<File>>=(0..b).map(|i| BufWriter::with_capacity(1<<20, File::create(format!("/home/ronin/scratch/pk5_b{}.bin",i)).unwrap())).collect();
    for n in 0..n_max { let v=m5(n); let hh=hash64(&v); let bk=(hh % b as u64) as usize;
        let mut rec=[0u8;12]; rec[0..8].copy_from_slice(&hh.to_le_bytes()); rec[8..12].copy_from_slice(&(n as u32).to_le_bytes());
        writers[bk].write_all(&rec).unwrap(); }
    for w in writers.iter_mut(){ w.flush().unwrap(); }
    let mut disjoint:u64=0; let mut overlap:u64=0;
    for bi in 0..b {
        let f=File::open(format!("/home/ronin/scratch/pk5_b{}.bin",bi)).unwrap();
        let mut br=BufReader::with_capacity(1<<20,f);
        let mut map:HashMap<u64,Vec<u32>>=HashMap::new();
        let mut rec=[0u8;12];
        loop { match br.read_exact(&mut rec){Ok(())=>{},Err(_)=>break}
            let hh=rd_u64(&rec[0..8]); let n=rd_u32(&rec[8..12]);
            map.entry(hh).or_default().push(n); }
        for (_hh,ns) in map.iter(){ if ns.len()>=2 {
            let mut ns2=ns.clone(); ns2.sort_unstable();
            // agrupamos indices por valor EXACTO M(n) recompiendo
            let mut vals:Vec<U256>=Vec::new();
            let mut groups:Vec<Vec<u64>>=Vec::new();
            for &nn in ns2.iter(){ let v=m5(nn as u64);
                let mut placed=false;
                for gi in 0..vals.len(){ if eq256(&vals[gi],&v){ groups[gi].push(nn as u64); placed=true; break; } }
                if !placed { vals.push(v); groups.push(vec![nn as u64]); }
            }
            for g in groups.iter(){ if g.len()>=2 {
                for i in 0..g.len(){ for j in 0..i { let p=g[j]; let q=g[i]; if q>=p+5 {disjoint+=1;} else {overlap+=1;} } }
            }}
        }}
        drop(br); let _=std::fs::remove_file(format!("/home/ronin/scratch/pk5_b{}.bin",bi));
    }
    println!("N={} buckets={} colisiones_disjuntas={} solapadas={}", n_max, b, disjoint, overlap);
}
