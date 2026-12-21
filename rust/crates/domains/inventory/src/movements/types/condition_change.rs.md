# Ownership

This file owns physical condition reclassification.

Exact planned location: [pinned master](../../../INVENTORY-DESIGN.md) line 687; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 687 of the pinned master; no implementation at this path.
Proposed qualified behavior: Move stock between eligibility classes without changing quantity and keep evidence; revoke pending allocations if authority requires.

Reconciliation rule: Recorded condition transition preserves prior condition and proposed or observed successor separately from a stock effect.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
physical condition reclassification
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

Historical named case `STX06` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1325.

File-specific proposed acceptance (NotRun): Item A was accepted and later condition observation is uncertain; retain prior state and unresolved observation.

Proposed acceptance IDs STX06, STX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 687. No Rust implementation exists at the pinned path.
