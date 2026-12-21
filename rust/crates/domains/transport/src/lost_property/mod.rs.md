<!-- Src Lost Property interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `claimant_reference.rs`, `custody_reference.rs`, `lost_property_record.rs`, `ownership_verification_binding.rs`, `property_return.rs`, `recovered_property.rs`, `unresolved_property.rs`. The pinned owner design declares `src/lost_property/mod.rs` at line 1401.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `claimant_reference.rs`, `custody_reference.rs`, `lost_property_record.rs`, `ownership_verification_binding.rs`, `property_return.rs`, `recovered_property.rs`, `unresolved_property.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `claimant_reference.rs`, `custody_reference.rs`, `lost_property_record.rs`, `ownership_verification_binding.rs`, `property_return.rs`, `recovered_property.rs`, `unresolved_property.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized claimant, inventory custodian and review owner
   ↓
Src Lost Property interface composition
   ↓
limited claims and return readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by case ID and link or return receipt sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for case ID, property handle, restricted claimant reference, custody/decision edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Baggage and property privacy. One bag has origin release and missing destination acceptance. Keep transfer pending and do not report it delivered. A later claimant matching the description without qualified ownership or a different Book cannot retrieve restricted imagery or release an item. For this module, compare closure over `claimant_reference.rs`, `custody_reference.rs`, `lost_property_record.rs`, `ownership_verification_binding.rs`, `property_return.rs`, `recovered_property.rs`, `unresolved_property.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
