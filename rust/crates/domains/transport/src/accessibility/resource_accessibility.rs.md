# Ownership

This file owns documentary accessibility attributes from a supplied anonymous public-service resource listing. Exact planned Rust target `rust/crates/domains/transport/src/accessibility/resource_accessibility.rs` is identified by the [owning design](../../TRANSPORT-DESIGN.md) at line 2029 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2029)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own assessing personal mobility, selecting vehicles, recommending travel, or controlling resources. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Attribute status preserves declared evidence source and edition; a missing attribute cannot become compatible or incompatible, and reader does not choose a resource.

# Integration

```text
published anonymous resource descriptor
   ↓
resource metadata reader
   ↓
administrative catalogue review
```

# Scalability

No semantic limit is imposed on resource-description editions and attributes. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ResourceRef, AttributeRef, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `AttributeUnknown`, `EditionMismatch`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `ResourceRef`, `AttributeRef`, `DeclaredStatus`, `SourceEdition`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Synthetic public resource listings R1 and R2 both carry label generic service; only R1 has an externally supplied information reference. Reader describes known reference and unknown R2, no recommendation. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [T125-I](../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-i); the reference explains the owner boundary but does not certify implementation.
