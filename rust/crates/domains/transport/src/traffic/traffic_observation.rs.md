# Ownership

This file owns externally supplied anonymous historical public aggregate traffic-report reference and declared coverage metadata. Exact planned Rust target `rust/crates/domains/transport/src/traffic/traffic_observation.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1791 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1791)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own collecting live traffic, identifying vehicles or persons, assessing real routes, navigation, or dispatch. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Preserve historical aggregate source edition, documented observation cut and coverage; missing aggregate is unknown rather than zero. No precise personal location, journey, vehicle or current traffic information accepted.

# Integration

```text
externally supplied anonymized historical aggregate document
   ↓
traffic aggregate descriptor reader
   ↓
public historical report catalogue
```

# Scalability

No semantic limit is imposed on aggregate report editions and historical cuts. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ReportRef, Edition, HistoricalCutRef, MetricRef`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingCut`, `CoverageUnknown`, `UnitConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AnonymousAggregateReportRef`, `MetricRef`, `SourceEdition`, `HistoricalCutRef`, `ReportedCount`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic public report R1 lists monthly aggregate count 12 and next edition R2 omits count; R1 remains 12 and R2 unknown. No live conditions, individual movement or action inferred. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T126-H](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h); the reference explains the owner boundary but does not certify implementation.
