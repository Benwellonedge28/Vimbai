# Ownership

This file owns historical aggregate document's declared source-edition and as-of metadata rather than current traffic qualification. Exact planned Rust target `rust/crates/domains/transport/src/traffic/observation_freshness.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1796 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1796)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own live collection, live tracking, choosing routes, estimating current movement or admitting operational telemetry. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Display as-of cut and declared review/reference edition; missing cut is unknown, conflicting editions explicit. Historical report never becomes proof of live freshness; no default wall-clock or personal location.

# Integration

```text
supplied anonymous public historical aggregate records
   ↓
historical report as-of metadata reader
   ↓
public catalogue reviewer
```

# Scalability

No semantic limit is imposed on as-of metadata and source editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ReportRef, Edition, CutRef`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `CutMissing`, `ConflictingEdition`, `DateUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AnonymousAggregateReportRef`, `HistoricalCutRef`, `SourceEdition`, `ReviewDatePresence`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic report R1 has cut C1 and a later document R2 lacking its cut; display R1 historical and R2 cut unknown, no claim about current conditions or activity. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T126-H](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h); the reference explains the owner boundary but does not certify implementation.
