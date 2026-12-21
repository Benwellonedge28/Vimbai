# Ownership

This file owns documentary legacy Inventory interface deprecation notice binding. Exact planned Rust target `rust/crates/domains/inventory/src/compatibility/deprecation_binding.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 3286 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L3286)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own turning off services, deleting data, changing authority or enforcing dates. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Deprecation notice, proposed replacement and completed migration evidence remain distinct; the notice itself does not disable the old interface.

# Integration

```text
reviewed compatibility notice
   ↓
deprecation metadata reader
   ↓
administrative migration summary
```

# Scalability

No semantic limit is imposed on notice editions and linked interface references. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `LegacyContractId, NoticeId, Edition`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingReplacement`, `ConflictingNoticeEdition`, `MigrationUnknown`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `LegacyContractRef`, `NoticeRef`, `ReplacementRef`, `EffectiveDatePresence`, `MigrationEvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Notice N proposes replacement for legacy read interface L but migration evidence absent. Reader reports proposed replacement and migration unknown, without disabling L. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
