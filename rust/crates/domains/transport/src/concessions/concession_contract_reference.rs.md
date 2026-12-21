# Ownership

This file owns versioned references to a civilian public-service concession agreement document, with no contractual determination. Exact planned Rust target `rust/crates/domains/transport/src/concessions/concession_contract_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1873 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1873)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own creating agreements, negotiating terms, granting operating rights or legal assessment. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Retain original contract-reference identity, edition and externally supplied status; different editions remain distinct and a reference alone grants no rights.

# Integration

```text
supplied civilian agreement document reference
   ↓
concession agreement reference reader
   ↓
administrative concession register
```

# Scalability

No semantic limit is imposed on agreement references and revisions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ContractRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingContractRef`, `ConflictingEdition`, `ScopeMismatch`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ContractRef`, `Edition`, `EvidenceStatus`, `SourceRecordRef` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic community-service documents C1 and C2 share label AGREEMENT but different reference and edition; reader exposes separate records without contractual authority or rights. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-H](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-h); the reference explains the owner boundary but does not certify implementation.
