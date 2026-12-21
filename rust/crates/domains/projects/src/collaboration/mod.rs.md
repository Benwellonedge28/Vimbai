# Ownership

This file owns the proposed `collaboration::mod` contract within Projects: Expose revision-aware shared work without granting permissions or rewriting durable results.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2032; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose revision-aware shared work without granting permissions or rewriting durable results. For this family, retain authorship, visibility and decision roles independently. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Project collaboration facade preserves document-comment references and their revision scopes without equating discussion with approval. Exact direct child contracts: `activity_comment.rs`, `collaboration_context.rs`, `collaboration_evidence.rs`, `concurrent_edit_reference.rs`, `contributor_reference.rs`, `document_reference.rs`, `project_comment.rs`, `review_request.rs`, `review_response.rs`, `shared_plan_reference.rs`.

# Integration

```text
authorized workspace contributor
   ↓
collaboration::mod
   ↓
Projects review and collaboration history
```

Proposed input: `ProjectContribution`; result: `RevisionedContribution`. Resolve current scoped authority and applicability before mutation, publication or exchange.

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

File-specific proposed acceptance (NotRun): Comment C1 references plan P1; plan P2 has no approval despite C1 agreeing with P1.

Acceptance [M05](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m05) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
