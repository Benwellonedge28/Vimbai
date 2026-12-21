# Ownership

This file owns read-only structural evidence report comparing declared legacy Inventory schema mappings. Exact planned Rust target `rust/crates/domains/inventory/src/compatibility/compatibility_verification.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 3287 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3287)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own certifying runtime compatibility, executing migration, or altering owner data. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Each required mapped field must have evidence; document-level success does not establish runtime pass, and unsupported fields remain explicit.

# Integration

```text
reviewed source/target schema metadata and mapping reference
   ↓
compatibility verification report
   ↓
implementation-readiness reviewer
```

# Scalability

No semantic limit is imposed on field comparisons and mapping evidence revisions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `MappingId, Edition, FieldId`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingFieldMapping`, `DuplicateFieldId`, `RuntimeNotRun`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `MappingRef`, `SourceSchemaRef`, `TargetSchemaRef`, `FieldEvidence`, `DocumentStatus`, `RuntimeTestStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Three legacy fields have two documented mappings and one missing. Report two mapped, one unresolved, runtime NotRun, not full compatibility. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
