# Ownership

This file owns administrative interval metadata for documented stationery storage receipt and observation timestamps. Exact planned Rust target `rust/crates/domains/inventory/src/storage_operations/storage_duration.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 778 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L778)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own physical placement, actual location tracking, handling decisions or storage charging. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Elapsed interval is a difference of supplied same-scope timestamps, and absent or reversed endpoint yields unknown rather than now or zero; no holding-charge inference.

# Integration

```text
externally supplied storage receipt and stock observation references
   ↓
storage-duration metadata reader
   ↓
administrative inventory summary
```

# Scalability

No semantic limit is imposed on interval records, receipt/observation references. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ItemId, LotId, ReceiptId, ObservationId`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingEndpoint`, `ReversedInterval`, `ScopeMismatch`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ReceiptRef`, `ObservationRef`, `StartTime`, `EndTime`, `TimeBasis`, `DurationStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Office paper receipt timestamp day 1 at 09:00 and documented observation day 3 at 09:00 yields two days; a second record has missing end, returns unknown and no cost. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
