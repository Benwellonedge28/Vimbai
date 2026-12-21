# Ownership

This file owns the exceptions / detection module surface contract for Logistics `exceptions/detection`. The planned target `src/exceptions/detection/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at pinned source line 1863.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Expose the mapped child interfaces: `capacity_shortage.rs`, `delay.rs`, `failed_delivery.rs`, `missed_collection.rs`, `missed_connection.rs`, `missing_documents.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Attach exception to the observed event and uncertainty rather than changing transport status.

# Integration

```text
qualified discrepancy observations and current case decisions
   ↓
exceptions / detection module surface
   ↓
supervised exception and return review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible exceptions / detection module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Expected quantity 8 and observed quantity 7 surface a discrepancy of one; no rejected or lost status from arithmetic alone.

Original acceptance context: Apply [Q](../../../LOGISTICS-ACCEPTANCE-161.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
