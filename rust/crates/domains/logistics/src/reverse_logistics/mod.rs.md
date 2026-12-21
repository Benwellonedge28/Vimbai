# Ownership

This file owns the reverse logistics module surface contract for Logistics `reverse_logistics`. The planned target `src/reverse_logistics/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1629.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Separate anomaly, verified discrepancy, independent contract/insurance decision, return authorization and approved disposition. No live actions, intrusive tracking, hazardous handling instructions, financial claim execution or autonomous escalation. Expose the mapped child interfaces: `collection_request.rs`, `completion.rs`, `customer_return.rs`, `disposition/`, `inspection_reference.rs`, `recall_coordination.rs`, `reconciliation.rs`, `return_authorisation_reference.rs`, `return_condition.rs`, `return_destination.rs`, `return_requirement.rs`, `return_shipment.rs`, `reusable_packaging_return.rs`, `supplier_return.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Trace each return to its original cargo and accepted outbound record rather than same-item references.

# Integration

```text
qualified discrepancy observations and current case decisions
   ↓
reverse logistics module surface
   ↓
supervised exception and return review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible reverse logistics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `DispositionUnverified`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExceptionId`, `ConsignmentRef`, `OriginalLegId`, `SourceEvidence`, `Quantity`, `ClaimRef`, `DispositionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two same-SKU packages have different outbound IDs. Accept return for first only, preserving second package's original open state.

Original acceptance context: Apply [Q](../../LOGISTICS-ACCEPTANCE-161.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
