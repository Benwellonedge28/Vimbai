# Ownership

This file owns the recycled material requirements contract for Procurement `sustainable`. The planned target `src/sustainable/recycled_material_requirements.rs` appears in the [pinned master](../../PROCUREMENT-DESIGN.md) at source line 1821.

Exact planned placement: [pinned master](../../PROCUREMENT-DESIGN.md) at source line 1821; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Attach recycled material requirements to the exact named sustainable boundary, keeping claimed, accepted and independently verified status separate.

Reconciliation rule: Keep externally supplied recycled-content requirement document edition and independently supplied review reference as metadata, with no material/production instructions.

# Integration

```text
qualified purchase, supplier and dispute records
   ↓
recycled material requirements
   ↓
reviewable procurement performance and case views
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible recycled material requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A mock office-paper purchase draft references requirement R2 and no review record; preserve R2 and review missing.

Apply [E](../../PROCUREMENT-ACCEPTANCE-161.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
