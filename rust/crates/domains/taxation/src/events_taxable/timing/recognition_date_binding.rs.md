<!-- Taxation recognition date binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recognition date binding contract for Taxation `events_taxable/timing`. The planned target `src/events_taxable/timing/recognition_date_binding.rs` appears in the pinned master at source line 883.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. Attach recognition date binding to the exact events taxable / timing record, retain source edition and distinguish observation, approval and independent evidence.

# Integration

~~~text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
Taxation recognition date binding contract
   ↓
exact tax determination and review
~~~

# Scalability

No semantic limit is imposed on eligible recognition date binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Synthetic tax base USD 100, approved fixture rate 0.10 yields USD 10 candidate; missing rate produces UnknownRate, not 0. An explicitly approved zero rate remains a separate outcome. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Keep the numeric values equal but substitute the scoped recognition date binding evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
