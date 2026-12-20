<!-- Inventory replenishment reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the replenishment reconciliation contract for Inventory `replenishment/execution`. The planned target `src/replenishment/execution/replenishment_reconciliation.rs` appears in the pinned master at source line 1534.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Physical, eligible, reserved, third-party and financially owned stock remain distinct. Reserve against exact scope and current revision atomically; a suggestion or replenishment plan cannot decrease availability until accepted under authorized policy. For replenishment reconciliation, reconcile exact original references and amounts by cutoff; mismatched linkage or unexplained residual remains independently visible.

# Integration

~~~text
qualified stock snapshot and eligible request
   ↓
Inventory replenishment reconciliation contract
   ↓
availability and reservation owner
~~~

# Scalability

No semantic limit is imposed on eligible replenishment reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientEligibleStock`, `ReservationConflict`, `OwnershipUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookScope`, `ItemId`, `LocationId`, `LotId`, `OwnerId`, `Quantity`, `Unit`, `ReservationId`, `Status`, `ExpectedRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Ten owned eligible units with two competing requests for six. At most one succeeds. Three consigned units may be visible but never satisfy the owned-stock reservation. Verify the replenishment reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
