# Ownership

This file owns exact physical effect line.

Exact planned location: [pinned master](../../INVENTORY-DESIGN.md) line 670; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 670 of the pinned master; no implementation at this path.
Proposed qualified behavior: Bind units and item/lot, predecessor, disposition and custody context; separately reference any cost/Accounting effects.

Reconciliation rule: Movement line identity includes original movement ID, line ID and exact unit; equal quantities cannot collapse distinct lines.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
exact physical effect line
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

Historical named case `STX03` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1322.

File-specific proposed acceptance (NotRun): Lines L1 and L2 each record 1 unit of item A; both identities persist and counted sum is separately qualified.

Proposed acceptance IDs STX03, STX10, STX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 670. No Rust implementation exists at the pinned path.
