<!-- Completion date forecast; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped completion date forecast boundary. Return modeled finish using incomplete-work graph, capacity and calendar editions; retain unknown finish explicitly.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Return modeled finish using incomplete-work graph, capacity and calendar editions; retain unknown finish explicitly. For this family, forecast never substitutes for a historical actual or approved baseline. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
verified cut, remaining work and explicit assumptions
   ↓
Completion date forecast
   ↓
Projects planning and reporting
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Record exact inputs, approved arithmetic/rounding policy, cutoff and method edition. Changing assumptions yields a new result, never a rewrite of old facts.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including InsufficientInputs / MixedBasis. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: assumption_set, method_version, horizon, requested_cut. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified completion date forecast record followed by a minimal counterexample violating this rule: Return modeled finish using incomplete-work graph, capacity and calendar editions; retain unknown finish explicitly. Assert changed references only on the allowed branch and no extra owner effects after replay.
