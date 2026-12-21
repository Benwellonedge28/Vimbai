<!-- Src Stock Dimensions composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src stock dimensions module surface and declared child composition, including `batch_dimension.rs`, `condition_dimension.rs`, `custody_dimension.rs`, `custom_dimension_binding.rs`, `item_dimension.rs`, `location_dimension.rs`, `ownership_dimension.rs`, `serial_dimension.rs`. The pinned owner design declares `src/stock/dimensions/mod.rs` at line 612.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Physical, eligible, reserved, third-party and financially owned stock remain distinct. Reserve against exact scope and current revision atomically; a suggestion or replenishment plan cannot decrease availability until accepted under authorized policy. Expose these mapped children: `batch_dimension.rs`, `condition_dimension.rs`, `custody_dimension.rs`, `custom_dimension_binding.rs`, `item_dimension.rs`, `location_dimension.rs`, `ownership_dimension.rs`, `serial_dimension.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `batch_dimension.rs`, `condition_dimension.rs`, `custody_dimension.rs`, `custom_dimension_binding.rs`, `item_dimension.rs`, `location_dimension.rs`, `ownership_dimension.rs`, `serial_dimension.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified stock snapshot and eligible request
   ↓
Src Stock Dimensions composition boundary
   ↓
availability and reservation owner
~~~

# Scalability

No semantic limit is imposed on eligible stock / dimensions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientEligibleStock`, `ReservationConflict`, `OwnershipUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookScope`, `ItemId`, `LocationId`, `LotId`, `OwnerId`, `Quantity`, `Unit`, `ReservationId`, `Status`, `ExpectedRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten owned eligible units with two competing requests for six. At most one succeeds. Three consigned units may be visible but never satisfy the owned-stock reservation. Exercise the composition with the verified neighboring interfaces `batch_dimension.rs`, `condition_dimension.rs`, `custody_dimension.rs`, `custom_dimension_binding.rs`, `item_dimension.rs`, `location_dimension.rs`, `ownership_dimension.rs`, `serial_dimension.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
