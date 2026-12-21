<!-- Channels digital; planned design only, no implementation claimed. -->

# Ownership

This file owns the channels digital module public surface, including external_marketplace.rs, external_order_reference.rs, messaging_order.rs, online_store.rs. The pinned owner design declares `src/channels/digital/mod.rs` at line 888.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `external_marketplace.rs`, `external_order_reference.rs`, `messaging_order.rs`, `online_store.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved channel configuration and authenticated source orders
   ↓
Channels digital
   ↓
shared Sales intake and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source scope, stable external ID and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for channel, external order ID, canonical payload edition and owner status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Offline retail and duplicate intake. Capture 1.250 kg in a suspended basket, resume at new pricing and require explicit acceptance of changed exact price. Duplicate POS/channel submissions with same canonical operation yield one sale; change the payload with same ID and reject. A POS synchronization outcome does not establish stock movement or posting. For channels digital, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for external_marketplace.rs, external_order_reference.rs, messaging_order.rs, online_store.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
