# Ownership

This file owns anonymized historical aggregate civilian toll usage-report metadata and independently supplied source-edition references. Exact planned Rust target `rust/crates/domains/transport/src/tolls/toll_usage_observation.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1955 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1955)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own observing real movement, linking journeys or persons, navigation, charge collection or actual passage validation. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Accept only synthetic/aggregate historical source-record references, reported count and coverage; no coordinates, vehicle IDs, personal locations or time-specific individual passages. Reported count is not separately verified passage, charge, waiver or settlement.

# Integration

```text
externally supplied anonymous historical toll usage aggregate
   ↓
historical usage report reader
   ↓
administrative summary reader
```

# Scalability

No semantic limit is imposed on aggregate source report editions and observation cuts. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ReportRef, AggregateScopeRef, SourceEdition, CutRef`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ReportMissing`, `CoverageIncomplete`, `ScopeConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AnonymousAggregateReportRef`, `AggregateScopeRef`, `ReportedCount`, `SourceEdition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic anonymous aggregate period P1 reports seven historical usage records, P2 has no aggregate. Reader shows seven reported and P2 unknown, but no individual passage or charge inferred. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-G](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-g); the reference explains the owner boundary but does not certify implementation.
