<!-- Src Intelligence Simulation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `scenario_definition.rs`, `scenario_result_reference.rs`, `simulation_binding.rs`. The pinned owner design declares `src/intelligence/simulation/mod.rs` at line 2302.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `recommendation_feedback.rs`, `scenario_definition.rs`, `scenario_result_reference.rs`, `simulation_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `scenario_definition.rs`, `scenario_result_reference.rs`, `simulation_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved aggregate data and advisory result sources
   ↓
Src Intelligence Simulation interface composition
   ↓
human or governed planner review
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scenario, observation cutoff and result edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scenario ID, edition, recommendations and qualification state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Advisory result and capability. Inject absent provider and newer unknown mandatory schema. Report Unsupported/Unavailable separately; a lower-cost but unqualified recommendation never changes routing, availability or assignment. For this module, compare closure over `scenario_definition.rs`, `scenario_result_reference.rs`, `simulation_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
