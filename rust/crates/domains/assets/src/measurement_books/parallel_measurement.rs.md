<!-- Assets parallel measurement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the parallel measurement contract for Assets `measurement_books`. The planned target `src/measurement_books/parallel_measurement.rs` appears in the pinned master at source line 656.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. For parallel measurement, pin method, inputs, exact units, cutoff and provenance. Keep observed facts, assumptions and calculations distinct, and reject missing or incompatible inputs.

# Integration

~~~text
qualified cost and versioned measurement inputs
   ↓
Assets parallel measurement contract
   ↓
asset measurement and Accounting review
~~~

# Scalability

No semantic limit is imposed on eligible parallel measurement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for parallel measurement from another Book or owner revision. The current parallel measurement evidence must not qualify, even with equal values; neither record is rewritten.
