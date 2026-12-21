<!-- Reservations interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped reservations public surface, including allocation.rs, allocation_plan.rs, allocation_release.rs, allocation_validation.rs, batch_allocation.rs, location_allocation.rs, partial_allocation.rs, reservation_context.rs, reservation_expiry.rs, reservation_priority.rs. The pinned owner design declares `src/reservations/mod.rs` at line 819.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Physical, eligible, reserved, third-party and financially owned stock remain distinct. Reserve against exact scope and current revision atomically; a suggestion or replenishment plan cannot decrease availability until accepted under authorized policy. Expose these mapped children: `allocation.rs`, `allocation_plan.rs`, `allocation_release.rs`, `allocation_validation.rs`, `batch_allocation.rs`, `controls/`, `lifecycle/`, `location_allocation.rs`, `partial_allocation.rs`, `reservation.rs`, `reservation_context.rs`, `reservation_expiry.rs`, `reservation_priority.rs`, `reservation_reference.rs`, `reservation_registry.rs`, `reservation_request.rs`, `serial_allocation.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
qualified stock snapshot and eligible request
   ↓
Reservations interface boundary
   ↓
availability and reservation owner
~~~

# Scalability

No semantic limit is imposed on eligible reservations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientEligibleStock`, `ReservationConflict`, `OwnershipUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookScope`, `ItemId`, `LocationId`, `LotId`, `OwnerId`, `Quantity`, `Unit`, `ReservationId`, `Status`, `ExpectedRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten owned eligible units with two competing requests for six. At most one succeeds. Three consigned units may be visible but never satisfy the owned-stock reservation. For reservations, use the following isolated fixture assertion: Import the named documented public surface for allocation.rs, allocation_plan.rs, allocation_release.rs, allocation_validation.rs, batch_allocation.rs, location_allocation.rs, partial_allocation.rs, reservation_context.rs, reservation_expiry.rs, reservation_priority.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
