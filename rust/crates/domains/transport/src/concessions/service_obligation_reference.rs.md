# Ownership

This file owns a read-side administrative obligation-document reference for a civilian concession. Exact planned Rust target `rust/crates/domains/transport/src/concessions/service_obligation_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1875 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1875)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own defining legal obligations, assessing compliance, scheduling or dispatching services. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Preserve externally documented obligation ID and edition, independently supplied status and linked agreement; a newer agreement edition cannot overwrite historical obligation references.

# Integration

```text
independently supplied civilian agreement schedule references
   ↓
service obligation document reader
   ↓
concession administrative register
```

# Scalability

No semantic limit is imposed on obligation references and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AgreementRef, ObligationRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `AgreementMismatch`, `MissingObligationRef`, `EditionConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AgreementRef`, `ObligationRef`, `Edition`, `ExternalStatus`, `EvidenceCoverage` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** An obligation note O1 belongs to agreement A1; amended A2 has only a proposed reference O2 with no external review. Reader separates A1/O1 and A2/O2, makes no compliance or service claim. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-H](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-h); the reference explains the owner boundary but does not certify implementation.
