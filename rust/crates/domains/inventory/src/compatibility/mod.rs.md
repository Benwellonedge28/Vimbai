# Ownership

This file owns the owner-local facade for Inventory legacy service and schema-version correspondence evidence. Exact planned Rust target `rust/crates/domains/inventory/src/compatibility/mod.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 3281 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3281)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own external calls, migration execution, duplicate algorithms, authority or record changes. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Child contracts preserve typed absence, source and target versions, mapping direction and unsupported coverage; declaring a mapping does not establish runtime compatibility or disable existing interface.

Exact direct owner-local child contracts: [`legacy_service_binding.rs.md`](legacy_service_binding.rs.md), [`legacy_request_adapter.rs.md`](legacy_request_adapter.rs.md), [`legacy_response_adapter.rs.md`](legacy_response_adapter.rs.md), [`contract_version_mapping.rs.md`](contract_version_mapping.rs.md), [`deprecation_binding.rs.md`](deprecation_binding.rs.md), [`compatibility_verification.rs.md`](compatibility_verification.rs.md).

# Integration

```text
reviewed compatibility documentation
   ↓
compatibility descriptor facade
   ↓
migration design reviewer
```

# Scalability

No semantic limit is imposed on mapping descriptors, notices and field evidence. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `SourceContractId, SourceVersion, TargetVersion, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `UnsupportedContract`, `MissingMapping`, `CoverageIncomplete`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `CompatibilityReadRef`, `SchemaMappingRef`, `NoticeRef`, `CoverageStatus`, `RuntimeTestStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Legacy read-response A reports zero, response B missing; documented mapping preserves distinction but third legacy field unmapped. Facade reports partial documentary coverage and runtime NotRun. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
