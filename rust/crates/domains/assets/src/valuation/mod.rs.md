<!-- Src Valuation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src valuation module surface and declared child composition, including `assumptions.rs`, `evidence.rs`, `hierarchy.rs`, `independent_appraisal.rs`, `sensitivity.rs`, `uncertainty.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_review.rs`. The pinned owner design declares `src/valuation/mod.rs` at line 318.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. Expose the mapped local interfaces: `approaches/`, `assumptions.rs`, `evidence.rs`, `hierarchy.rs`, `independent_appraisal.rs`, `models/`, `sensitivity.rs`, `uncertainty.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_review.rs`. Importing the module commits nothing and changes no authority. Keep the previously verified interfaces `assumptions.rs`, `evidence.rs`, `hierarchy.rs`, `independent_appraisal.rs`, `sensitivity.rs`, `uncertainty.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_review.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified cost and versioned measurement inputs
   ↓
Src Valuation composition boundary
   ↓
asset measurement and Accounting review
~~~

# Scalability

No semantic limit is imposed on eligible valuation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized. Exercise the composition with the verified neighboring interfaces `assumptions.rs`, `evidence.rs`, `hierarchy.rs`, `independent_appraisal.rs`, `sensitivity.rs`, `uncertainty.rs`, `valuation_request.rs`, `valuation_result.rs`, `valuation_review.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
