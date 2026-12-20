<!-- Src Fares Context interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `demand_context.rs`, `distance_context.rs`, `duration_context.rs`, `passenger_context.rs`, `route_context.rs`, `transfer_context.rs`, `usage_context.rs`, `zone_context.rs`. The pinned owner design declares `src/fares/context/mod.rs` at line 1224.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `demand_context.rs`, `distance_context.rs`, `duration_context.rs`, `passenger_context.rs`, `route_context.rs`, `transfer_context.rs`, `usage_context.rs`, `zone_context.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `demand_context.rs`, `distance_context.rs`, `duration_context.rs`, `passenger_context.rs`, `route_context.rs`, `transfer_context.rs`, `usage_context.rs`, `zone_context.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved price catalogue, qualified usage and eligibility evidence
   ↓
Src Fares Context interface composition
   ↓
authorized quoting and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by quote ID, component ID and authority revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for quote edition, eligible usage, exact currency/amount, rounding policy and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Fare versus funds. A USD 30 accepted fare with a USD 5 adjustment proposal remains USD 30 until the adjustment is recognized by its owner. An accepted USD 25 charge is not payment or posting. A reconciliation input missing collection evidence is unknown, not USD 0. For this module, compare closure over `demand_context.rs`, `distance_context.rs`, `duration_context.rs`, `passenger_context.rs`, `route_context.rs`, `transfer_context.rs`, `usage_context.rs`, `zone_context.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
