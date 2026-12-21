# Ownership

This file owns the owner-local read-side facade for concession agreement, rights-document reference, obligation, aggregate report and evidence metadata. Exact planned Rust target `rust/crates/domains/transport/src/concessions/mod.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1872 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1872)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own creating or granting operating rights, route or transport decisions, service control or compliance adjudication. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Each child's documentary identity and edition remain distinct; presence of a contract or review note establishes neither legal authorization nor service operation.

Exact direct owner-local child contracts: [`concession_contract_reference.rs.md`](concession_contract_reference.rs.md), [`operating_right_reference.rs.md`](operating_right_reference.rs.md), [`service_obligation_reference.rs.md`](service_obligation_reference.rs.md), [`concession_performance.rs.md`](concession_performance.rs.md), [`concession_evidence.rs.md`](concession_evidence.rs.md).

# Integration

```text
synthetic or externally supplied civilian concession document references
   ↓
concession documentation facade
   ↓
administrative records reader
```

# Scalability

No semantic limit is imposed on concession records and reference editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ContractRef, DocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingDocument`, `ScopeMismatch`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ConcessionReadRef`, `ContractRef`, `RightsDocumentRef`, `ObligationRef`, `AggregateReportRef`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Concession record C has agreement reference plus draft obligation schedule but no independently supplied rights document; facade reports both references and explicit unknown rights evidence, not an authority determination. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-H](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-h); the reference explains the owner boundary but does not certify implementation.
