# Ownership

This file owns the loading confirmation contract for Inventory `dispatch`. The planned target `src/dispatch/loading_confirmation.rs` appears in the [pinned master](../../INVENTORY-DESIGN.md) at source line 891.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Carry loading confirmation as an explicit typed record of the dispatch boundary, retaining its evidence status and original subject.

# Integration

```text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
loading confirmation
   ↓
Inventory movements and review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible loading confirmation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../INVENTORY-ACCEPTANCE-160.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L891). This file documents a planned module, not current runtime behavior. Extend [C](../../INVENTORY-ACCEPTANCE-160.md#c) with an isolated synthetic fixture:

A qualified loading confirmation references the original nine units. Even if eight later arrive and seven are accepted, loading does not write receipt or owned stock.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
