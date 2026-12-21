# Ownership

This file owns documentary aggregate performance report metadata for civilian concession review. Exact planned Rust target `rust/crates/domains/transport/src/concessions/concession_performance.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1876 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1876)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own scoring people, assessing operational compliance, planning services or altering contract state. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Keep supplied numerator, denominator and observation coverage distinct; incomplete coverage cannot become a final population result or legal compliance score.

# Integration

```text
external anonymized aggregate report
   ↓
concession report reader
   ↓
administrative review summary
```

# Scalability

No semantic limit is imposed on aggregate report editions and metrics. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ReportRef, MetricId, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `DenominatorMissing`, `CoverageIncomplete`, `UnitConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ReportRef`, `MetricRef`, `ReportedNumerator`, `ReportedDenominator`, `CoverageStatus`, `SourceEdition` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** A synthetic report claims 7 documented outcomes across 10 expected records, with only 8 observed. Reader shows 7 reported, 8 covered, 10 expected, not final compliance or an operational decision. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-H](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-h); the reference explains the owner boundary but does not certify implementation.
