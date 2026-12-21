# Ownership

This file owns externally supplied anonymous historical aggregate travel-duration descriptor with exact units and evidence metadata. Exact planned Rust target `rust/crates/domains/transport/src/traffic/travel_time_observation.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1794 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1794)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own routing, predicting actual arrival, recording individual journeys, monitoring or driving guidance. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Distinguish reported aggregate estimate and independently supplied aggregate measured-duration summary by record kind; missing unit or coverage stays unresolved. No personal journey, coordinates, real-time or predictive output.

# Integration

```text
anonymized historical aggregate duration report
   ↓
historical duration descriptor reader
   ↓
public summary metadata catalogue
```

# Scalability

No semantic limit is imposed on duration descriptors and aggregate source editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ReportRef, MetricRef, RecordKind, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `UnitMissing`, `RecordKindUnknown`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AnonymousAggregateReportRef`, `RecordKind`, `ReportedDuration`, `Unit`, `SourceEdition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic aggregate report A carries estimate 10 minutes; report B carries measured aggregate 12 minutes, independent edition. Reader displays both categories, not individual ETA, planning or actual arrival. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T126-H](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h); the reference explains the owner boundary but does not certify implementation.
