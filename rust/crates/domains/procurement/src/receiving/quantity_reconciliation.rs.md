<!-- Quantity Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns source cut proof. The pinned owner design declares `src/receiving/quantity_reconciliation.rs` at line 1429.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 62 source observation at 2187ba166dcc (blob 72354f314d1f3868d822fdb39b8610b76253056c): Planned module named on line 1429 of the pinned master; no implementation at this path. Proposed qualified behavior: Compare native units and exact accepted segments with original order, track quarantine and gaps without treating unknown as zero.

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Quantity Reconciliation
   ↓
qualified operations, inventory or accounting consumers
~~~

# Scalability

No semantic limit is imposed on qualified lines, quantities or history. Use explicit resource budgets and no silent truncation.

# Determinism

Pin stable identity, unit, policy, effective dates and ordering.

# Resource safety

Use Safe Rust, checked arithmetic, bounded reads and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused, stale revision and unauthorized.

# Serialization

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts.

# Testing

**Proposed; NotRun.** Given: Order 12 pieces, supplier dispatches 10, 9 qualify and 1 is quarantined. Expected: Ordered 12, physically received 10, accepted 9, remaining authorized acceptance 3; preserve open discrepancy and no payable/payment from dispatch. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
