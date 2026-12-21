# Ownership

This file owns opaque supplied documentary evidence links for concession report editions. Exact planned Rust target `rust/crates/domains/transport/src/concessions/concession_evidence.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1877 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1877)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own issuing permits, determining performance compliance, identifying people or inferring legal rights. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Evidence links retain independent document kind, scope and edition; missing references must not become completed reports; no sensitive document payload is inferred or printed.

# Integration

```text
externally supplied agreement and report references
   ↓
concession evidence reader
   ↓
administrative concession review
```

# Scalability

No semantic limit is imposed on documentary evidence links and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ContractRef, EvidenceRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingEvidenceRef`, `ScopeMismatch`, `EditionUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ContractRef`, `ReportRef`, `EvidenceRef`, `DocumentKind`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic C1 report points to opaque evidence E; separate C2 report has same display caption but no reference. Reader exposes C1 reference and C2 unresolved, no content or legal qualification. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-H](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-h); the reference explains the owner boundary but does not certify implementation.
