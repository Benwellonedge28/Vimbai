<!-- Projects inspection requirement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `compliance::inspection_requirement_reference` contract within Projects: Attach required inspection type and independent disposition before advancing affected milestones.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Attach required inspection type and independent disposition before advancing affected milestones. For this family, receipt of an application is not an official approval. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
competent regulatory or compliance authority
   ↓
Projects inspection requirement reference contract
   ↓
authorised project evidence review
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Evaluate applicable editions through scoped lookup and paginate evidence links; processing exhaustion is pending, not implicit approval.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including PendingAuthority / OutOfScope. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: jurisdiction, obligation_id, scope, version, official_decision_ref. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** Give a work package a valid observed inspection but an expired required permit and an acknowledged, undecided application. Keep work eligibility blocked; record the inspection, expiry and unresolved official decision separately. Verify the inspection requirement reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
