# Ownership

This file owns stop eligibility at release fence.

Exact planned location: [pinned master](../../../MANUFACTURING-DESIGN.md) line 1305; design only, not implementation or execution evidence.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 86 source evidence: Planned module, absent at the pin. MANUFACTURING-DESIGN.md line 1305 specifies src/quality/release/quality_hold.rs.

Required behavior: Fence future acceptance by current hold and version; earlier facts remain immutable.

Revision 62 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): Planned module named on line 1305 of the pinned master; no implementation at this path.
Proposed qualified behavior: Compare current lot hold/permissions immediately before movement or output release; allow safe reason readback only.

Reconciliation rule: A supplied hold record preserves active and historical revisions without treating a proposed change as release.

# Integration

```text
authorized supplier, production or measurement evidence
   ↓
stop eligibility at release fence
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

Historical named case `PMX08` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1353.

File-specific proposed acceptance (NotRun): Hold H exists at revision 1; proposed revision 2 lacks evidence, so H remains historical/current as supplied.

Proposed acceptance IDs PMX08, PMX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-15 (NotRun): Change acceptance evidence so a previously accepted lot is later disputed. Expected: Append hold and correction immediately at current authority; retain original receipt and independently qualify reversal.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md**, line 1305. No Rust implementation exists at the pinned path.


### Revision 86: quality hold for manufacturing

**Planned; NotRun.** See [MANUFACTURING-DESIGN.md](../../../MANUFACTURING-DESIGN.md), pinned blob `55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2`, line 1305.

Fence future acceptance by current hold and version; earlier facts remain immutable.

Acceptance: MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-15 (NotRun): Change acceptance evidence so a previously accepted lot is later disputed. Expected: Append hold and correction immediately at current authority; retain original receipt and independently qualify reversal.
