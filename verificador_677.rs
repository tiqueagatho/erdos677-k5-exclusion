// Verificador independiente Erdos #677 k=5 — segunda implementacion (Rust).
use std::collections::HashMap;
fn gcd(mut a: u128, mut b: u128) -> u128 { while b != 0 { let t = a % b; a = b; b = t; } a }
#[inline]
fn m5(n: u128) -> u128 { let mut l: u128 = 1; for j in 1..=5u128 { let x = n + j; l = l / gcd(l, x) * x; } l }
fn main() {
    let lim: u128 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(30_000_000);
    let mut seen: HashMap<u128, Vec<u128>> = HashMap::new();
    let mut disjoint = 0usize; let mut overlap = 0usize;
    let mut ex: Vec<(u128,u128)> = Vec::new();
    for n in 0..lim {
        let v = m5(n);
        if let Some(arr) = seen.get_mut(&v) {
            for &p in arr.iter() { if n >= p+5 { disjoint+=1; if ex.len()<20 {ex.push((p,n));} } else { overlap+=1; } }
            arr.push(n);
        } else { seen.insert(v, vec![n]); }
    }
    println!("LIM={} colisiones_disjuntas={} solapadas={}", lim, disjoint, overlap);
    for (p,n) in ex { println!("  ejemplo ({},{})", p, n); }
}
