# Erdős Problem #677: independent exhaustive-search exclusions (k=5 and k=6)

**Claims (partial / bounds).** For $M(n,k)=\mathrm{lcm}(n+1,\dots,n+k)$:

- **k=5.** There is **no** pair of *disjoint* blocks with equal lcm — no integers with
  $M(m,5)=M(n,5)$ and $m\ge n+5$ — for every $0\le n \le 10^{9}$.
- **k=6.** An independent sweep reproduces the closed result: **no** disjoint collision
  ($m\ge n+6$) for $0\le n\le 5\cdot 10^{7}$, and exactly three *overlapping* coincidences
  $(n,m)\in\{(3,4),(5,6),(13,15)\}$, matching the tracker's classification.

All results are cross-checked by multiple independent implementations (Rust/u128, Rust/u256,
external-sort pipeline, JS/BigInt). Deterministic; no randomness, no floating point.

## The problem

Erdős Problem [#677](https://erdosproblems.com/677): does $M(m,k)=M(n,k)$ ever hold for
$m\ge n+k$? A single such pair disproves it. This repo gives partial computational "no"
regions and an independent re-verification of parts already settled elsewhere.

## State of the art (and our honest scope)

Per the [Erdős Problem a Day tracker](https://erdosproblemaday.com/problem/677) write-up
(accessed 2026-12-19/20):

- $k=2,3,4$ closed.
- **k=6 is proved closed** by third parties (MaxwellLaw, `erdos-677-research`, checkpoint
  2026-10-25: reduction to four elliptic curves + effective elliptic logarithms; also
  Julsgaard, Zhang/Kawane). Our k=6 work is therefore only an **independent confirmation**,
  not a new theorem. We keep it because it independently reproduces both the zero-disjoint
  count and the exact three overlapping pairs.
- **k=5 stays PARTIAL**: reduced (Ethan Cheung Wang) to integer points on seven genus-2
  curves; the height/$p$-adic closure is "checked only by his programs", and the final step
  at ratio 3 is still unchecked. This is where an independent brute-force exclusion adds
  value, so we push k=5 as far as resources allow.

Our contribution is thus: (a) a widened, dual-verified exclusion for the one open case
(k=5), and (b) a clean-room reproduction of the closed k=6 case.

## How to reproduce

In-RAM verifier (good up to $\sim 2\cdot10^{8}$ where $M(n,5)$ fits in 128 bits):

```sh
rustc -O verificador_677.rs -o verif677 && ./verif677 200000000
# LIM=200000000 colisiones_disjuntas=0 solapadas=4
```

To $10^{9}$ with bounded RAM/disk. At $n=10^{9}$, $M(n,5)$ needs 149 bits (no longer fits in
128), and a $10^{9}$-entry hash map OOMs on this machine (a local LLM holds most of the RAM).
We use a **hash-partitioned** sweep: scatter compact records `[hash64(M(n,5))][n_u32]` into
buckets, then resolve each bucket by recomputing the exact u256 value (the hash is only a
filter, so there are no false positives). Peak RAM is one bucket; peak disk ~12 GB.

```sh
rustc -O part_k5.rs -o part_k5
./part_k5 1000000000 2048   # writes/removes its own bucket files under a scratch dir
# N=1000000000 buckets=2048 colisiones_disjuntas=0 solapadas=4   (~327 s)
```

Expected exact output of the full sweep:

```
colisiones_disjuntas=0 solapadas=4
```

The four overlapping pairs for k=5 are exactly $(n,m)\in\{(0,1),(4,5),(9,10),(14,15)\}$, all
with gap $m-n=1$; none satisfies $m\ge n+5$, so the disjoint filter discards no genuine
counterexample.

The partitioned path was validated against the in-RAM u256 verifier at $10^{5}$, $3\cdot10^{6}$
and $3\cdot10^{7}$ (and across bucket counts 64/256/512): identical counts ($0$ disjoint / $4$
overlapping) at every bound, so the low-memory path and the in-RAM path agree before scaling
to $10^{9}$. The full $10^{9}$ sweep was additionally **cross-checked in a second language**
(a Node.js/BigInt hash-partitioned implementation over 4096 buckets): it reproduces exactly
$0$ disjoint / $4$ overlapping (`xcheck_k5_1e9.txt`), so the headline number does not rest on a
single implementation.
to $10^{9}$. An alternative external-sort pipeline (`emisor_k5` + `exsort3` + `escaner_k5`) is
included for reference but was not used at $10^{9}$: it needed raw + chunks + sorted output
simultaneously (~108 GB) and created thousands of merge runs, so the partitioned sweep replaced
it.

## Method

For each $n$ compute $v=M(n,k)$ exactly. A collision is *disjoint* iff two indices sharing
$v$ differ by $\ge k$; otherwise it is an *overlapping* coincidence (windows share terms),
reported separately to keep the filter auditable. At $10^{9}$ we cannot residency a
$10^{9}$-key hash map, so we emit fixed-width binary records, sort them externally (chunked
merge with a binary heap, RAM bounded by chunk size), and scan equal-key runs. Note: GNU
`sort` is unusable here because the binary records contain $0\text{x}0A$ bytes; sorting must be
done over whole records, which is what `exsort3` guarantees.

## Lean4 status of the problem

The general conjecture is **not** proved in Lean 4 as of 2026-12-20. It is only *stated* there:
the DeepMind [`formal-conjectures`](https://github.com/google-deepmind/formal-conjectures) repo
contains `FormalConjectures/ErdosProblems/677.lean`, tagged `research open`, whose main theorem
ends in `sorry` (last touched by commit `6fbb54f`, 2026-09-18):

```lean
@[category research open, AMS 11]
theorem erdos_677 :
    ∀ (m n k : ℕ), k > 0 → m ≥ n + k → lcmInterval m k ≠ lcmInterval n k := by
  sorry
```

A separate community package (Ethan Cheung Wang, reviewed on the Erdős Problem a Day tracker,
2026-12-12) was marked **VERIFIED as a formalization**: it proves the statement for block
lengths 1, 2 and 4 (and two shift regimes) against the same `Finset.lcmInterval` definition.
That is not a proof of the general problem, nor of the open $k=5$/$k=6$ cases.

Our sweep is therefore computational evidence supporting an *open* conjecture, not something a
Lean artifact supersedes: no machine-checked proof of $M(m,k)\neq M(n,k)$ for all $m\ge n+k$
exists yet. A natural next step toward the formal side would be to turn our finite-range
exclusion into a `decide`-able / `native_decide` certificate over the verified buckets.
## Scope — what this does NOT claim

- It does **not** disprove or close #677 for general $k$. That requires the curve analysis.
- The k=5 result is a computational **exclusion within a finite range**, not a proof for all $n$.
- The k=6 closure and the genus-curve reductions belong to others; ours is confirmation only.

## Files

- `verificador_677.rs` — primary k=5 verifier (Rust, u128), range to $2\cdot10^{8}$.
- `verificador_677_k5_u256.rs` — k=5 verifier with self-contained 256-bit arithmetic.
- `emisor_k5.rs`, `exsort3.rs`, `escaner_k5.rs` — low-memory external-sort pipeline.
- `verificador_677_k6.rs` — k=6 verifier (u256) reproducing the closed case.
- `run_*.txt` — recorded outputs.

## Provenance

- [W] erdosproblemaday.com/problem/677 and /day/677-lcm-bridge, accessed 2026-12-19/20.
- [W] github.com/MaxwellLaw/erdos-677-research (README, docs/K6_THEOREM.md), accessed 2026-12-19.
- [V] local runs of the Rust verifiers, the external-sort pipeline, and the JS cross-check.
