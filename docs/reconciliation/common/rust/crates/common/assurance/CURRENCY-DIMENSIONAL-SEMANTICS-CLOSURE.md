# Batch 105 — Currency and dimensional semantics closure

Design-only; pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh inspection: currencies.rs blob 13388348dddf5744e8a45cab3c223aea784210bc (complete returned source); iso_currencies.rs blob c16034b4a11abc8c199742f77ce7c98422919e23 (first 10,000 characters only). Currency validation rejects unknown codes, but decimal_places defaults to two; written inherits fallback. converted validates positive rate, preserves same-code amount, otherwise rounds target minor units immediately. same compares unvalidated strings. Static catalogue has code, name, minor_units only; no edition/provenance in the inspected struct. Global completeness and current legal status not established. No Units source inspected this batch.

## Individual dispositions (proposed, not verified)

| Contract | Registered path | Required semantics |
|---|---|---|
| FC-157 | `src/currency/compatibility/legacy.rs` | Legacy facade: preserve validated callers; reject unknown codes on authoritative path |
| FC-158 | `src/currency/compatibility/mod.rs` | Compatibility assembly: no second currency type |
| FC-159 | `src/currency/conversion/mod.rs` | Conversion assembly: separate rate selection from arithmetic |
| FC-160 | `src/currency/conversion/rates.rs` | Directed rate: positive exact rational, source and target edition; reciprocal explicit |
| FC-161 | `src/currency/conversion/redenomination.rs` | Redenomination: immutable legal relationship and effective interval; not market FX |
| FC-162 | `src/currency/conversion/rounding.rs` | Quantization: explicit quantum, rounding and residual; no implicit two places |
| FC-163 | `src/currency/denomination/mod.rs` | Denomination assembly: distinguish accounting and cash quantum |
| FC-164 | `src/currency/denomination/subdivision.rs` | Subdivision: exact rational quantum, unknown distinct from zero |
| FC-165 | `src/currency/identity/mod.rs` | Identity assembly: namespaced stable currency identity |
| FC-166 | `src/currency/identity/registry.rs` | Registry: immutable editions, provenance, historical lookup and ambiguity |
| FC-167 | `src/currency/mod.rs` | Currency facade: export canonical types only |
| FC-168 | `src/units/conversion/affine.rs` | Affine: absolute temperature offset; differences use linear factor |
| FC-169 | `src/units/conversion/contextual.rs` | Contextual: require dated density or package evidence and compatible dimensions |
| FC-170 | `src/units/conversion/linear.rs` | Linear: exact rational factor, inverse and composition |
| FC-171 | `src/units/conversion/mod.rs` | Conversion assembly: distinguish linear, affine and contextual paths |
| FC-172 | `src/units/dimensions/algebra.rs` | Algebra: dimension exponents and semantic kinds; reject incompatible addition |
| FC-173 | `src/units/dimensions/mod.rs` | Dimension assembly: canonical dimension identity |
| FC-174 | `src/units/identity/mod.rs` | Unit identity: namespace and immutable definition |
| FC-175 | `src/units/identity/registry.rs` | Registry: versioned unit definitions, conflicts explicit |
| FC-176 | `src/units/mod.rs` | Units facade: no monetary or inventory authority |
| FC-177 | `src/units/quantities/allocation.rs` | Allocation: reuse signed integer remainder kernel, explicit quantum and tie order |
| FC-178 | `src/units/quantities/mod.rs` | Quantity assembly: exact magnitude plus unit edition and semantic kind |

## Cross-boundary contract
Money remains authoritative exact magnitude; Currency qualifies denomination and rate direction; Market Data supplies observations; Accounting selects recognition policy; Ledger Core commits records. Units owns physical dimensions and semantic kinds, not stock or costing. Catalogue owns package definitions; contextual conversion consumes evidence without inventing density. Internationalisation owns presentation. Preserve legacy same-currency identity behaviour only for validated identical editions; reject conflicting supplied rate on canonical path. Quantize only at declared boundary; retain exact pre-quantized result and residual. Six-decimal wire policy is distinct from currency minor units and internal precision. No historical bytes rewritten. Unknown, missing, stale, conflicting and unsupported evidence are distinct. Resource exhaustion returns typed incomplete, never partial authoritative success.

## Reference checks
Executed 1206 exact Fraction round trips: 201 signed integers, four linear factors and two affine offsets with factor 9/5. Also checked 2 L × 0.8 kg/L = 1.6 kg and 40 × 24 × 0.75 L = 720 L. These are reference algebra checks, not Rust tests. Further required vectors: unknown currency rejects; same code different edition not automatically equivalent; 1.25 reciprocal 0.8; nonpositive rate rejects; 0 Celsius = 273.15 K; temperature difference 1 Celsius = 1 K; incompatible dimensions reject; missing density unavailable; conflicting paths ambiguous; signed allocation conserves quantum; stale offline edition explicit. No dependency edges admitted, no contract status promotion. Existing 187 incomplete contracts and 573 provisional edges retained.
