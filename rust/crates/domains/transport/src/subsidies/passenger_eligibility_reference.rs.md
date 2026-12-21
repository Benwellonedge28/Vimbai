# Ownership

This file owns opaque independently supplied anonymized aggregate eligibility-evidence report references, not individual passenger records. Exact planned Rust target `rust/crates/domains/transport/src/subsidies/passenger_eligibility_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1883 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1883)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own determining passenger eligibility, identifying or profiling individuals, revealing sensitive traits, applying or paying subsidies. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Reference links one aggregate report edition to its declared agreement and coverage only; this module accepts no person, trait, journey, location or individual entitlement data; absent or mismatched aggregate evidence cannot establish qualifying individual or count.

# Integration

```text
independently supplied anonymous aggregate report metadata
   ↓
subsidy aggregate evidence-reference reader
   ↓
administrative subsidy documentary reviewer
```

# Scalability

No semantic limit is imposed on aggregate evidence references and source editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `AgreementRef, ReportRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ReportMissing`, `AgreementMismatch`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AgreementRef`, `AnonymousAggregateReportRef`, `Edition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic aggregate report E1 linked to agreement A1, while A2 has only same display label and no matching evidence. Reader identifies A1 reference and A2 unresolved, without passenger eligibility or count inferred. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T123-I](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-i); the reference explains the owner boundary but does not certify implementation.
