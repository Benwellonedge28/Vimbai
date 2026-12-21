# Ownership

This file owns partial allocation evidence summary for ordinary stationery purchase paperwork. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/partial_allocation.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 826 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L826)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own reserving residual quantity, retrying allocation, physical dispatch or stock effects. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Compare independently reported quantities to requested quantity with exact shared unit; unresolved residual is documentary, not a new allocation or availability claim.

# Integration

```text
documented request and independent partial allocation receipts
   ↓
partial allocation summary
   ↓
purchase-document reader
```

# Scalability

No semantic limit is imposed on receipt IDs and request lines. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, RequestId, LineId, ReceiptId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MixedUnits`, `ReceiptOverage`, `DuplicateReceipt`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `RequestId`, `LineId`, `RequestedAmount`, `ReportedAmount`, `Unit`, `ReceiptRef`, `EvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Paper request for 10 packs and independent receipts of 4 and 3; reader reports 7 evidenced and 3 unresolved; duplicate receipt ID does not make 11. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
