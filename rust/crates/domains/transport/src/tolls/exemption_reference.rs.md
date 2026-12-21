# Ownership

This file owns versioned opaque administrative reference to externally supplied charge-exemption paperwork. Exact planned Rust target `rust/crates/domains/transport/src/tolls/exemption_reference.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 1958 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1958)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own deciding entitlement, legal qualification, issuing waiver or reducing charges. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Only report independently provided documentary status and exact source charge-reference binding; an unrelated or proposed document does not establish issued waiver.

# Integration

```text
supplied synthetic exemption document refs
   ↓
exemption-reference reader
   ↓
administrative charge-reconciliation reviewer
```

# Scalability

No semantic limit is imposed on opaque exemption references and status editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, ChargeRef, ExemptionDocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ExemptionDocumentMissing`, `ChargeScopeConflict`, `StatusUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ChargeRef`, `ExemptionDocumentRef`, `ExternalStatus`, `Edition`, `EvidenceCoverage` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic charge A has proposed exemption X; unrelated charge B links opaque issued-note reference Y. Reader reports X proposed and Y linked only to B, never changes payable amounts or waives A. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-G](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-g); the reference explains the owner boundary but does not certify implementation.
