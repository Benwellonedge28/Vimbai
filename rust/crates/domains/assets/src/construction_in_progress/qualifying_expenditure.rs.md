<!-- Assets qualifying expenditure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the qualifying expenditure contract for Assets `construction_in_progress`. The planned target `src/construction_in_progress/qualifying_expenditure.rs` appears in the pinned master at source line 544.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. For qualifying expenditure, bind the construction in progress record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

# Integration

~~~text
qualified cost and versioned measurement inputs
   ↓
Assets qualifying expenditure contract
   ↓
asset measurement and Accounting review
~~~

# Scalability

No semantic limit is imposed on eligible qualifying expenditure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for qualifying expenditure from another Book or owner revision. The current qualifying expenditure evidence must not qualify, even with equal values; neither record is rewritten.
