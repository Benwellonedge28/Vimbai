<!-- Src Stock Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `allocated.rs`, `available.rs`, `backordered.rs`, `damaged.rs`, `expected.rs`, `expired.rs`, `in_transit.rs`, `on_hand.rs`, `quarantined.rs`, `reserved.rs`. The pinned owner design declares `src/stock/projections/mod.rs` at line 623.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Physical, eligible, reserved, third-party and financially owned stock remain distinct. Reserve against exact scope and current revision atomically; a suggestion or replenishment plan cannot decrease availability until accepted under authorized policy. Expose these mapped children: `allocated.rs`, `available.rs`, `backordered.rs`, `damaged.rs`, `expected.rs`, `expired.rs`, `in_transit.rs`, `on_hand.rs`, `quarantined.rs`, `reserved.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `allocated.rs`, `available.rs`, `backordered.rs`, `damaged.rs`, `expected.rs`, `expired.rs`, `in_transit.rs`, `on_hand.rs`, `quarantined.rs`, `reserved.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified stock snapshot and eligible request
   ↓
Src Stock Projections module boundary
   ↓
availability and reservation owner
~~~

# Scalability

No semantic limit is imposed on eligible stock / projections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientEligibleStock`, `ReservationConflict`, `OwnershipUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookScope`, `ItemId`, `LocationId`, `LotId`, `OwnerId`, `Quantity`, `Unit`, `ReservationId`, `Status`, `ExpectedRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten owned eligible units with two competing requests for six. At most one succeeds. Three consigned units may be visible but never satisfy the owned-stock reservation. In a synthetic composition fixture, import each previously qualified child (`allocated.rs`, `available.rs`, `backordered.rs`, `damaged.rs`, `expected.rs`, `expired.rs`, `in_transit.rs`, `on_hand.rs`, `quarantined.rs`, `reserved.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
