<!-- Projects water consumption reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `sustainability::water_consumption_reference` contract within Projects: Carry source, time, unit and measurement basis; withdrawal is not consumption by default.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Carry source, time, unit and measurement basis; withdrawal is not consumption by default. For this family, retain both evidence provenance and the bounded population where it applies. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
scope and specialist evidence
   ↓
Projects water consumption reference contract
   ↓
authorized sustainability project reader
~~~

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

**Proposed; NotRun.** Give a work package a valid observed inspection but an expired required permit and an acknowledged, undecided application. Keep work eligibility blocked; record the inspection, expiry and unresolved official decision separately. Verify the water consumption reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
