# Ownership

This file owns the stock release contract for Inventory `dispatch`. The planned target `src/dispatch/stock_release.rs` appears in the [pinned master](../../INVENTORY-DESIGN.md) at source line 892.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Carry stock release as an explicit typed record of the dispatch boundary, retaining its evidence status and original subject.

# Integration

```text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
stock release
   ↓
Inventory movements and review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible stock release work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L892) declares this planned module, not an active implementation. Extend [C](../../INVENTORY-ACCEPTANCE-160.md#c) using isolated synthetic fixtures only.

Ten ordered, nine released/dispatched, eight arrived and seven accepted are distinct. Release only qualifies exact nine and original dispatch receipt, never inbound acceptance or posting.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
