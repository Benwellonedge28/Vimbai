# Ownership

This file owns linked physical return intent.

Exact planned location: [pinned master](../../INVENTORY-DESIGN.md) line 1220; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 1220 of the pinned master; no implementation at this path.
Proposed qualified behavior: Reference original issue quantity/serials, scoped customer/supplier and original operation; no credit/refund instruction.

Reconciliation rule: A return intent identifies the original issue line and candidate quantity, separately from accepted physical receipt.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
linked physical return intent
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

Historical named case `STX06` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1325.

File-specific proposed acceptance (NotRun): Request R1 references issue L1 for 3 units, only request evidence supplied; no stock receipt or accounting effect inferred.

Proposed acceptance IDs STX06, STX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 1220. No Rust implementation exists at the pinned path.
