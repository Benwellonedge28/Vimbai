<!-- Procurement lifecycle cost reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the lifecycle cost reference contract for Procurement `sustainable`. The planned target `src/sustainable/lifecycle_cost_reference.rs` appears in the pinned master at source line 1818.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Carry lifecycle cost reference with exact qualified currency/units, calculation basis and owner edition. Unknown or incompatible basis cannot be interpreted as an observed zero

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Procurement lifecycle cost reference contract
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible lifecycle cost reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. Check the archived lifecycle cost reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
