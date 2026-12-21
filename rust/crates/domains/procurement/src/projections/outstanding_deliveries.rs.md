<!-- Procurement outstanding deliveries contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the outstanding deliveries contract for Procurement `projections`. The planned target `src/projections/outstanding_deliveries.rs` appears in the pinned master at source line 2270.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live communications, procurement execution or stock/financial effects.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Attach outstanding deliveries to the exact named projections boundary, keeping claimed, accepted and independently verified status separate

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Procurement outstanding deliveries contract
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible outstanding deliveries work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. Check the outstanding deliveries boundary against the named owner proof.
