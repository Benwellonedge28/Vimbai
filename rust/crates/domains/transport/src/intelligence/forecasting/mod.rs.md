<!-- Src Intelligence Forecasting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named forecasting module interfaces, including `arrival_forecast_binding.rs`, `delay_forecast_binding.rs`, `demand_forecast_binding.rs`, `maintenance_forecast_binding.rs`. The pinned owner design declares `src/intelligence/forecasting/mod.rs` at line 2288.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `arrival_forecast_binding.rs`, `delay_forecast_binding.rs`, `demand_forecast_binding.rs`, `maintenance_forecast_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `arrival_forecast_binding.rs`, `delay_forecast_binding.rs`, `demand_forecast_binding.rs`, `maintenance_forecast_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved aggregate data and advisory result sources
   ↓
Src Intelligence Forecasting module boundary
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

**Proposed; NotRun.** Advisory result and capability. Inject absent provider and newer unknown mandatory schema. Report Unsupported/Unavailable separately; a lower-cost but unqualified recommendation never changes routing, availability or assignment. In a synthetic composition fixture, import each previously qualified child (`arrival_forecast_binding.rs`, `delay_forecast_binding.rs`, `demand_forecast_binding.rs`, `maintenance_forecast_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
