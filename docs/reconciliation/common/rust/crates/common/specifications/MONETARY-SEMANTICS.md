# Monetary semantics

Proposed normative design. Controls FC-024–041, CO-02/03 and DA-01/04/05/09–11. Common owns the single Money representation and exact monetary primitives; ledger-core owns journal invariants and commitment semantics.

## Value and identity
Money is the canonical exact decimal amount representation. A currency-tagged amount binds that value to a stable currency identity, not merely a display code. Currency reference data includes version, validity, denomination and subdivision evidence. Historical, current, future, non-ISO and nondecimal subdivision systems must be representable without a fixed internal scale. Nonterminating subdivision values use exact rational intermediates until explicit conversion is possible. Do not infer an unknown currency or silently substitute another.

## Operations
Addition, subtraction and comparison require compatible currency identities. Scalar multiplication and division preserve currency; division of compatible amounts yields a dimensionless ratio. Negative values are valid generic Money; ledger-side restrictions belong to ledger-core. Cross-currency conversion requires supplied oriented rate, effective date, source and applicable policy; rate selection and posting authority remain external. Exact conversion precedes explicit quantization; retain original amount, rate, result and residual evidence.

## Allocation
Given amount A and nonnegative weights with positive sum, compute exact shares A*w_i/sum(w). For a quantized allocation, require A to be representable in the declared quantum or return an explicit unallocated residual under an approved policy. Distribute remaining quantum units using deterministic residual ranking and stable unique recipient keys. Negative allocations use sign-symmetric treatment under the declared policy. Zero weights receive zero. Verify exact sum of allocated amounts plus any explicitly retained residual equals A. Reject duplicate keys, invalid weights and infeasible quantum; no silent write-off.

## Boundaries and historical compatibility
Internal values have no fixed two- or six-place scale. The existing six-decimal journal interchange rule remains controlling until formally amended: reject nonzero excess fractional digits at that boundary; lossless trailing-zero normalization is permitted only by the applicable format. Quantization is a separate authorized operation, not automatic posting repair. Preserve original historical bytes, identity, denomination, rounding policy and version. No float fallback, silent truncation or default zero. Resource exhaustion is a typed failure, not a monetary ceiling.

## Acceptance vectors
| Case | Required result |
|---|---|
| USD 1 + EUR 1 | incompatible currency failure |
| 0.0000001 internally | exact value retained |
| 0.0000001 at six-place journal boundary | rejection |
| 0.01 split among three equal weights, quantum 0.01 | one stable recipient gets 0.01; others zero |
| -0.01 same allocation | sign-symmetric conserved result |
| 1/3 monetary scalar division | exact rational intermediate |
| all weights zero | invalid allocation |
| reused historical currency code | distinct identities |
| missing exchange rate | explicit failure |

Conformance requires permutation invariance by recipient key, exact conservation, historical replay, currency incompatibility rejection and boundary tests. No ledger posting, authorization, database writes or market observation selection is implemented by this specification.


## Batch 65 — collective numerical qualification
NC-01–12 in `assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md` extend existing exact numerical and monetary contracts with checked division, precision propagation, resource admission, specialist ownership and independent acceptance vectors. Existing Money remains canonical; legacy zero and float fallbacks require explicit migration. No implementation or D4 evidence; no new dependency edges.


## Batch 68 — Interoperability
IC-02 requires exact decimal interchange, distinct scale evidence and rejection at the six-place journal boundary rather than implicit rounding. See `assurance/INTEROPERABILITY-QUALIFICATION.md` (relative to Common root).


## Batch 72 policy qualification
CP-02 separates display, calculation and journal precision; unknown currency must not default. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.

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
