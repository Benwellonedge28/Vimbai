# Exact allocation correction — Batch 64

Status: proposed, production-blocking; source evidence from Batch 63 pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, money.rs blob b16044469561c837cd6dde8ab67bf3f6600dca05. No fresh fetch or Rust execution in this batch.

## Proposed ownership decision (OR-005)
A dimension-neutral integer apportionment kernel belongs below Money and Units in the existing numeric family. Select its exact FC path before implementation; do not silently add a second allocator. Money owns quantization and currency semantics; Units owns dimensional validation. Neither imports the other. Ledger Core remains unchanged.

## Algorithm
1. Validate scale, weights, stable tie keys and caller-provided work budget before allocating. Reject negative weights in strict mode; legacy clamping requires explicit compatibility policy. Empty recipients with nonzero total is an error. Zero weight sum requires explicit equal-split policy or error.
2. Quantize total once using explicit rounding policy; expose quantization delta. Convert absolute quantized total to integer minor units T. Normalize exact decimal weights to nonnegative integers w_i using a common scale, with checked budget and scale arithmetic.
3. For W=sum(w_i)>0 compute integer quotient and remainder of T*w_i divided by W. Never use Money::over or floating point. Let R=T-sum(quotients). Then 0<=R<n, since each discarded fraction is less than one. Rank remainders descending, stable unique tie key ascending. Increment exactly the first R quotients once. Apply original sign to each result. No residual while-loop.
4. Reconstruct amounts at the requested scale and verify sum equals quantized total. Return typed error without partial output on budget exhaustion, invalid input or invariant violation. Runtime owns admission; Common checks supplied budget. Complexity O(n log n) comparisons plus arbitrary precision arithmetic; no claim of constant-cost integers.

## Proposed Rust shape (not existing exports)
```rust
pub fn apportion(total: &BigInt, weights: &[WeightedShare], budget: &WorkBudget) -> Result<Vec<BigInt>, AllocationError>;
pub fn allocate_checked(total: &Money, weights: &[WeightedShare], policy: &AllocationPolicy, budget: &WorkBudget) -> Result<AllocationResult, AllocationError>;
```
BigInt, WeightedShare, WorkBudget and policy paths require approved dependency and type ownership. AllocationResult carries shares and quantization delta. No public BigDecimal replacement or competing Money. Keep existing allocate signature only as compatibility surface; do not route strict posting through it. Legacy error semantics require consumer review before changing behavior.

## Acceptance cases
| Total minor units | Weights | Expected shares (input order tie policy) |
|---|---|---|
| 2 | 1,1,1 | 1,1,0 |
| -2 | 1,1,1 | -1,-1,0 |
| 1 | 1,1,1 | 1,0,0 |
| 5 | 0,2,3 | 0,2,3 |
| 0 | 1,2 | 0,0 |
| 7 | 0,0 | error or 4,3 under explicit equal policy |

Property tests: conservation, sign symmetry, zero-weight exclusion for positive total weight, deterministic ties, permutation invariance with stable keys, large magnitudes, fractional weights, negative scale policy, budget exhaustion and no panic. Differential oracle uses independent rational arithmetic. Legacy regression must run under bounded test execution. No D4 promotion until compiled tests and consumers pass.


## Batch 102 monetary closure

See Common `assurance/MONETARY-ARITHMETIC-ALLOCATION-CLOSURE.md` for FC-024–041 refinements and 13776 independent Python reference allocation cases. Rust implementation remains unverified; no contract promotion or dependency admission.

## Batch 122 — Exact Money correctness qualification

Fresh source: `rust/crates/common/src/money.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`, opening 23,000 characters including all arithmetic implementations and most tests. Preserve BigDecimal-backed Money and exact string serialization. Existing tests were read, not run.

### Concrete counterexamples

- Weighted allocation of 2 minor units across three equal weights: each share 2/3 rounds to 1; sum 3, leftover -1. The loop adds 1 to a part and subtracts 1 from leftover, moving away from zero indefinitely. Do not execute this unbounded loop. Negative 1 across three equal weights similarly starts with leftover -1.
- All-zero weights: 3 minor units across two recipients yields rounded base 2, spare -1; the bounded loop increments both parts, yielding 3+3=6 instead of 3. Negative weights are silently clamped and empty weights return empty even for nonzero amount.
- `over` and `ratio_pct` return zero on zero denominator; `Div` directly delegates to BigDecimal with no local guard. Exact dependency failure behaviour not tested. `over` rounds to 34 decimal places, not 34 significant digits; upstream division precision must also be qualified.
- `from_json` and `amount_of` use `as_f64().unwrap_or(0.0)`; null and missing become zero. Deserialize takes a different numeric path; exact lexical preservation depends on parser configuration. Preserve strict strings, isolate legacy input, do not silently reinterpret persisted records.
- `round` clamps negative scale to zero; `pow10` loops by scale; exponent and precision resource limits require explicit caller budgets, checked arithmetic and typed failure. Arbitrary precision is not infinite memory.

### Proposed checked allocation contract

Quantise once under explicit currency quantum and rounding policy, return quantisation residual separately. Convert target to integer quantum count. Reject negative weights, duplicate recipient IDs, empty nonzero allocation and all-zero weights unless an explicit equal-weight policy is selected. Use absolute target, exact rational quotas, integer floors, and distribute the bounded remainder by descending fractional remainder with stable recipient identity tie-break. Restore sign. Zero-weight recipients receive zero. Complexity O(n log n) comparisons, O(n) storage, subject to operand size and budget. No loop proportional to monetary magnitude. Require exact sum, sign symmetry, quota error less than one quantum and deterministic ordering. Reference test uses positional keys only; stable-ID permutation and resource failures remain pending.

### Interface and failure semantics

Checked arithmetic returns typed errors for invalid scale, undefined operation, budget exhaustion and incompatible currency context. Nonterminating division returns exact rational or explicitly rounded result with residual/enclosure; no implicit 34-place policy. Currency owns denomination, numerical foundation owns generic arithmetic, Money owns amount semantics, Wire owns lexical decoding, Accounting owns recognition, Ledger Core owns commitment. Preserve historical encoding and migrate call sites before retiring unchecked operators. No new edges or status promotions.

### Registered Money contract scope

| ID | Path | Qualification |
|---|---|---|
| FC-024 | `src/monetary/representation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-031 | `src/monetary/arithmetic/division.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-032 | `src/monetary/conversion/exact.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-035 | `src/monetary/allocation/proportional.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-036 | `src/monetary/allocation/weighted.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-037 | `src/monetary/allocation/remainder.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-039 | `src/monetary/validation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-041 | `src/monetary/validation/scale.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |

Executed 13776 exact Fraction allocation cases (1–4 recipients, weights 0–3 excluding all-zero, targets −20…20), four invariant assertions per case plus internal remainder bound. All passed. This is a synthetic reference algorithm, not a Rust test or proof of arbitrary resource behaviour. All 187 incomplete contracts retain status.


## Batch 145 — Signed allocation

See `assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` for exact quota algorithm, proof, policy, complexity and 13776 executed Python reference cases. Rust and consumer qualification pending; G2 open.
