<!-- Projects review response contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `collaboration::review_response` contract within Projects: Classify feedback, recommendation and approval explicitly; stale feedback stays historical.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Classify feedback, recommendation and approval explicitly; stale feedback stays historical. For this family, retain authorship, visibility and decision roles independently. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
authorized workspace contributor
   ↓
Projects review response contract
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

**Proposed; NotRun.** Review shared-plan revision A after revision B has been saved. Keep feedback in A’s history without applying it to B. Notifications may accept the request without any proof of delivery. Verify the review response result tracks its own scoped evidence; an unavailable owner result stays unresolved.
