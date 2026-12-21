# Ownership

This file owns documentary consistency evidence for public anonymous accessibility metadata, not a capability or individualized suitability determination. Exact planned Rust target `rust/crates/domains/transport/src/accessibility/accessibility_validation.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 2033 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2033)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own actual accessibility certification, legal compliance, assessing people, routing or booking. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Validation checks generic publication-reference identity, version and coverage only; a complete document does not establish physical accessibility or individual fit; incomplete references cannot yield a positive capability claim.

# Integration

```text
supplied public generic service attribute documentation
   ↓
accessibility document consistency report
   ↓
catalogue metadata reviewer
```

# Scalability

No semantic limit is imposed on attribute records and source editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `CatalogueRef, AttributeId, Edition, DescriptionRef`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingEvidenceRef`, `EditionMismatch`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `CatalogueRef`, `AttributeRef`, `SourceEdition`, `CoverageStatus`, `DocumentFinding`, `PhysicalStatusUnknown` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic public attribute listing references two descriptions, one missing and one present. Report incomplete documentary coverage and actual suitability unknown; no route recommendation, person assessment or booking. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-I](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-i); the reference explains the owner boundary but does not certify implementation.
