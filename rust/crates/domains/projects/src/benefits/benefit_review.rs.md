<!-- Benefit review; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped benefit review boundary. Bind acceptance of a benefit calculation to the specific data and method edition reviewed.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Project completion cannot qualify an expected gain as realized.

# Invariants

Bind acceptance of a benefit calculation to the specific data and method edition reviewed. Project completion cannot qualify an expected gain as realized.

# Integration

~~~text
qualified measurement owner
   ↓
Benefit review
   ↓
Projects benefit review
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least IncomparableMeasurement / EvidenceMissing. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `benefit_id, baseline_revision, observed_cut, unit, coverage` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Exercise a qualified benefit review record followed by a minimal counterexample violating this rule: Bind acceptance of a benefit calculation to the specific data and method edition reviewed. Assert changed references only on the allowed branch and no extra owner effects after replay.
