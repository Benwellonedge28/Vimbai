# Ownership

This file owns the reverse logistics / disposition module surface contract for Logistics `reverse_logistics/disposition`. The planned target `src/reverse_logistics/disposition/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at pinned source line 1638.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Expose the mapped child interfaces: `disposal_request.rs`, `recycling_request.rs`, `refurbishment_request.rs`, `repair_request.rs`, `restocking_request.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Retain return disposition proposals separately from accepted state and historical outbound evidence.

# Integration

```text
qualified discrepancy observations and current case decisions
   ↓
reverse logistics / disposition module surface
   ↓
supervised exception and return review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible reverse logistics / disposition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One box return is staged as inspect, not restocked. Original outbound delivery remains unchanged and no stock release occurs.

Original acceptance context: Apply [Q](../../../LOGISTICS-ACCEPTANCE-161.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
