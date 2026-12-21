<!-- Experimental Milestone evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `industries::research::experimental_milestone` contract within Projects: Separate completion of a planned study milestone from confirmed or reproducible findings. The pinned owner design declares `src/industries/research/experimental_milestone.rs` at line 2181.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Separate completion of a planned study milestone from confirmed or reproducible findings. For this family, industry profile adds rules for evidence, not permission from external or governing authorities. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
qualified project requirements and profile registry
   ↓
Experimental Milestone evidence boundary
   ↓
shared Projects lifecycle and evidence view
~~~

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

**Proposed; NotRun.** **NotRun.** An asset installation profile has completed installation but no verified commissioning or acceptance decision. Show installed, leave commissioning/acceptance unresolved and do not create a ledger asset. Independently check this boundary: Synthetic milestone M1 cites evidence E1 tied to a prior review scope, while M2 is still open. Preserve observations, request review for M2 without treating E1 as a passed result or triggering an experiment.
