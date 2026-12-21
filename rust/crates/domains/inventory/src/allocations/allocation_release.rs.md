# Ownership

This file owns an externally supplied cancellation or release-document reference alongside the original stationery allocation evidence. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/allocation_release.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 827 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L827)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own releasing an allocation, changing availability, initiating cancellation, or updating custody. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

A release proposal is not a completed release; only the supplied independent receipt is recorded as such; missing quantity and scope remain unresolved.

# Integration

```text
allocation documentation and release report reference
   ↓
release documentation reader
   ↓
allocation history reader
```

# Scalability

No semantic limit is imposed on release references and historical revisions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AllocationId, ReleaseDocumentId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ReleaseReceiptMissing`, `OriginalScopeMismatch`, `AmountUnitConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AllocationId`, `ReleaseDocumentRef`, `ReportedAmount`, `Unit`, `DocumentStatus`, `Revision` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Allocation note records 5 paper packs; release request for 2 has no receipt. Report proposed release 2 and completed release unknown, retaining original paperwork. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
