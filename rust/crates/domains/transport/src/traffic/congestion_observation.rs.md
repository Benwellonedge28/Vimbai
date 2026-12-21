# Ownership

This file owns externally supplied anonymized historical aggregate congestion-report descriptor and source metadata. Exact planned Rust target `rust/crates/domains/transport/src/traffic/congestion_observation.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1792 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1792)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own calculating live congestion, route advice, operational decisions, individual tracking or monitoring. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Preserve documented category/measure and source edition as reported; cannot infer congestion category from missing denominator or treat historical label as current. Accept no precise location or individual vehicle data.

# Integration

```text
supplied synthetic historical public aggregate report
   ↓
historical congestion descriptor reader
   ↓
document metadata reviewer
```

# Scalability

No semantic limit is imposed on anonymous aggregate descriptions and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ReportRef, MetricRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `UnknownCategory`, `MissingReport`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AnonymousAggregateReportRef`, `ReportedCategory`, `MetricRef`, `SourceEdition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Historical report A supplies declared congestion category Q under edition 1; B edition 2 has no category. Reader preserves A and labels B unknown, no current route advice. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T126-H](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h); the reference explains the owner boundary but does not certify implementation.
