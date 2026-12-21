# Ownership

This file owns cross-restart stable scoped command identity.

Exact planned location: [pinned master](../../INVENTORY-DESIGN.md) line 2877; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 2877 of the pinned master; no implementation at this path.
Proposed qualified behavior: Use actor scope, command type, original ID/digest and compare under authoritative store; never generate new identity for unknown outcome.

Reconciliation rule: An operation record retains original scoped identity and supplied outcome independently of its retry history.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
cross-restart stable scoped command identity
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

Historical named case `STX04` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1323.

File-specific proposed acceptance (NotRun): Two observations reference operation O1 and same source; retain one logical identity with two observations.

Proposed acceptance IDs STX04, STX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 2877. No Rust implementation exists at the pinned path.
