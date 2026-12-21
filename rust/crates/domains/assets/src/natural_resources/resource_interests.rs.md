<!-- Assets resource interests contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource interests contract for Assets `natural_resources`. The planned target `src/natural_resources/resource_interests.rs` appears in the pinned master at source line 556.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Keep computed schedule distinct from authoritative accounting or book closure. Preserve exact amount and basis lineage, residual rules and superseding revisions. For resource interests, pin scoped original identity and approved edition/effective interval. Do not infer authority, changes of title or Book access from a relationship alone.

# Integration

~~~text
qualified cost and versioned measurement inputs
   ↓
Assets resource interests contract
   ↓
asset measurement and Accounting review
~~~

# Scalability

No semantic limit is imposed on eligible resource interests work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisUnqualified`, `PeriodMismatch`, `ValuationMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `measurement_edition`, `period_id`, `carrying_basis`, `exact_money`, `method_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped resource interests evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
