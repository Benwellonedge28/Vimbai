<!-- Definition; planned design only, no implementation claimed. -->

# Ownership

This file owns effective BOM identity and requirements. The pinned owner design declares `src/bill_of_materials/definition.rs` at line 583.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 62 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): Planned module named on line 583 of the pinned master; no implementation at this path. Proposed qualified behavior: Version exact component quantities and compatible units per product/facility; only approved version can be pinned to job.

# Integration

~~~text
authorized supplier, production or measurement evidence
   ↓
Definition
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

**Proposed; NotRun.** Given: Supplier substitutes item with distinct SKU or unit ratio. Expected: Do not silently accept; verify new approved order/specification, supplier evidence and exact conversion before processing. Apply the original fixture at this module boundary and retain explicit stage and source evidence.
