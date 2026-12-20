<!-- Inventory repackaging verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the repackaging verification contract for Inventory `composition/repackaging`. The planned target `src/composition/repackaging/repackaging_verification.rs` appears in the pinned master at source line 1353.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Planned, dispatched, received, accepted, quarantined, in-transit and posted remain separate. Movement quantities and paired legs reconcile at the owner’s cutoff. Production complete does not give stock availability until Inventory acceptance. Link qualified repackaging verification to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
qualified purchase, dispatch, manufacturing and acceptance evidence
   ↓
Inventory repackaging verification contract
   ↓
Inventory movements and review
~~~

# Scalability

No semantic limit is imposed on eligible repackaging verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MovementIncomplete`, `QuantityMismatch`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MovementId`, `StockItemId`, `SourceLocation`, `DestinationLocation`, `OwnerRef`, `Quantity`, `Unit`, `AcceptedEvidence`, `OperationId`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Ten ordered, nine dispatched, eight arrived, seven accepted. Keep all quantities distinct and one received but not accepted; do not create 10 on-hand units or any ledger posting. Verify the repackaging verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
