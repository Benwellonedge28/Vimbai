# Ownership

This file owns one durable stock movement effect.

Exact planned location: [pinned master](../../../INVENTORY-DESIGN.md) line 695; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 695 of the pinned master; no implementation at this path.
Proposed qualified behavior: Atomic effect and receipt under current position and actor revisions, with original-key lookup after timeout.

Reconciliation rule: A commitment record identifies exact original movement and accepted revision rather than generic completion status.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
one durable stock movement effect
   ↓
qualified movement, custody or reporting consumers
```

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

Historical named case `STX02` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1321.

File-specific proposed acceptance (NotRun): Movement M1 revision 2 has observed receipt for revision 1 only; report revision 2 unresolved.

Proposed acceptance IDs STX02, STX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 695. No Rust implementation exists at the pinned path.
