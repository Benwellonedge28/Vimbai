# Monetary arithmetic and allocation closure — Batch 102

Pinned source: `rust/crates/common/src/money.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`; inspected characters 4800–15500. `over` returns zero on zero divisor and rounds to scale 34; `Div` directly delegates to BigDecimal, so division semantics differ. `allocate` rounds shares rather than floors and always decrements residual; 2 across three equal weights gives residual -1 and moves away from zero. `split_evenly` has bounded loop but same incorrect residual direction. `amount_of` uses f64 and defaults missing/null to zero; Deserialize uses number text and rejects null. Preserve existing Money identity; no source edits.

## Proposed contract refinements

| Contract | Path | Admission requirement |
|---|---|---|
| FC-024 | `src/monetary/representation/amount.rs` | Preserve existing Money identity; no second decimal wrapper with same semantics. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Pair amount with currency identity and denomination edition. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Signed exact amount; no implicit debit/credit policy. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Exact addition only with compatible currency context. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Exact subtraction with same compatibility checks. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Comparison rejects incompatible currencies. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Multiply amount by dimensionless scalar; not money squared. |
| FC-031 | `src/monetary/arithmetic/division.rs` | Checked division; exact rational or explicit quantization; zero divisor fails. |
| FC-032 | `src/monetary/conversion/exact.rs` | Lossless lexical decoding; no float intermediary. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Detect precision loss before accepting conversion. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Explicit quantum and exact residual. |
| FC-035 | `src/monetary/allocation/proportional.rs` | Delegate to single weighted allocation kernel. |
| FC-036 | `src/monetary/allocation/weighted.rs` | Nonnegative exact weights; positive sum or explicit fallback policy. |
| FC-037 | `src/monetary/allocation/remainder.rs` | Rank exact remainders; stable unique recipient key; sign applied after distribution. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Verify sum equals quantized target and preserve original quantization residual. |
| FC-039 | `src/monetary/validation/amount.rs` | Reject malformed/nonfinite input; missing distinct from zero. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Require same currency and denomination or explicit conversion evidence. |
| FC-041 | `src/monetary/validation/scale.rs` | Scale/quantum policy versioned; resource budget explicit. |

## Reference algorithm and verification

Quantize once with explicit policy; retain original minus target residual. Convert target to integer quanta. Normalize exact nonnegative rational weights to integer ratios under resource budget. For magnitude A and total W, compute quotient and remainder of A*w_i / W. Remaining quanta are nonnegative and fewer than recipient count. Distribute one each by descending remainder and stable recipient key; apply original sign. Reject empty recipients for nonzero target; all-zero weights require explicit equal-weight policy; negative weights reject. No partial success on exhaustion. Generic apportionment owner remains pending; monetary wrapper enforces currency and quantum.

Executed independent Python reference model: 13776 cases, 1–4 recipients, integer weights 0–3 excluding all-zero, targets -20 through 20. Checked conservation, sign symmetry and strict less-than-one-quantum deviation from exact share. Index tie-break represents stable input order only; production requires explicit stable keys. This is not Rust execution or proof of production correctness.

FC-404/408 benchmarks, FC-420 vectors, FC-422/433 tests require executable qualification. No new edges admitted; 187 incomplete contracts unchanged.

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
