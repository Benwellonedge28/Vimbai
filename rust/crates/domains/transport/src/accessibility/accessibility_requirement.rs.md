# Ownership

This file owns anonymous published civilian service accessibility-requirement document metadata. Exact planned Rust target `rust/crates/domains/transport/src/accessibility/accessibility_requirement.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 2028 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2028)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own determining individual disability, routing, advice on physical accessibility or accepting bookings. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

A published requirement reference is documentary metadata only; distinguish absent, unknown and independently described capability, without personal profiles.

# Integration

```text
published synthetic service attribute documents
   ↓
accessibility requirement reader
   ↓
administrative catalogue summary
```

# Scalability

No semantic limit is imposed on public attribute references and editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ServiceRef, AttributeRef, SourceEdition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingAttributeRef`, `EditionUnknown`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ServiceRef`, `RequirementDocRef`, `SourceEdition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Generic synthetic service S has a published accessible-information document; another lacks attribute metadata. Reader reports document available versus unknown, not individual suitability or journey recommendation. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-I](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-i); the reference explains the owner boundary but does not certify implementation.
