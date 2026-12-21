<!-- Trade Restrictions Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the trade restrictions reference contract for Procurement `international`. The pinned owner design declares `src/international/trade_restrictions_reference.rs` at line 1717.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Keep trade restrictions reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence.

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Trade Restrictions Reference evidence boundary
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible trade restrictions reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. At the trade restrictions reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Keep trade restrictions reference scoped to its issuer, original recorded purpose and revision. Compare the independent source result, not an inferred write.
