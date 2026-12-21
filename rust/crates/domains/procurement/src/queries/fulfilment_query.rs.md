<!-- Procurement fulfilment query contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the fulfilment query contract for Procurement `queries`. The planned target `src/queries/fulfilment_query.rs` appears in the pinned master at source line 2253.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. For fulfilment query use original scoped line/consignment and exact quantity. Arrival, custody, accepted stock and posted costs require separate owner evidence

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Procurement fulfilment query contract
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible fulfilment query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. Check the archived fulfilment query invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
