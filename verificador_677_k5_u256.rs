// Verificador independiente Erdos #677 k=5 — Rust, aritmetica u256 propia.
// M(n) = lcm(n+1..n+5). Busca par disjunto m>=n+5 con M(m)==M(n).
use std::collections::HashMap;

// u256 como 4 limbs u64 little-endian.
type U256 = [u64;4];

fn from_u64(x:u64)->U256{[x,0,0,0]}
fn is_zero(a:&U256)->bool{a[0]==0&&a[1]==0&&a[2]==0&&a[3]==0}

// a mod m (m<2^64) -> u64. Schoolbook desde el limb alto.
fn mod_u64(a:&U256,m:u64)->u64{
    if m==0 {return 0}
    let mut rem:u128=0;
    let mm=m as u128;
    for i in (0..4).rev(){
        rem=(rem<<64)|(a[i] as u128);
        rem%=mm;
    }
    rem as u64
}

// a / m (m<2^64) -> u256 (truncante).
fn div_u64(a:&U256,m:u64)->U256{
    let mut q=[0u64;4];
    let mut rem:u128=0; let mm=m as u128;
    for i in (0..4).rev(){
        let cur=(rem<<64)|(a[i] as u128);
        q[i]=(cur/mm) as u64;
        rem=cur%mm;
    }
    q
}

// a * m (m<2^64) -> u256 (asume sin overflow >256).
fn mul_u64(a:&U256,m:u64)->U256{
    let mut r=[0u64;4];
    let mut carry:u128=0; let mm=m as u128;
    for i in 0..4{
        let cur=(a[i] as u128)*mm+carry;
        r[i]=cur as u64;
        carry=cur>>64;
    }
    r
}

fn gcd64(mut a:u64,mut b:u64)->u64{while b!=0{let t=a%b;a=b;b=t;}a}

// gcd(u256, u64) -> u64 (porque uno de los operandos del lcm incremental es x<2^32).
fn gcd_u256_u64(a:&U256,x:u64)->u64{
    let r=mod_u64(a,x);
    gcd64(x,r)
}

#[inline]
fn m5(n:u64)->U256{
    let mut l=from_u64(1);
    for j in 1..=5u64{
        let x=n+j; // <2^32 para n razonable
        let g=gcd_u256_u64(&l,x);
        let d=div_u64(&l,g);
        l=mul_u64(&d,x);
    }
    l
}

fn main(){
    let lim:u64=std::env::args().nth(1).and_then(|s|s.parse().ok()).unwrap_or(3_000_000);
    let mut seen:HashMap<U256,Vec<u64>>=HashMap::new();
    let mut disjoint=0usize; let mut overlap=0usize;
    let mut ex:Vec<(u64,u64)>=Vec::new();
    for n in 0..lim{
        let v=m5(n);
        if let Some(arr)=seen.get_mut(&v){
            for &p in arr.iter(){ if n>=p+5 {disjoint+=1; if ex.len()<20{ex.push((p,n));}} else {overlap+=1;} }
            arr.push(n);
        } else { seen.insert(v,vec![n]); }
    }
    println!("LIM={} colisiones_disjuntas={} solapadas={}",lim,disjoint,overlap);
    for (p,n) in ex{println!("  ejemplo ({},{})",p,n);}
}
