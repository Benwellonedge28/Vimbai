<!-- Expected Revision case boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns durable scoped write precondition. The pinned owner design declares `src/concurrency/expected_revision.rs` at line 2839.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 2839 of the pinned master; no implementation at this path. Proposed qualified behavior: Compare actual writer generation and position version in transaction; stale clients refresh, not overwrite.

# Integration

~~~text
authorized scoped stock and receipt evidence
   ↓
Expected Revision case boundary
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

**Proposed; NotRun.** Shared synthetic case. Given: Two workers try to reserve 7 units each from 10 eligible units. Expected: One 7-unit reservation, second conflicts or explicitly re-quotes; no negative availability. Verify this module preserves its declared local stage and evidence without recording any new owner-side effect.
