<!-- Projects estimate reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `estimation/estimate_reconciliation.rs` boundary inside Projects. Its corresponding implementation path is `src/estimation/estimate_reconciliation.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Retain exact units and distinguish forecasts from approved plans; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Compare revision, scope, sources and basis before comparing numeric results. Retain exact units and distinguish forecasts from approved plans.

# Integration

~~~text
typed work inputs and declared estimate method
   ↓
Projects estimate reconciliation contract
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

**Proposed; NotRun.** Work package rolls up child estimates 3 and 5 hours. Parent estimate cannot be added again; adding an estimate in calendar days without a method must return incomparable. An unapproved result cannot alter baseline. Verify the estimate reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
