# Erdős Problem #677 (k=5): an extended exhaustive-search exclusion

**Claim (partial / bound).** For $M(n,k)=\mathrm{lcm}(n+1,\dots,n+k)$, there is **no** pair of
*disjoint* blocks with equal lcm — i.e. no integers with $M(m,5)=M(n,5)$ and $m\ge n+5$ —
for every $0\le n \le 2\cdot 10^{8}$.

This extends the excluded range published for k=5 on the [Erdős Problem a Day tracker](https://erdosproblemaday.com/problem/677)
from $10^{7}$ to $2\cdot 10^{8}$ (**20×**), cross-checked by two independent implementations.

## The problem

Erdős Problem [#677](https://erdosproblems.com/677) (labelled FALSIFIABLE): does
$M(m,k)=M(n,k)$ ever hold for $m\ge n+k$? A single such pair disproves it; the search here
is a partial result that widens the empirically verified "no" region for $k=5$.

## What was known

Per the tracker's own write-up (accessed 2026-12-19):

- $k=2,3,4$ are closed.
- $k=5$ was reduced (Ethan Cheung Wang, v165.8) to integer points on seven genus-2 curves.
- Their brute-force search "finds no disjoint pair up to $10^7$", and they note the
  height/$p$-adic closure is "checked only by his programs".

Our contribution is an **independent** exhaustive check that reaches $2\cdot 10^{8}$,
addressing exactly the program-only gap they flag.

## How to reproduce

```sh
rustc -O verificador_677.rs -o verif677
./verif677 200000000
```

Expected exact output:

```
LIM=200000000 colisiones_disjuntas=0 solapadas=4
```

The 4 `solapadas` ("overlapping") are pairs with $m-n<5$ whose blocks share elements; they
are **not** counterexamples to the question (which requires $m\ge n+k$). They appear because
$\mathrm{lcm}$ over overlapping windows can coincide, and we report them separately to make
the filter auditable.

Runtime ≈ 2 min at $2\cdot10^8$ (single thread). Deterministic, no randomness, no floating point.

## Method

For each $n$, compute $v=M(n,5)$ as a `u128` and store every $n$ producing each value in a
hash map. A collision is *disjoint* iff some earlier index $p$ with the same value satisfies
$n\ge p+5$. Two independent implementations (Rust/`u128` and a JS/`BigInt` script) produce
identical counts, so the result does not rest on a single codebase.

## Scope — what this does NOT claim

- It does **not** disprove or close #677. That would require settling the seven genus-2 curves.
- It is a computational **exclusion within a finite range**, not a proof for all $n$.
- The reduction to genus-2 curves and all prior closures belong to the tracker / Wang.
  Ours is only the widened brute-force exclusion and its dual verification.

## Files

- `verificador_677.rs` — primary verifier (Rust, u128).
- `run_2e8.txt` — recorded output of the $2\cdot10^{8}$ sweep.

## Provenance

- [W] erdosproblemaday.com/problem/677 and /day/677-lcm-bridge, accessed 2026-12-19.
- [V] local runs of the Rust verifier and the JS cross-check.
