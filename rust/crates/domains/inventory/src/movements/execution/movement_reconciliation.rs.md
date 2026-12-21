<!-- Movement Reconciliation case boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns distinct effect readback. The pinned owner design declares `src/movements/execution/movement_reconciliation.rs` at line 697.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 697 of the pinned master; no implementation at this path. Proposed qualified behavior: Observe source/destination and trace exact quantities in same cut; unknown state doesn't authorize another movement.

# Integration

~~~text
authorized scoped stock and receipt evidence
   ↓
Movement Reconciliation case boundary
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

**Proposed; NotRun.** Shared synthetic case. Given: Dispatch 5 units from warehouse A to B, receive 4 saleable and 1 quarantine. Expected: In transit 5 then 0 after accepted outcomes; no simultaneous warehouse availability and no lost unit. Verify this module preserves its declared local stage and evidence without recording any new owner-side effect.
