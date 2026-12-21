# Ownership

This file owns retained/returned quantities.

Exact planned location: [pinned master](../../MANUFACTURING-DESIGN.md) line 1142; design only, not implementation or execution evidence.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 62 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): Planned module named on line 1142 of the pinned master; no implementation at this path.
Proposed qualified behavior: Distinguish work site custody, owned residue and actual Inventory return, no auto-restock at closure.

Reconciliation rule: Unused material observation retains lot-reference and source quantity independently of any returned-stock result.

# Integration

```text
authorized supplier, production or measurement evidence
   ↓
retained/returned quantities
   ↓
qualified operations, inventory or accounting consumers
```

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

Historical named case `PMX07` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1352.

File-specific proposed acceptance (NotRun): Synthetic record shows 4 abstract units unused and no stock receipt; show unused record and pending return.

Proposed acceptance IDs PMX07, PMX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md**, line 1142. No Rust implementation exists at the pinned path.
