# Ownership

This file owns the owner-local facade for ordinary stock reported losses, measurement discrepancies and protected opaque review-document references. Exact planned Rust target `rust/crates/domains/inventory/src/losses/mod.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 1448 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L1448)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own physical disposition, identifying offenders, adverse action, claims, stock mutation or accounting recognition. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Children distinguish reported discrepancy, loss observation, proposed disposition, externally evidenced completion and value. Protected evidence is opaque and no culpability or recovery follows from discrepancy.

Exact direct owner-local child contracts: [`loss_record.rs.md`](loss_record.rs.md), [`shrinkage_observation.rs.md`](shrinkage_observation.rs.md), [`spoilage_record.rs.md`](spoilage_record.rs.md), [`breakage_record.rs.md`](breakage_record.rs.md), [`missing_stock.rs.md`](missing_stock.rs.md), [`suspected_theft_evidence.rs.md`](suspected_theft_evidence.rs.md), [`measurement_difference.rs.md`](measurement_difference.rs.md), [`insurance_claim_binding.rs.md`](insurance_claim_binding.rs.md), [`loss_reconciliation.rs.md`](loss_reconciliation.rs.md).

# Integration

```text
supplied stationery loss and count records
   ↓
loss observation facade
   ↓
administrative inventory reconciliation
```

# Scalability

No semantic limit is imposed on loss observations and review-reference revisions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ItemId, LotId, ObservationId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MeasurementConflict`, `MissingDispositionReceipt`, `UnresolvedValue`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `LossReadRef`, `LotRef`, `ReportedQuantity`, `Unit`, `EvidenceStatus`, `ReviewRefPresence` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Stationery lot count difference 3 and separate opaque review note only; report discrepancy and unresolved disposition/value. No person inference or stock or financial change. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
