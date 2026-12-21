# Ownership

This file owns owner-local facade for aggregate civilian subsidy agreement-document references, externally reported service evidence, anonymous eligibility-evidence references, draft worksheets and reconciliation metadata. Exact planned Rust target `rust/crates/domains/transport/src/subsidies/mod.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1880 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1880)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own eligibility determinations, profiling, claims submission, service dispatch, payment or accounting recognition. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Preserve each child's independently supplied aggregate source and edition; documentary references cannot establish a passenger entitlement or actual service; draft amount, acknowledgement and settlement evidence remain separate. Never accept person-level data.

Exact direct owner-local child contracts: [`subsidy_agreement_reference.rs.md`](subsidy_agreement_reference.rs.md), [`eligible_service_fact.rs.md`](eligible_service_fact.rs.md), [`passenger_eligibility_reference.rs.md`](passenger_eligibility_reference.rs.md), [`subsidy_claim_input.rs.md`](subsidy_claim_input.rs.md), [`service_delivery_evidence.rs.md`](service_delivery_evidence.rs.md), [`subsidy_reconciliation.rs.md`](subsidy_reconciliation.rs.md).

# Integration

```text
anonymous external aggregate administrative documents
   ↓
subsidy metadata facade
   ↓
documentary reconciliation reader
```

# Scalability

No semantic limit is imposed on agreement, worksheet, anonymous aggregate report and receipt reference editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AgreementRef, DocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingEvidenceRef`, `ScopeConflict`, `ReceiptUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `SubsidyReadRef`, `AgreementRef`, `AggregateServiceRef`, `AggregateEligibilityRef`, `WorksheetRef`, `ReceiptRef`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic aggregate worksheet references summary service report and missing eligibility report with USD20 proposed and acknowledgement only. Reader reports incomplete evidence and settlement unknown, no eligibility, claim or payment. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T123-I](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-i); the reference explains the owner boundary but does not certify implementation.
