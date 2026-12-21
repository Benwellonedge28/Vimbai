<!-- Ticketing entitlements interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped ticketing entitlements public surface, including group_entitlement.rs, multiple_journeys.rs, period_entitlement.rs, return_journey.rs, route_entitlement.rs, single_journey.rs, transferable_entitlement.rs. The pinned owner design declares `src/ticketing/entitlements/mod.rs` at line 1165.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `group_entitlement.rs`, `multiple_journeys.rs`, `period_entitlement.rs`, `return_journey.rs`, `route_entitlement.rs`, `single_journey.rs`, `transferable_entitlement.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified issuance, redemption and validation authorities
   ↓
Ticketing entitlements interface boundary
   ↓
boarding and entitlement readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped ticket ID, writer epoch and committed revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for ticket ID, product edition, applicable leg, remaining quantity and receipt state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Competing offline use. Two devices record provisional observations of one single-use fare. On reconnect, first qualified durable redemption consumes one unit; competing redemption receives conflict and a repeat of the winning request returns its original receipt. If the issuance was already revoked at the applicable cutoff, neither can be finalized. For ticketing entitlements, use the following isolated fixture assertion: Import the named documented public surface for group_entitlement.rs, multiple_journeys.rs, period_entitlement.rs, return_journey.rs, route_entitlement.rs, single_journey.rs, transferable_entitlement.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
