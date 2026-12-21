<!-- Projects permit to work reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `safety::permit_to_work_reference` contract within Projects: Check verified permit scope, dates and work revision; permit existence alone cannot authorize unrelated work.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Check verified permit scope, dates and work revision; permit existence alone cannot authorize unrelated work. For this family, qualified checking stays with the safety owner; block the affected work on unresolved required control. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
qualified safety control owner
   ↓
Projects permit to work reference contract
   ↓
project transition eligibility check
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Evaluate applicable editions through scoped lookup and paginate evidence links; processing exhaustion is pending, not implicit approval.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including AwaitingClearance / ExpiredEvidence. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: work_scope, control_id, permit_revision, valid_until. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** Give a work package a valid observed inspection but an expired required permit and an acknowledged, undecided application. Keep work eligibility blocked; record the inspection, expiry and unresolved official decision separately. Verify the permit to work reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
