# Ownership

This file owns separate hold and exception evidence.

Exact planned location: [pinned master](../../../MANUFACTURING-DESIGN.md) line 1295; design only, not implementation or execution evidence.

# Does not own

This file does not own independent stock, financial or external effects outside this lane.

# Invariants

Revision 86 source evidence: Planned module, absent at the pin. MANUFACTURING-DESIGN.md line 1295 specifies src/quality/nonconformance/disposition.rs.

Required behavior: Require authorized exact scoped disposition before allowing rework, scrap or stock eligibility.

Revision 62 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): Planned module named on line 1295 of the pinned master; no implementation at this path.
Proposed qualified behavior: Retain disposition revision and affected units; no auto-release, financial claim or discarded stock on issue record.

Reconciliation rule: Observed disposition record identifies the exact nonconformance and decision revision, distinct from any resulting effect.

# Integration

```text
authorized supplier, production or measurement evidence
   ↓
separate hold and exception evidence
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

File-specific proposed acceptance (NotRun): Disposition D1 references issue N1 and D2 references N2; no cross-association from shared label.

Proposed acceptance IDs PMX08, PMX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. MC86-15 (NotRun): Change acceptance evidence so a previously accepted lot is later disputed. Expected: Append hold and correction immediately at current authority; retain original receipt and independently qualify reversal.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md**, line 1295. No Rust implementation exists at the pinned path.


### Revision 86: disposition for manufacturing

**Planned; NotRun.** See [MANUFACTURING-DESIGN.md](../../../MANUFACTURING-DESIGN.md), pinned blob `55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2`, line 1295.

Require authorized exact scoped disposition before allowing rework, scrap or stock eligibility.

Acceptance: MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. MC86-15 (NotRun): Change acceptance evidence so a previously accepted lot is later disputed. Expected: Append hold and correction immediately at current authority; retain original receipt and independently qualify reversal.
