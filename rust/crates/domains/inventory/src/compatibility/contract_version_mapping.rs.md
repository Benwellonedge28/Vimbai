# Ownership

This file owns reviewed Inventory contract version-map metadata. Exact planned Rust target `rust/crates/domains/inventory/src/compatibility/contract_version_mapping.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 3285 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3285)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own semantic migration, implementation deployment, authorization or record changes. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

A mapping is directional, version-specific and preserves unmapped status; inverse conversion is not implied.

# Integration

```text
reviewed version compatibility document
   ↓
contract mapping register
   ↓
schema documentation reader
```

# Scalability

No semantic limit is imposed on mapping versions and historical editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `SourceContractId, SourceVersion, TargetVersion, MappingRevision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `AmbiguousMapping`, `MissingTargetVersion`, `UnsupportedDirection`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `SourceContractRef`, `SourceVersion`, `TargetContractRef`, `TargetVersion`, `MappingRevision` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Version A maps to B, but no B-to-A mapping exists. Reader reports forward binding only and reverse unsupported. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
