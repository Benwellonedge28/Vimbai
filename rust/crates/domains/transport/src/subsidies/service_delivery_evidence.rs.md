# Ownership

This file owns opaque independently supplied aggregate civilian service-report evidence references. Exact planned Rust target `rust/crates/domains/transport/src/subsidies/service_delivery_evidence.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1885 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1885)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own actual service dispatch, tracking individuals, validating passenger behavior or invoking external provider. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Aggregate record identity, source cut and coverage remain separate from agreement and payment status; missing service evidence remains unknown rather than no service.

# Integration

```text
independently supplied anonymized aggregate report refs
   ↓
service evidence reader
   ↓
subsidy documentary reconciliation
```

# Scalability

No semantic limit is imposed on aggregate service evidence references. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AgreementRef, ReportRef, CutRef`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingSourceCut`, `ReportScopeConflict`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AgreementRef`, `AggregateEvidenceRef`, `SourceCutRef`, `ReportedCount`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic month M has eight aggregate service reports and no report for month N; reader shows M eight reported and N unknown, does not infer any actual journey or payment. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T123-I](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-i); the reference explains the owner boundary but does not certify implementation.
