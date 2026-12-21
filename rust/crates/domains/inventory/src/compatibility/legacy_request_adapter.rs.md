# Ownership

This file owns schema-level adaptation description for historical Inventory read-request records. Exact planned Rust target `rust/crates/domains/inventory/src/compatibility/legacy_request_adapter.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 3283 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3283)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own executing requests, granting access, performing mutations or defaulting missing identity. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Preserve exact Book and item selectors and explicit absent/invalid fields; unmapped selector stops conversion rather than widening query.

# Integration

```text
archived read-request schema and reviewed mapping
   ↓
legacy request adapter contract
   ↓
current read-request schema owner
```

# Scalability

No semantic limit is imposed on request schema versions and fields. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `SchemaVersion, FieldId, MappingRevision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `UnmappedSelector`, `InvalidField`, `UnsupportedVersion`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `LegacyRequestSchema`, `TargetRequestSchema`, `MappingRevision`, `SelectorRef`, `PresenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Historical request field item=paper and Book absent maps item name only; Book remains required and unresolved, never widened to all Books. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
