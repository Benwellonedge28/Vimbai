# Ownership

This file owns the proposed `industries::healthcare::hospital_project` contract within Projects: Keep construction, handover, and external facility approval explicitly separate.

Exact planned location: [pinned master](../../../PROJECTS-DESIGN.md) line 2186; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Keep construction, handover, and external facility approval explicitly separate. For this family, industry profile adds rules for evidence, not permission from external or governing authorities. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Project stage progress and formal acceptance reference are separate administrative records, not clinical readiness determinations.

# Integration

```text
qualified project requirements and profile registry
   ↓
industries::healthcare::hospital_project
   ↓
shared Projects lifecycle and evidence view
```

Proposed input: `IndustryProfileContext`; result: `BoundProfileOrUnresolved`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Evaluate applicable editions through scoped lookup and paginate evidence links; processing exhaustion is pending, not implicit approval.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including AmbiguousProfile / MissingOwnerEvidence. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: profile_code, edition, project_scope, requirement_refs. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Stage H1 planned completion and H2 receipt coexist; H1 remains without confirmed acceptance.

Acceptance [M07](../../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m07) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
