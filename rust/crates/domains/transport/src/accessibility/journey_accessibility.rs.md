# Ownership

This file owns documentary accessibility coverage over a declared generic civilian service catalogue's public segment-description references. Exact planned Rust target `rust/crates/domains/transport/src/accessibility/journey_accessibility.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 2031 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2031)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own individual disability or suitability decisions, journey planning, selecting routes, actual travel or booking. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Catalogue segment descriptions remain individually scoped, source-editioned and documentary; missing public description marks the catalogue coverage incomplete, not an inaccessible segment or actionable journey recommendation.

# Integration

```text
published synthetic service-description references
   ↓
catalogue accessibility coverage reader
   ↓
public documentation reviewer
```

# Scalability

No semantic limit is imposed on catalogue segment references and description editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `CatalogueEdition, SegmentDescriptorId, EvidenceRef, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingDescription`, `EditionMismatch`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `CatalogueRef`, `SegmentDescriptorRef`, `DescriptionRef`, `CoverageStatus`, `SourceEdition` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Generic catalogue S lists public segment description refs D1 and D2. D1 is present and D2 unavailable. Reader reports one documented and one unknown, not a travel route or individual accessibility determination. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-I](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-i); the reference explains the owner boundary but does not certify implementation.
