<!-- Projects baseline requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `methodologies::predictive::baseline_requirement` contract within Projects: Require approved baseline before tracking predictive variance or authorizing qualifying transitions.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Require approved baseline before tracking predictive variance or authorizing qualifying transitions. For this family, all methods use shared project authorities and preserve historical edition bindings. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
governing approval and selected methodology edition
   ↓
Projects baseline requirement contract
   ↓
shared Projects lifecycle and metrics
~~~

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

**Proposed; NotRun.** One accepted item is mapped into a predictive phase and an agile iteration. Report it once in consolidated performance, retain both links and require the governing approval before closing the phase. Verify the baseline requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.
