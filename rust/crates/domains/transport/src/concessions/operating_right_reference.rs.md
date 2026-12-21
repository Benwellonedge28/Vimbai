# Ownership

This file owns opaque externally supplied civilian operating-right document reference and coverage status. Exact planned Rust target `rust/crates/domains/transport/src/concessions/operating_right_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1874 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1874)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own allocating routes, granting rights, validating legal authority or permitting operation. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

An externally supplied document reference is a documentary link only; missing edition or mismatched agreement link remains unresolved rather than establishing an operating right.

# Integration

```text
supplied administrative concession document references
   ↓
operating-right reference reader
   ↓
concession documentation reviewer
```

# Scalability

No semantic limit is imposed on opaque rights-document references. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ContractRef, RightsDocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingDocument`, `ConflictingContractRef`, `EditionUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ContractRef`, `RightsDocumentRef`, `Edition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic agreement C links one opaque document D and one missing reference for an amended edition; reader shows D linked to original only and amended unresolved, with no right or operation inferred. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-H](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-h); the reference explains the owner boundary but does not certify implementation.
