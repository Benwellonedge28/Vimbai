# Ownership

This file owns the composition / disassembly module surface contract for Inventory `composition/disassembly`. The planned target `src/composition/disassembly/mod.rs` appears in the [pinned master](../../../INVENTORY-DESIGN.md) at pinned source line 1343.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Expose these mapped children: `component_recovery.rs`, `disassembly_reconciliation.rs`, `disassembly_request.rs`. Module load is inert and cannot alter stock, offer or approval.

Disassembly links accepted component counts to the exact parent and recipe revision; a partial output is not a complete recovery.

# Integration

```text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
composition / disassembly module surface
   ↓
Inventory movements and review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible composition / disassembly module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Expect two parts from one display unit while accepting only one. One accepted output and one discrepancy remain without duplicated quantity on replay.

Original acceptance context: Apply [C](../../../INVENTORY-ACCEPTANCE-160.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
