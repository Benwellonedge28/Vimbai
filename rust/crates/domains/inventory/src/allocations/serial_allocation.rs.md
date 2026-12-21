# Ownership

This file owns administrative serial-number allocation evidence for ordinary office supplies. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/serial_allocation.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 824 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L824)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own physical possession, transferring ownership, serial assignment, or actual allocation. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Serial reference is typed, item-scoped and unique within one reported-document edition; repeated occurrences are visible conflicts, not two available assets.

# Integration

```text
supplied stationery serial report references
   ↓
serial allocation evidence reader
   ↓
administrative inventory reconciliation
```

# Scalability

No semantic limit is imposed on serial references and reported editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ItemId, SerialId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `DuplicateSerialRef`, `MissingItemId`, `ScopeMismatch`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `SerialId`, `ItemId`, `AllocationRef`, `SourceEdition`, `EvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Report R lists same labelled calculator serial S twice with identical item identity; reader marks duplicate evidence and does not count two individual assets or infer possession. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
