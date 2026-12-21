# Ownership

This file owns opaque administrative references to independently supplied civilian service assistance-document metadata. Exact planned Rust target `rust/crates/domains/transport/src/accessibility/assistance_binding.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 2032 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2032)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own describing a person's disability, assistance needs, determining eligibility, dispatching assistance or granting access. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Bind only externally supplied generic service-document reference, source edition and declared coverage; do not accept personal identifiers, health attributes, actual journey IDs, precise locations or assistance instructions; missing reference remains unbound.

# Integration

```text
public service administrative resource-description references
   ↓
assistance document binding reader
   ↓
catalogue documentation reviewer
```

# Scalability

No semantic limit is imposed on opaque generic service-document references and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ServiceDocumentRef, AssistanceDocRef, SourceEdition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ReferenceMissing`, `EditionConflict`, `UnsupportedDescriptor`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ServiceDocumentRef`, `AssistanceDocRef`, `Edition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic public service description S1 mentions document reference A1 and amended S2 has no reference. Reader shows A1 present for S1 and missing for S2, without exposing content or assigning anyone assistance. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-I](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-i); the reference explains the owner boundary but does not certify implementation.
