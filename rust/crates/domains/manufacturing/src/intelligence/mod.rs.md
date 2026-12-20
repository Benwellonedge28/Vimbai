<!-- Src Intelligence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capacity_signals.rs`, `downtime_signals.rs`, `explanation.rs`, `production_signals.rs`, `quality_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `rule_inputs.rs`, `shortage_signals.rs`, `waste_signals.rs`. The pinned owner design declares `src/intelligence/mod.rs` at line 1903.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `capacity_signals.rs`, `downtime_signals.rs`, `explanation.rs`, `production_signals.rs`, `quality_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `rule_inputs.rs`, `shortage_signals.rs`, `waste_signals.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `capacity_signals.rs`, `downtime_signals.rs`, `explanation.rs`, `production_signals.rs`, `quality_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `rule_inputs.rs`, `shortage_signals.rs`, `waste_signals.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved administrative source facts and advisory owners
   ↓
Src Intelligence interface composition
   ↓
human planning review
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope and approved comparison revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scenario or proposal, source versions and constraint status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** One administrative lifecycle. Exercise six Book contexts (Personal, Household, Community, Hustle, Sole Trader, Company). Keep scheduling proposals, observed delay and qualified availability distinct; same scope/state model, no profile-based grants. Lower assessed delay never overrides a held resource. For this module, compare closure over `capacity_signals.rs`, `downtime_signals.rs`, `explanation.rs`, `production_signals.rs`, `quality_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `rule_inputs.rs`, `shortage_signals.rs`, `waste_signals.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
