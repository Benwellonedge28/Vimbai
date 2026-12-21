# Ownership

This file owns schema-level conversion of independently supplied Inventory read responses. Exact planned Rust target `rust/crates/domains/inventory/src/compatibility/legacy_response_adapter.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 3284 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3284)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own fabricating missing values or issuing data requests, custody changes or financial recognition. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Preserve typed missing, explicit zero and known quantities in mapped responses; do not invent omitted unit or completeness information.

# Integration

```text
archived response schema and reviewed field mapping
   ↓
legacy response adapter contract
   ↓
read-response schema consumer
```

# Scalability

No semantic limit is imposed on schema fields and mapping editions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `ResponseVersion, FieldId, MappingRevision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingUnit`, `UnsupportedField`, `CoverageUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `LegacyResponseSchema`, `TargetResponseSchema`, `AmountPresence`, `UnitPresence`, `CoverageStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Legacy response A explicitly reports 0 packs; B omits amount. Mapped A is zero and B unknown, not both empty or both zero. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
