# Commodity reference semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A commodity reference binds issuer namespace, stable identity and immutable edition. Grade specifications contain typed measurable predicates, method and unit; unknown quality is unresolved. Delivery basis binds location and period, not proof of fulfillment. Gross, net, wet and dry quantities remain distinct; conversion requires measured contextual evidence. A quote basis binds grade, delivery, quantity unit and currency; Market Data owns observations and Valuation owns measurement. Historical aliases return candidates rather than first-match selection. Offline snapshots retain provenance and validity. Acceptance: reused code, revised grade, missing moisture, incompatible quantity basis and differing delivery locations. Inventory and Accounting retain operational and recognition authority.


## Batch 67 — Reference lifecycle reconciliation

Commodity grades and measurement conventions retain issuer, edition and applicability.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.

## Batch 114 — Commodities and contextual measurement interface closure

Fresh evidence: `rust/crates/common/commodities/COMMODITIES-DESIGN.md`, blob `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters. Original design reports historical inventory Purchase/Sale f64 quantities and prices without independent commodity, grade or unit fields, at historical commit `f54657152668fa897240979147a642a45b78ade8`. No fresh inventory implementation inspection. Preserve inventory ownership and use typed references.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-253 | `src/commodities/delivery/mod.rs` | Expose delivery reference types only; no logistics execution. |
| FC-254 | `src/commodities/delivery/reference.rs` | Bind location, delivery window, specification and terms revision; distinguish location from jurisdiction. |
| FC-255 | `src/commodities/grades/mod.rs` | Expose grade and specification references without fixed grade enumeration. |
| FC-256 | `src/commodities/grades/specifications.rs` | Validate typed property constraints, measurement basis and inclusive/exclusive boundaries; missing required property is unknown. |
| FC-257 | `src/commodities/history/mapping.rs` | Map historical specifications directionally with evidence; never infer equivalence from labels. |
| FC-258 | `src/commodities/history/mod.rs` | Expose immutable revision and mapping contracts. |
| FC-259 | `src/commodities/identity/mod.rs` | Expose namespaced commodity identity independent of grade, lot and instrument. |
| FC-260 | `src/commodities/identity/registry.rs` | Validate registry identity collisions and immutable revisions; no storage ownership. |
| FC-261 | `src/commodities/mod.rs` | Facade exposes reference semantics, not holdings, prices or valuation. |
| FC-262 | `src/commodities/pricing/mod.rs` | Expose quotation compatibility contracts, not market acquisition. |
| FC-263 | `src/commodities/pricing/reference.rs` | Bind quote reference to grade, delivery basis, currency and denominator unit; reject incompatible references. |
| FC-264 | `src/commodities/quality/evidence.rs` | Bind assay evidence to lot, sample, method, uncertainty and recorded cutoff; distinguish missing from failed quality. |
| FC-265 | `src/commodities/quality/mod.rs` | Expose quality evidence and assessment types; no laboratory execution. |
| FC-266 | `src/commodities/quantity/basis.rs` | Define wet/dry and purity bases with typed contextual evidence; delegate arithmetic to Units/numerical foundation. |
| FC-267 | `src/commodities/quantity/mod.rs` | Expose quantity basis contracts without duplicating Units conversions. |

### Contextual measurement contract

Commodity identity is distinct from lot identity, grade, specification revision, quantity, quote and valuation. For wet-basis moisture fraction w in [0,1], dry mass = wet mass × (1-w). Inverse requires w < 1; dry-basis moisture is a different ratio and must not be substituted. Purity requires a specified denominator and assay method. For 1000 kg wet at 12% wet-basis moisture, dry mass is 880 kg; at 10% target moisture, equivalent wet mass is 880/0.9 kg assuming unchanged dry matter. This is a measurement equivalence, not an inventory movement or commercial settlement. No assumed density, moisture, purity or grade. Preserve uncertainty, sample representativeness, time and source; uncertain grade boundary returns indeterminate. Quote compatibility requires commodity/specification, unit, currency, delivery basis, location and time; conversion requires qualified evidence. Classification owns generic taxonomy; Units owns quantity arithmetic; Market Data owns observations; Valuation owns measurement models; Inventory owns holdings; Accounting owns recognition; Ledger Core commits records. No new dependency edges.

### Verification and pending acceptance

Executed 2,020 exact Fraction reference cases: 101 nonnegative integer wet masses (0–100), 20 moisture fractions (0–95% in steps of 5%). Each verifies conservation and inverse recovery. All passed; not Rust tests, assay validation or commercial equivalence verification. Pending acceptance: reject invalid fractions, inverse at 100%, missing basis, incompatible dimensions, conflicting grades, uncertain boundary, stale assay, missing historical specification, unsupported quote basis, unauthorized update, resource exhaustion. Preserve all 187 incomplete prerequisite statuses. FC-449–451 remain registered specification/vector/test anchors, not executed production tests.
