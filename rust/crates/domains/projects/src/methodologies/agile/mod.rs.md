# Ownership

This file owns the proposed `methodologies::agile::mod` contract within Projects: Map agile work into shared Projects progression without assuming financial or legal acceptance.

Exact planned location: [pinned master](../../../PROJECTS-DESIGN.md) line 2068; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Map agile work into shared Projects progression without assuming financial or legal acceptance. For this family, all methods use shared project authorities and preserve historical edition bindings. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Agile project profile differentiates iteration plan scope from accepted iteration results. Exact direct child contracts: `acceptance.rs`, `backlog.rs`, `backlog_item.rs`, `epic.rs`, `feature.rs`, `increment.rs`, `iteration.rs`, `release_reference.rs`, `user_story.rs`.

# Integration

```text
governing approval and selected methodology edition
   ↓
methodologies::agile::mod
   ↓
shared Projects lifecycle and metrics
```

Proposed input: `MethodApplicabilityContext`; result: `MethodBindingOrUnsupported`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Evaluate applicable editions through scoped lookup and paginate evidence links; processing exhaustion is pending, not implicit approval.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including UnsupportedProfile / ConflictingDependencies. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: profile_id, profile_revision, effective_scope, required_gates. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Iteration I1 plans tasks A/B, accepted results only for A; report B unaccepted despite iteration date passed.

Acceptance [M06](../../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m06) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
