<!-- Bill Of Quantities Profile evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `industries::construction::bill_of_quantities_profile` contract within Projects: Bind approved item, unit and quantity baseline; no payment eligibility follows from tendered quantity. The pinned owner design declares `src/industries/construction/bill_of_quantities_profile.rs` at line 2131.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Bind approved item, unit and quantity baseline; no payment eligibility follows from tendered quantity. For this family, industry profile adds rules for evidence, not permission from external or governing authorities. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
qualified project requirements and profile registry
   ↓
Bill Of Quantities Profile evidence boundary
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

**Proposed; NotRun.** **NotRun.** An asset installation profile has completed installation but no verified commissioning or acceptance decision. Show installed, leave commissioning/acceptance unresolved and do not create a ledger asset. At the bill of quantities profile boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Bind approved item, unit and quantity baseline; no payment eligibility follows from tendered quantity. Compare the independent source result, not an inferred write.
