<!-- Three Point Estimation; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `estimation/three_point_estimation.rs` boundary inside Projects. Its corresponding implementation path is `src/estimation/three_point_estimation.rs`. The planned target `src/estimation/three_point_estimation.rs` is declared in its pinned owner design, line 1177.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Retain exact units and distinguish forecasts from approved plans.

# Invariants

Require ordered optimistic, likely and pessimistic inputs and explicitly selected aggregation method. Retain exact units and distinguish forecasts from approved plans.

# Integration

~~~text
typed work inputs and declared estimate method
   ↓
Three Point Estimation
   ↓
Projects planning services
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least InvalidEstimate / IncomparableBasis. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `estimate_id, edition, method, assumptions, typed_value` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Original suite case: Work package rolls up child estimates 3 and 5 hours. Parent estimate cannot be added again; adding an estimate in calendar days without a method must return incomparable. An unapproved result cannot alter baseline. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Require ordered optimistic, likely and pessimistic inputs and explicitly selected aggregation method.
