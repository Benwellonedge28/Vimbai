<!-- Financial performance reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped financial performance reference boundary. Read the authoritative financial period and amount basis; do not convert forecast to actual.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Read the authoritative financial period and amount basis; do not convert forecast to actual. For this family, authoritative observed, accepted and forecast states remain separate. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
verified work and measurement definition
   ↓
Financial performance reference
   ↓
authorized Projects read and reporting consumers
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including IncomparableBasis / IncompleteObservations. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: measurement_id, population_id, cut, unit, method_version. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified financial performance reference record followed by a minimal counterexample violating this rule: Read the authoritative financial period and amount basis; do not convert forecast to actual. Assert changed references only on the allowed branch and no extra owner effects after replay.
