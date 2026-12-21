# Ownership

This file owns an inert draft subsidy claim worksheet referencing independently supplied aggregate evidence. Exact planned Rust target `rust/crates/domains/transport/src/subsidies/subsidy_claim_input.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1884 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1884)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own preparing completed applications for actual submission, individual eligibility decisions, claiming or paying funds. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Documented draft amount/count and externally received supporting aggregate reports remain separate; no total can be qualified while scope or coverage is missing.

# Integration

```text
supplied anonymized service count and administrative worksheet
   ↓
draft claim metadata reader
   ↓
administrative review
```

# Scalability

No semantic limit is imposed on draft worksheet rows and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, WorksheetId, Edition, RowId`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingEvidenceRef`, `MixedCurrency`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `WorksheetRef`, `AgreementRef`, `AggregateEvidenceRef`, `DraftAmount`, `Currency`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic worksheet contains EUR20 proposed against aggregate count 4 and no verified evidence for one line; read displays proposed EUR20 and incomplete coverage, no claim submission or payment. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T123-I](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-i); the reference explains the owner boundary but does not certify implementation.
