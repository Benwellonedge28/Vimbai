# Ownership

This file owns the proposed `sustainability::sustainability_requirement` contract within Projects: Bind eligible project scope, measure, limit and required proof to a versioned requirement.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 1950; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Bind eligible project scope, measure, limit and required proof to a versioned requirement. For this family, retain both evidence provenance and the bounded population where it applies. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: An externally supplied requirement edition and the associated observation evidence remain separate administrative records.

# Integration

```text
scope and specialist evidence
   ↓
sustainability::sustainability_requirement
   ↓
authorized sustainability project reader
```

Proposed input: `SustainabilityEvidenceInput`; result: `QualifiedIndicatorOrPending`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including UnverifiedEvidence / IncomparableBasis. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: requirement_id, source_evidence, period, unit, methodology. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Requirement R2 supersedes R1, evidence E1 applies to R1 only; mark R2 evidence absent.

Acceptance [M04](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m04) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
