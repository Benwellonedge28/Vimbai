# Ownership

This file owns read-only administrative lot-level stationery allocation report binding. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/batch_allocation.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 823 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L823)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own lot selection, physical movement, issuing stock, or reservations. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Reported amount is attributed to exact item and lot ID, not a label shared by other lots, and mismatched references do not contribute.

# Integration

```text
approved allocation paperwork and external lot identity
   ↓
lot allocation binding
   ↓
stock evidence reader
```

# Scalability

No semantic limit is imposed on lot links and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ItemId, LotId, AllocationId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `LotMismatch`, `ItemMismatch`, `UnitConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `LotId`, `ItemId`, `AllocationId`, `ReportedAmount`, `Unit`, `SourceRevision` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Two packs lots with label BLUE, L1 and L2, have separate reported allocations of 2 and 4. L1 query reports 2, not 6, without mutating stock. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
