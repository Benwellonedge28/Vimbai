# Portable conformance contract

Status: proposed normative design. Independent verification of Common primitives and specialists; not ledger commitment verification. No executable test results are asserted.

## PC-01 — Vector envelope
Each versioned dataset declares schema edition, component, algorithm/convention edition, case IDs, provenance and digest of exact bytes. Cases specify inputs, expected typed outcome, exact value or certified interval, and required evidence. Decimal and integer values use strings; rational values use numerator/denominator strings with nonzero denominator. Preserve historical lexical bytes separately from normalized numeric values. Unknown versions fail closed.

## PC-02 — Independent oracle
Derive exact expected values by integer/rational identities or independently reviewed calculations. Approximate expected intervals require documented mathematical justification; the implementation under test cannot generate its own oracle. Record reference method and reviewer evidence. Compare exact values mathematically and canonical encodings byte-for-byte. An approximation passes only if its claimed bounds meet the prescribed error contract.

## PC-03 — Harness ownership
Root conformance harness owns foundational cases; specialist harness explicitly registers each of sixteen specialist test modules once. Cross-component harness tests composition rather than repeating unit tests. Inventory and manifest coverage must detect missing, duplicate and unknown cases. Cargo discovery, module inclusion and target configuration are checked separately. No skipped test counts as a pass.

## PC-04 — Portable execution
Run the same pinned vectors offline on supported native and mobile targets and any approved WASM target. Record compiler, dependency lock digest, target, feature set, reference-data editions and vector digest. No locale, wall clock, network, platform floating-point behavior or unspecified iteration order may affect canonical results. Seeded sampling pins algorithm, seed and stream assignment; statistical validation is distinct from deterministic replay.

## PC-05 — Negative and metamorphic tests
Check malformed input, missing evidence, incompatible currency/dimension, overflow, unsupported edition, cancellation and resource exhaustion. Verify exact addition associativity, allocation conservation, conversion round trips when invertible, partitioned accumulation equivalence, canonical encode/decode identity and historical reproduction. Do not assume rounded or approximate operations are associative.

## PC-06 — Historical compatibility
Retain original vector bytes and expected historical outcomes. New formats get new editions and explicit migration vectors. Test legacy facades against qualified historical signatures and outcomes; a changed financial meaning requires approval, not a rewritten oracle. Ledger-core owns its own commitment schemas and verification vectors.

## PC-07 — Evidence and gating
A run reports per-case pass/fail/unsupported/not-run, expected and actual typed outcomes, safe diagnostics and manifest coverage. Unsupported or missing required cases block qualification. Benchmarks assert correctness before timing and report configurable input size, precision, resource use and environment; no arbitrary performance threshold is invented. D4 requires actual evidence, not document coverage.

## PC-08 — Minimum reference cases
| Case | Expected |
|---|---|
| Decimal 0.1 + 0.2 | Exact 0.3 |
| Rational 1/3 + 2/3 | Exact 1 |
| Half-even -2.5 at unit quantum | -2 |
| USD plus EUR | Incompatible currency |
| ACT/365F one day | 1/365 |
| Gregorian 1900-02-29 | Invalid date |
| Probability mass 1/3 + 2/3 | Exact 1 |
| Missing market fixing | Missing evidence |
| Unknown encoding edition | Unsupported |
| Interrupted stream | No completed result |

## PC-09 — Release qualification
Require manifest completeness, independent oracle review, positive/negative/property cases, historical fixtures, cross-target results and reproducible build evidence. Record failures without suppressing them. Test vectors and executable harnesses remain planned candidates until implemented and run. This specification does not authorize repository modifications.


## Batch 57 — Testing and verification

TV-01–TV-12 in `common/rust/crates/common/assurance/TESTING-VERIFICATION-QUALIFICATION.md` extend PC-01–09 with concrete source-linked acceptance cases, evidence and ownership. Existing registers and historical fixtures remain controlling. No executable results or exact OVL/FC mapping are asserted.


## Batch 68 — Interoperability
IC-06/07/12 require independent language implementations, target evidence and negative byte vectors; missing cases block release. See `assurance/INTEROPERABILITY-QUALIFICATION.md` (relative to Common root).


## Batch 69 scalability reconciliation

Add chunk-boundary, partition-permutation, constrained-memory and cancellation vectors; performance evidence must record target and dataset digest. See SP-02–12.


## Batch 74 — build and release qualification

BR-05/08/11 require target-executed vectors, network-disabled replay and consumer compatibility; compile-only is insufficient. See assurance/BUILD-RELEASE-QUALIFICATION.md.


## Batch 174 — G4 specialist qualification

See `assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md`: 16 specialist triplets (48 canonical paths), 96 original prerequisite rows and 48 proposed positive/negative/metamorphic cases. All not run; G4 open. No fresh source inspection or dependency admission.
