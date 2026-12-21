<!-- Original Movement Reference case boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns source issue or receipt linkage. The pinned owner design declares `src/returns/original_movement_reference.rs` at line 1222.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 1222 of the pinned master; no implementation at this path. Proposed qualified behavior: Use original immutable lot/revision and scope through matching; returning more than eligible remainder conflicts.

# Integration

~~~text
authorized scoped stock and receipt evidence
   ↓
Original Movement Reference case boundary
   ↓
qualified movement, custody or reporting consumers
~~~

# Scalability

No semantic limit is imposed on qualified stock positions or history. Apply explicit budgets and never silently truncate.

# Determinism

Pin stable identity, version, eligibility, units and ordering.

# Resource safety

Use Safe Rust, exact checked quantities, bounded reads and scoped cancellation.

# Errors

Distinguish invalid, incomplete, unauthorized, conflict and unknown outcome.

# Serialization

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

# Testing

**Proposed; NotRun.** Shared synthetic case. Given: Return 3 items from 5 originally issued with 1 damaged. Expected: 2 eligible for restock after inspection, 1 quarantined, customer credit and refund independently recorded. Verify this module preserves its declared local stage and evidence without recording any new owner-side effect.
