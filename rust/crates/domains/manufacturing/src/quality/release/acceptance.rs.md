# Ownership

This file owns scoped accepted output proof.

Exact planned location: [pinned master](../../../MANUFACTURING-DESIGN.md) line 1308; design only, not implementation or execution evidence.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 86 source evidence: Planned module, absent at the pin. MANUFACTURING-DESIGN.md line 1308 specifies src/quality/release/acceptance.rs.

Required behavior: Bind hard evidence and original lot/version to disjoint accepted portions; replay does not increase eligible output.

Revision 62 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): Planned module named on line 1308 of the pinned master; no implementation at this path.
Proposed qualified behavior: Authorize exact accepted/held split with criteria and source IDs, never infer stock, cost or payment authority.

Reconciliation rule: A recorded acceptance references source item and review revision without claiming physical release or execution.

# Integration

```text
authorized supplier, production or measurement evidence
   ↓
scoped accepted output proof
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

Historical named case `PMX07` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1352.

File-specific proposed acceptance (NotRun): Review record accepted but independent release receipt is missing; status remains accepted only.

Proposed acceptance IDs PMX07, PMX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md**, line 1308. No Rust implementation exists at the pinned path.


### Revision 86: acceptance for manufacturing

**Planned; NotRun.** See [MANUFACTURING-DESIGN.md](../../../MANUFACTURING-DESIGN.md), pinned blob `55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2`, line 1308.

Bind hard evidence and original lot/version to disjoint accepted portions; replay does not increase eligible output.

Acceptance: MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage.
