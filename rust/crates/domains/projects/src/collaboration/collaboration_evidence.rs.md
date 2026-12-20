<!-- Collaboration evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped collaboration evidence boundary. Record reviewer, action, scope and edition without treating conversation transcript as an authentic decision.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Record reviewer, action, scope and edition without treating conversation transcript as an authentic decision. For this family, retain authorship, visibility and decision roles independently. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
authorized workspace contributor
   ↓
Collaboration evidence
   ↓
Projects review and collaboration history
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Use bounded batches with stable request identity and backpressure. Resuming an admitted request must not create another external effect.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including StaleReview / EditConflict. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: actor_ref, contribution_id, reviewed_revision, visibility_scope. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** Exercise a qualified collaboration evidence record followed by a minimal counterexample violating this rule: Record reviewer, action, scope and edition without treating conversation transcript as an authentic decision. Assert changed references only on the allowed branch and no extra owner effects after replay.
