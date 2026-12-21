<!-- Projects programme resource requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `programmes::programme_resource_requirement` contract within Projects: Consolidate resource needs with normalized interval and category while preserving reservations separately.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Consolidate resource needs with normalized interval and category while preserving reservations separately. For this family, linked project states remain governed by project owners. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
authorized programme charter and scoped project references
   ↓
Projects programme resource requirement contract
   ↓
programme coordination and reporting
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including WrongScope / IncompleteMembers. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: programme_id, edition, membership_intervals, source_cuts. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** The same project is in a portfolio directly and via an authorized programme. One accepted fact contributes once at a consistent period; a proposed funding decision provides zero authority for a new commitment. Verify the programme resource requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.
