# Ownership

This file owns independently supplied anonymized aggregate service-eligibility count document references. Exact planned Rust target `rust/crates/domains/transport/src/subsidies/eligible_service_fact.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1882 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1882)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own evaluating passengers, identifying persons, determining eligibility or initiating claims. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Reported aggregate count is a supplied observation, not an eligibility decision; distinguish known count, missing coverage and source edition, without passenger-level information.

# Integration

```text
externally supplied anonymous aggregate service report
   ↓
service fact report reader
   ↓
administrative subsidy review
```

# Scalability

No semantic limit is imposed on aggregate report editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AgreementRef, ReportRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `CoverageUnknown`, `AgreementMismatch`, `CountInvalid`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AgreementRef`, `AggregateReportRef`, `ReportedCount`, `CoverageStatus`, `SourceEdition` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic community report E1 externally records 4 covered eligible events and 2 missing records; reader exposes 4 reported with incomplete coverage, not eligibility decision or claim. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T123-I](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-i); the reference explains the owner boundary but does not certify implementation.
