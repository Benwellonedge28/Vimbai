# Ownership

This file owns read-only location-reference metadata from independently supplied stationery allocation reports. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/location_allocation.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 825 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L825)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own location selection, navigation, stock placement or movement. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Reported quantity for one location must remain separate from an unknown location or another warehouse even if location labels agree.

# Integration

```text
external allocation report with location reference
   ↓
location allocation reader
   ↓
warehouse paperwork summary
```

# Scalability

No semantic limit is imposed on reported location links and snapshots. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, WarehouseId, LocationId, AllocationRef`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingLocationId`, `WarehouseMismatch`, `QuantityUnitConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `WarehouseId`, `LocationId`, `AllocationRef`, `Quantity`, `Unit`, `CutRef` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Two warehouse records each label a shelf A; report supplies warehouse W1 shelf A, while W2 location is missing. W1 output has reported quantity 6, W2 remains unknown; no placement. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
