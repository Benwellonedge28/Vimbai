<!-- Dispatch Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the dispatch reconciliation contract for Inventory `dispatch`. The planned target `src/dispatch/dispatch_reconciliation.rs` is declared in its pinned owner design, line 895.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Compare planned, dispatched, received and accepted quantities at the same cutoff; retain the discrepancy against its original line instead of balancing it as an inventory movement. Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. For dispatch reconciliation, bind current stock or source scope, exact quantity and owner evidence. Requested, observed, accepted and posted effects remain independent.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Dispatch Reconciliation
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible dispatch reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original suite case: Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Compare planned, dispatched, received and accepted quantities at the same cutoff; retain the discrepancy against its original line instead of balancing it as an inventory movement.
