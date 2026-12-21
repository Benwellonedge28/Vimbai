# Ownership

This file owns machine usage observations.

Exact planned location: [pinned master](../../../MANUFACTURING-DESIGN.md) line 1101; design only, not implementation or execution evidence.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 62 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): Planned module named on line 1101 of the pinned master; no implementation at this path.
Proposed qualified behavior: Pin meter revision and resource version, distinguish duplicate events and uncertain intervals from measured zero.

Reconciliation rule: Retain supplied administrative usage-duration record with source identity and revision, not an equipment instruction.

# Integration

```text
authorized supplier, production or measurement evidence
   ↓
machine usage observations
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

Historical named case `PMX04` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1349.

File-specific proposed acceptance (NotRun): Two synthetic durations one missing and one zero; preserve distinct observation states.

Proposed acceptance IDs PMX04, PMX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md**, line 1101. No Rust implementation exists at the pinned path.
