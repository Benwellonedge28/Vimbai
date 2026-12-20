<!-- Src Privacy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cargo_confidentiality.rs`, `consent_binding.rs`, `disclosure_binding.rs`, `driver_privacy.rs`, `field_visibility_binding.rs`, `manifest_privacy.rs`, `passenger_privacy.rs`, `privacy_verification.rs`, `retention_binding.rs`. The pinned owner design declares `src/privacy/mod.rs` at line 2573.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `cargo_confidentiality.rs`, `consent_binding.rs`, `disclosure_binding.rs`, `driver_privacy.rs`, `field_visibility_binding.rs`, `location_privacy.rs`, `manifest_privacy.rs`, `passenger_privacy.rs`, `privacy_verification.rs`, `retention_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `cargo_confidentiality.rs`, `consent_binding.rs`, `disclosure_binding.rs`, `driver_privacy.rs`, `field_visibility_binding.rs`, `manifest_privacy.rs`, `passenger_privacy.rs`, `privacy_verification.rs`, `retention_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified current permissions and owner retention policy
   ↓
Src Privacy interface composition
   ↓
minimum authorized Transport projections
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by policy epoch, source edition and purpose. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for purpose, recipient, field scope, data revision and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Restore and private publication. Stage source with matching row counts but mismatched custody and participant references. Block activation until resolved. A separately approved export uses a frozen watermark and only authorized fields; revoke the recipient before resumption and deny further output without exposing rows. For this module, compare closure over `cargo_confidentiality.rs`, `consent_binding.rs`, `disclosure_binding.rs`, `driver_privacy.rs`, `field_visibility_binding.rs`, `manifest_privacy.rs`, `passenger_privacy.rs`, `privacy_verification.rs`, `retention_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
