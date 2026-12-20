<!-- Taxation property measurement base contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the property measurement base contract for Taxation `bases/nonmonetary`. The planned target `src/bases/nonmonetary/property_measurement_base.rs` appears in the pinned master at source line 920.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. For property measurement base, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

# Integration

~~~text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
Taxation property measurement base contract
   ↓
exact tax determination and review
~~~

# Scalability

No semantic limit is imposed on eligible property measurement base work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Synthetic tax base USD 100, approved fixture rate 0.10 yields USD 10 candidate; missing rate produces UnknownRate, not 0. An explicitly approved zero rate remains a separate outcome. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for property measurement base from another Book or owner revision. The current property measurement base evidence must not qualify, even with equal values; neither record is rewritten.
