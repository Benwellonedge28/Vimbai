# Ownership

This file owns the export requirements contract for Procurement `international`. The planned target `src/international/export_requirements.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 1716.


Exact planned placement: [pinned master](../../PROCUREMENT-DESIGN.md) at source line 1716; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Attach export requirements to the exact named international boundary, keeping claimed, accepted and independently verified status separate.

Reconciliation rule: Store opaque externally supplied requirement document references and document revisions independently from verified applicability or compliance; never infer legal obligations.

# Integration

```text
qualified purchase, supplier and dispute records
   ↓
export requirements
   ↓
reviewable procurement performance and case views
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible export requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Record office paper export document reference E1 revision 2; supply an obsolete applicability review for revision 1 and assert revision 2 remains unreviewed, with no compliance assertion.

Apply [E](../../PROCUREMENT-ACCEPTANCE-161.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
