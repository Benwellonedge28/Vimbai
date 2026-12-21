<!-- Src Ownership Consignment interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `consignee_reference.rs`, `consignment_consumption.rs`, `consignment_receipt.rs`, `consignment_return.rs`, `consignment_stock.rs`, `consignor_reference.rs`. The pinned owner design declares `src/ownership/consignment/mod.rs` at line 1108.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Physical, eligible, reserved, third-party and financially owned stock remain distinct. Reserve against exact scope and current revision atomically; a suggestion or replenishment plan cannot decrease availability until accepted under authorized policy. Expose these mapped children: `consignee_reference.rs`, `consignment_consumption.rs`, `consignment_receipt.rs`, `consignment_return.rs`, `consignment_stock.rs`, `consignor_reference.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `consignee_reference.rs`, `consignment_consumption.rs`, `consignment_receipt.rs`, `consignment_return.rs`, `consignment_stock.rs`, `consignor_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified stock snapshot and eligible request
   ↓
Src Ownership Consignment interface composition
   ↓
availability and reservation owner
~~~

# Scalability

No semantic limit is imposed on eligible ownership / consignment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientEligibleStock`, `ReservationConflict`, `OwnershipUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookScope`, `ItemId`, `LocationId`, `LotId`, `OwnerId`, `Quantity`, `Unit`, `ReservationId`, `Status`, `ExpectedRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten owned eligible units with two competing requests for six. At most one succeeds. Three consigned units may be visible but never satisfy the owned-stock reservation. For this module, compare closure over `consignee_reference.rs`, `consignment_consumption.rs`, `consignment_receipt.rs`, `consignment_return.rs`, `consignment_stock.rs`, `consignor_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
