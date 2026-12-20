<!-- Cost estimate reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped cost estimate reference boundary. Link qualified money, cost basis and method to the scoped estimate; no actual spending.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Retain exact units and distinguish forecasts from approved plans.

# Invariants

Link qualified money, cost basis and method to the scoped estimate; no actual spending. Retain exact units and distinguish forecasts from approved plans.

# Integration

~~~text
typed work inputs and declared estimate method
   ↓
Cost estimate reference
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

Use an explicit schema version and carry `estimate_id, edition, method, assumptions, typed_value` as applicable. Treat absent, withheld, zero and invalid values independently. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified cost estimate reference record followed by a minimal counterexample violating this rule: Link qualified money, cost basis and method to the scoped estimate; no actual spending. Assert changed references only on the allowed branch and no extra owner effects after replay.
