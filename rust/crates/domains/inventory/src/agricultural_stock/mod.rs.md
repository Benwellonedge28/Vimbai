# Ownership

This file owns the owner-local facade for harvested civilian product administrative references, supplied receipt documents, grades and storage-loss evidence. Exact planned Rust target `rust/crates/domains/inventory/src/agricultural_stock/mod.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 2340 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L2340)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own biological valuation, production techniques, harvest operations, stock effects or posting. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Re-exposes typed child records preserving separate biological-asset reference, harvested-produce documentation, reported grade, processing reference and loss evidence; no source receipt confers financial recognition.

Exact direct owner-local child contracts: [`biological_asset_reference.rs.md`](biological_asset_reference.rs.md), [`harvest_reference.rs.md`](harvest_reference.rs.md), [`harvested_produce_receipt.rs.md`](harvested_produce_receipt.rs.md), [`grading_binding.rs.md`](grading_binding.rs.md), [`processing_reference.rs.md`](processing_reference.rs.md), [`storage_loss.rs.md`](storage_loss.rs.md), [`agricultural_stock_reconciliation.rs.md`](agricultural_stock_reconciliation.rs.md).

# Integration

```text
externally supplied agricultural product paperwork
   ↓
agricultural stock facade
   ↓
Inventory administrative evidence readers
```

# Scalability

No semantic limit is imposed on child record types, source-cut sequences and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ProductId, LotId, EvidenceId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingHarvestReceipt`, `LotScopeConflict`, `EvidenceIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AgriculturalStockReadRef`, `ProductLotRef`, `ReceiptRef`, `GradeRef`, `ReportedLossRef`, `EvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** An ordinary maize lot paperwork includes harvest reference H and grade note G but no produce receipt; reader returns both document references and receipt unknown, never creates Inventory or valuation. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
