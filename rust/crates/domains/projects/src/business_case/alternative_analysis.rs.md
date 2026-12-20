<!-- Alternative analysis; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped alternative analysis boundary. Compare options across the same horizon and decision criteria; keep inadmissible and unscored options visible.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. A recommendation cannot act as spend permission.

# Invariants

Compare options across the same horizon and decision criteria; keep inadmissible and unscored options visible. A recommendation cannot act as spend permission.

# Integration

~~~text
sponsor and independent appraisal owners
   ↓
Alternative analysis
   ↓
project governing authority
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least IncomparableAlternatives / ReviewRequired. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `case_id, assumption_set, appraisal_ref, cutoff, decision_revision` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Exercise a qualified alternative analysis record followed by a minimal counterexample violating this rule: Compare options across the same horizon and decision criteria; keep inadmissible and unscored options visible. Assert changed references only on the allowed branch and no extra owner effects after replay.
