# Ownership

This file owns owner-local read-side facade for generic published accessibility-requirement, resource/facility description, catalogue journey descriptors, assistance-reference and consistency-report metadata. Exact planned Rust target `rust/crates/domains/transport/src/accessibility/mod.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 2027 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2027)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own assessing disability, selecting travel options for people, accessibility certification or actual booking. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Child contracts preserve public generic document identity, version, declaration and coverage separately. Record-only validation does not certify a resource, facility or journey for a person. Absent descriptions remain unknown, with no personal or sensitive inputs.

Exact direct owner-local child contracts: [`accessibility_requirement.rs.md`](accessibility_requirement.rs.md), [`resource_accessibility.rs.md`](resource_accessibility.rs.md), [`facility_accessibility.rs.md`](facility_accessibility.rs.md), [`journey_accessibility.rs.md`](journey_accessibility.rs.md), [`assistance_binding.rs.md`](assistance_binding.rs.md), [`accessibility_validation.rs.md`](accessibility_validation.rs.md).

# Integration

```text
published anonymous generic service documentation
   ↓
accessibility metadata facade
   ↓
catalogue evidence reader
```

# Scalability

No semantic limit is imposed on public description references and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `CatalogueRef, ServiceDescriptorRef, DocumentRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingDescription`, `EditionConflict`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AccessibilityReadRef`, `RequirementDocRef`, `ResourceDescriptionRef`, `FacilityDescriptionRef`, `SegmentDescriptorRef`, `AssistanceRef`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Generic catalogue has requirements and facility description for one segment but missing another and no assistance-document reference. Reader exposes coverage as partial, no personal fit, actual accessibility, booking or travel action. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-I](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-i); the reference explains the owner boundary but does not certify implementation.
