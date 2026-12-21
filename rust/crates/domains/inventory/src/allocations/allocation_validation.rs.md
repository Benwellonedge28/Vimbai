# Ownership

This file owns a read-only consistency report for ordinary stationery allocation document fields and reference coverage. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/allocation_validation.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 828 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L828)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own approving allocations, deciding authorization, reserving, stock movement or actual custody. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

A well-formed document has scoped identities, matching units and no repeated line IDs; consistency is not evidence of authority, availability or fulfillment.

# Integration

```text
supplied allocation document edition
   ↓
document consistency report
   ↓
administrative reviewer
```

# Scalability

No semantic limit is imposed on document lines and diagnostics. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AllocationId, Revision, LineId`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `LineIdConflict`, `MissingItemRef`, `IncompatibleUnit`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AllocationId`, `Revision`, `LineId`, `ItemRef`, `Amount`, `Unit`, `Diagnostic` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** An allocation document has 2 packs and another line of 5 each without independent conversion; report incompatible-unit finding, no aggregate and no approval. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
