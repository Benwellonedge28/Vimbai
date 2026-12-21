# Ownership

This file owns read-only externally supplied community-service subsidy agreement reference and edition metadata. Exact planned Rust target `rust/crates/domains/transport/src/subsidies/subsidy_agreement_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1881 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1881)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own granting subsidies, assessing applicant eligibility, payment, claims submission or legal qualification. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

An agreement record is an opaque document reference; proposed, reviewed and externally reported agreement status remain distinct from actual service obligations and settlement.

# Integration

```text
supplied subsidy document references
   ↓
subsidy agreement-reference reader
   ↓
administrative reconciliation reader
```

# Scalability

No semantic limit is imposed on agreement references and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AgreementRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `AgreementMissing`, `EditionConflict`, `ScopeMismatch`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AgreementRef`, `SourceEdition`, `ExternalDocumentStatus`, `ReferenceCoverage` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic A1 reviewed agreement note, A2 proposed amendment; read summary retains both and no payment or eligibility established. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T123-I](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-i); the reference explains the owner boundary but does not certify implementation.
