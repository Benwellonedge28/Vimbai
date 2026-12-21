# Ownership

This file owns the cross border supplier contract for Procurement `international`. The planned target `src/international/cross_border_supplier.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 1707.


Exact planned placement: [pinned master](../../PROCUREMENT-DESIGN.md) at source line 1707; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Qualify cross border supplier with current authority, independently approved criteria and exact revision. A proposal or ranking cannot create an award, order or new access.

Reconciliation rule: A supplier record retains the declared location and source revision separately from independently reviewed supplier details; a location label is neither verified legal status nor an award.

# Integration

```text
qualified purchase, supplier and dispute records
   ↓
cross border supplier
   ↓
reviewable procurement performance and case views
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible cross border supplier work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Create foreign office-paper supplier S at revision 1 with a declared country and no independent review; verify the country remains declared and no award or legal classification exists.

Apply [E](../../PROCUREMENT-ACCEPTANCE-161.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
