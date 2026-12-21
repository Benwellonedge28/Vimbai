# Ownership

This file owns an ordinary stationery allocation-document record by allocation ID, Book, requested quantity, independently reported receipt, unit and document revision. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/allocation.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 820 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L820)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own issuing reservations, stock writes or physical handling. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Reported allocation quantity has an exact native unit; request and independently supplied allocation receipt are not interchangeable; allocation ID is scoped to Book.

# Integration

```text
approved order paperwork and externally supplied allocation receipt
   ↓
allocation document registry
   ↓
order-summary reader
```

# Scalability

No semantic limit is imposed on allocation IDs, receipt references and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, allocation ID, revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `DuplicateAllocationDocument`, `QuantityUnitConflict`, `ReceiptMissing`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AllocationId`, `BookId`, `ItemId`, `RequestedQuantity`, `ReportedReceiptRef`, `Unit`, `Revision` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** A1 requests 8 paper packs; separate receipt A1 reports 5 packs. Read summary displays 8 requested and 5 reported; no receipt for remaining 3, no stock effect. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
