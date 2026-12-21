# Ownership

This file owns item condition admissibility.

Exact planned location: [pinned master](../../../INVENTORY-DESIGN.md) line 1228; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 1228 of the pinned master; no implementation at this path.
Proposed qualified behavior: Record evidence and historic lot/serial with current grade; damaged stock must be held until approved disposition.

Reconciliation rule: Return condition assessment records observed condition and evidence revision; absence of assessment is not equivalent to acceptable stock.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
item condition admissibility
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

File-specific proposed acceptance (NotRun): Returns R1 and R2 are unassessed and acceptable respectively; display distinct states without adding inventory.

Proposed acceptance IDs STX06, STX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 1228. No Rust implementation exists at the pinned path.
