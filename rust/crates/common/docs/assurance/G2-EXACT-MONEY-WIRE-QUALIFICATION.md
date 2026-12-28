# Batch 172 — G2 exact Money and wire qualification

Fresh complete source: rust/crates/common/src/money.rs at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob b16044469561c837cd6dde8ab67bf3f6600dca05. Preserve Money(BigDecimal). No source modifications.

## Source findings and required Rust acceptance

| Source | Finding | Required acceptance |
|---|---|---|
| allocate | Uses half-even rounding instead of floor; negative leftover is decremented indefinitely in the mathematical model | Two minor units across three equal weights must terminate and conserve two units; negative target must conserve sign |
| split_evenly | Three minor units across two zero weights produces base two, spare minus one, then increments both to three | Explicit equal-weight policy must produce 2 and 1, not 3 and 3 |
| allocate | Empty weights return empty; negative weights clamp to zero | Strict interface rejects nonzero empty allocation and negative weights; legacy policy explicit |
| over, ratio_pct | Zero denominator returns zero | Strict checked division rejects zero denominator |
| Div | Delegates directly to BigDecimal division | Audit callers; checked API required for untrusted input |
| over | Fixed 34 decimal places, not significant-digit contract | Explicit precision and rounding with residual or enclosure |
| from_json, amount_of | as_f64 loses digits; fallback zero; null/missing zero | Preserve lexical decimal or reject; distinguish absent, null, invalid and zero |
| Deserialize | Number to_string route differs from from_json | Unify strict semantics before consumer cutover |
| round, to_fixed, pow10, pow | Negative scale clamped; resource cost not budgeted | Checked scale, exponent, output size and cancellation; no silent clamp in strict API |
| MoneyError | Raw input included in error | Typed errors with privacy-safe diagnostics |

## Allocation contract

Quantise once using explicit policy. Convert to signed integer quanta; allocate absolute magnitude using exact rational quotas and floor; residual is nonnegative and less than recipient count. Assign at most one extra quantum per recipient in descending fractional remainder order with stable unique recipient identity as tie-breaker; restore sign. Reject invalid weights or duplicate identities. All-zero weights require explicit policy. Legacy positional tie ordering is retained only in a compatibility adapter. Require conservation, sign symmetry, permutation invariance with stable identities, termination and budget failure without partial output.

## Wire contract

Preserve original historical bytes and edition. Strict decimal strings or lossless numeric lexemes only; no f64 intermediate. Six decimal places only where the wire schema explicitly requires them; excess precision must be rejected or quantised by explicit policy with residual. Internal Money precision is not limited to six decimals. Wire owns transport schema; Common owns exact representation; Ledger Core owns posting and historical integrity. No reverse dependency.

## Release evidence

Require Rust regression tests for the above counterexamples, signed allocations, large magnitudes, zero denominators, malformed values, missing/null distinctions, exact round trips and resource exhaustion. Verify actual serde_json feature resolution and Wire consumers before migration. Existing source tests were inspected but not executed. G2 remains open; no new dependencies or readiness promotion.
