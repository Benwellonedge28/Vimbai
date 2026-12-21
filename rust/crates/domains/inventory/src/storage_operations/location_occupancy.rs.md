# Ownership

This file owns a read-only record of independently reported stationery storage occupancy measurements. Exact planned Rust target `rust/crates/domains/inventory/src/storage_operations/location_occupancy.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 777 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L777)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own selecting locations, routing, spacing, movement, or physical capacity decisions. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

A reported occupancy snapshot must bind location identity, unit, and source cut; later missing observations do not overwrite historical readings or infer available capacity.

# Integration

```text
external office-supply storage record
   ↓
location occupancy report
   ↓
warehouse-document reader
```

# Scalability

No semantic limit is imposed on location snapshots and source cuts. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, WarehouseId, LocationId, ObservationId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `UnitConflict`, `UnknownCut`, `MissingLocation`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `LocationRef`, `ObservationId`, `ReportedOccupancy`, `Unit`, `SourceCutRef`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Shelf-S report at cut C1 gives 5 boxes, C2 report missing. Reader returns C1 as historical and C2 unknown; no available-space conclusion or placement. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
