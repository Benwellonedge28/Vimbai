# Monetary consumer qualification — Batch 52

Status: proposed design; source evidence is pinned to a8b5ac33941a5a008718c45c6771f0d78de503d3. No executable qualification performed. Preserve existing FC/CO/DA/OVL registers.

## Evidence register

| Source relative to rust/crates | Git blob | Observed surface |
|---|---|---|
| common/src/money.rs | b16044469561c837cd6dde8ab67bf3f6600dca05 | Money(BigDecimal), from_json, from_f64_shortest, to_f64_lossy, amount_of, allocation |
| common/src/fx.rs | dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18 | Rate, RateTable, in_force, latest, difference, restated |
| common/src/numbers.rs | 527a3822d8574b88cd0b90a815371336839bcd29 | round_dp, money, python_float |
| domains/accounting/src/lib.rs | 9ced1b51e9b70aa22997e1c3e1d716e12a691cce | entry point only; symbol-level usage unresolved |
| calculations/treasury_fx/src/lib.rs | 2fb690a8709349a85b7c183dec631719e8a5a68e | re-exports Money and normal pricing functions |
| adapters/wire/src/lib.rs | a9b70b2c84c8317c9d5afeea17762cf2a43eea89 | floats_from_strings and floats_from_strings_except |

Evidence limited to retrieved declarations and selected lines; no claim of complete call graph.

## MC-01 — Exact ingress
Owner: Common Money representation; Wire owns transport schema. Parse original decimal lexical representation before any binary conversion. Reject malformed, nonfinite or out-of-policy values with typed errors. Missing and explicit zero remain distinct. Legacy numeric inputs require explicit compatibility policy. Acceptance: adjacent integers above 2^53 remain distinct, decimal 0.1 and long fractional inputs survive permitted round trips, invalid input cannot become zero. Anchor OVL-184.

## MC-02 — Approximation isolation
Owner: Common numeric boundary. Approximate analytics may consume explicitly labelled conversions; authoritative journal inputs must not use lossy conversions. Overflow and nonfinite results must be observable errors at authoritative boundaries. Acceptance: inspect all call sites; prove no approximate value reaches posting without explicit validated quantisation and policy evidence. Anchor OVL-082, OVL-168.

## MC-03 — Rounding compatibility
Owner: Common arithmetic; Accounting supplies recognition policy. Keep legacy Python-compatible helpers isolated until consumer parity tests pass. Explicit scale, rounding mode and residual allocation required for monetary results. Six-decimal journal boundary is not universal storage precision. Acceptance: signed ties, negative zero, allocation conservation and large magnitude vectors; no silent fallback. Anchor OVL-184.

## MC-04 — FX provenance
Owner: existing common::fx calculation authority; market observations are not posting approval. Preserve currency direction, rate source, effective date, selected revision and approval evidence. Reject missing or ambiguous applicable rates; never silently use latest for historical replay. Acceptance: historical replay after new quote, inverse direction, conflicting observations, missing approved rate. Anchor OVL-052, OVL-200.

## MC-05 — Wire compatibility
Owner: Wire adapter. Enumerate monetary fields by schema, not by heuristic string parsing. Keep authoritative decimals exact; qualify legacy approximate response fields separately. Acceptance: nested monetary fields, arrays, unknown fields, large numbers and historical journal serialization golden vectors. Anchor OVL-184.

## MC-06 — Consumer migration
Owner: Common maintainers coordinate with consumers; no changes to Ledger Core in this design batch. Inventory imports and transitive re-exports, classify each call as exact or approximate, add compatibility tests before migration, then qualify replacements and remove obsolete helpers only after all consumers pass. Roll back on changed historical hashes, unexplained financial differences or public API regressions. Treasury pricing re-exports remain compatible pending qualification. Accounting call sites still require inspection. Anchor OVL-205.

## Release gate
All six contracts require source-level call-site evidence, independent vectors, cross-platform replay and workspace tests. Resource exhaustion must fail explicitly, not coerce values. No D4 claim until evidence exists. Proposed anchors require full register-level review; no new OVL identifiers assigned.


## Batch 102 monetary closure

See Common `assurance/MONETARY-ARITHMETIC-ALLOCATION-CLOSURE.md` for FC-024–041 refinements and 13776 independent Python reference allocation cases. Rust implementation remains unverified; no contract promotion or dependency admission.
