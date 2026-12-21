# Ownership

This file owns reviewable correction intent.

Exact planned location: [pinned master](../../../INVENTORY-DESIGN.md) line 701; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 701 of the pinned master; no implementation at this path.
Proposed qualified behavior: Reference old movement and reason plus exact delta; no retroactive edit even when change appears to balance totals.

Reconciliation rule: A correction request references the original movement and proposed changed fields without overwriting historical movement data.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
reviewable correction intent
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

Historical named case `STX05` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1324.

File-specific proposed acceptance (NotRun): Movement M1 shows quantity 5, candidate correction 4; preserve M1 and mark proposal pending.

Proposed acceptance IDs STX05, STX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 701. No Rust implementation exists at the pinned path.
