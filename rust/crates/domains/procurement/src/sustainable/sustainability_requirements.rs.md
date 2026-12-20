<!-- Sustainability requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the sustainability requirements contract for Procurement `sustainable`. The pinned owner design declares `src/sustainable/sustainability_requirements.rs` at line 1814.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Attach sustainability requirements to the exact named sustainable boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Sustainability requirements
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible sustainability requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original named scenario: Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. Module-only assertion: Report an independently received sustainability requirement separately from a supplier’s claimed indicator; missing scope remains pending, not verified performance.
