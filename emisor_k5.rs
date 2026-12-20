// Emisor k=5 EXACTO: stdout = registros de 36B: [M(n,5) 32B big-endian][n 4B big-endian].
use std::io::{self,Write,BufWriter};
type U256=[u64;4]; // little-endian limbs internamente
fn from_u64(x:u64)->U256{[x,0,0,0]}
fn mod_u64(a:&U256,m:u64)->u64{if m==0{return 0}let mut r:u128=0;let mm=m as u128;for i in (0..4).rev(){r=(r<<64)|(a[i] as u128);r%=mm;}r as u64}
fn div_u64(a:&U256,m:u64)->U256{let mut q=[0u64;4];let mut r:u128=0;let mm=m as u128;for i in (0..4).rev(){let c=(r<<64)|(a[i] as u128);q[i]=(c/mm) as u64;r=c%mm;}q}
fn mul_u64(a:&U256,m:u64)->U256{let mut r=[0u64;4];let mut c:u128=0;let mm=m as u128;for i in 0..4{let cur=(a[i] as u128)*mm+c;r[i]=cur as u64;c=cur>>64;}r}
fn gcd64(mut a:u64,mut b:u64)->u64{while b!=0{let t=a%b;a=b;b=t;}a}
fn gcd_u256_u64(a:&U256,x:u64)->u64{let r=mod_u64(a,x);gcd64(x,r)}
#[inline] fn m5(n:u64)->U256{let mut l=from_u64(1);for j in 1..=5u64{let x=n+j;let g=gcd_u256_u64(&l,x);let d=div_u64(&l,g);l=mul_u64(&d,x);}l}
fn main(){
    let lo:u64=std::env::args().nth(1).unwrap().parse().unwrap();
    let hi:u64=std::env::args().nth(2).unwrap().parse().unwrap();
    let out=io::stdout(); let mut w=BufWriter::with_capacity(1<<24,out);
    let mut buf=[0u8;36];
    for n in lo..hi{
        let v=m5(n);
        // limbs little-endian -> escribir big-endian (limb3 primero) para orden lex == numerico
        for i in 0..4 { let limb=v[3-i]; buf[i*8..i*8+8].copy_from_slice(&limb.to_be_bytes()); }
        buf[32..36].copy_from_slice(&(n as u32).to_be_bytes());
        w.write_all(&buf).unwrap();
    }
}
