# Ownership

This file owns published anonymized accessibility description-document references for civilian service facilities. Exact planned Rust target `rust/crates/domains/transport/src/accessibility/facility_accessibility.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 2030 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2030)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own site inspection, physical accessibility advice, navigation, certifying facility or tracking people. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Show supplied description and review date provenance, not certification; conflicting description editions remain distinct and missing document remains unknown.

# Integration

```text
published facility-description references
   ↓
facility description reader
   ↓
administrative catalogue reader
```

# Scalability

No semantic limit is imposed on documentary facility references and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `FacilityRef, DocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `DescriptionMissing`, `EditionConflict`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `FacilityRef`, `DescriptionRef`, `SourceEdition`, `ReviewDatePresence`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic facility A has description D1 at edition 1 and D2 at edition 2 with unknown review date; both retained, review unknown for D2, no physical certification. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-I](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-i); the reference explains the owner boundary but does not certify implementation.
