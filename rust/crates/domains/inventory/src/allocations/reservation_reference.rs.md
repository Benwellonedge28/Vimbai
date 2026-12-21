# Ownership

This file owns opaque reservation evidence references beside ordinary stationery allocation records. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/reservation_reference.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 822 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L822)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own creating, extending, releasing or validating authority for reservations. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Matching display labels do not imply matching reservation evidence; Book, ItemId, and reference identity must agree, and missing evidence remains unknown.

# Integration

```text
independently supplied reservation document reference
   ↓
reservation reference reader
   ↓
allocation evidence summary
```

# Scalability

No semantic limit is imposed on reference editions, linked allocations. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ReservationRef, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ScopeMismatch`, `MissingReference`, `UnresolvedReceipt`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ReservationRef`, `BookId`, `ItemId`, `SourceEdition`, `EvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Order paperwork A and B each display reservation R, but their Book IDs differ. The A reference remains scoped to A, B is unresolved and no reservation is created. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
