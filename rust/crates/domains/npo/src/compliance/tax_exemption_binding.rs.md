<!-- Tax Exemption Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax exemption binding contract for Npo `compliance`. The pinned owner design declares `src/compliance/tax_exemption_binding.rs` at line 1863.

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. For tax exemption binding, pin the compliance record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

# Integration

~~~text
qualified outcomes, reporting framework and reviewed evidence
   ↓
Tax Exemption Binding evidence boundary
   ↓
authorized stakeholders and oversight review
~~~

# Scalability

No semantic limit is imposed on eligible tax exemption binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientObservation`, `UnapprovedDisclosure`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `indicator_edition`, `cohort_cutoff`, `observed_result_ref`, `report_revision`, `publication_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance. At the tax exemption binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For tax exemption binding, pin the compliance record, scope and business-effective interval. Compare source result, not an inferred write.
