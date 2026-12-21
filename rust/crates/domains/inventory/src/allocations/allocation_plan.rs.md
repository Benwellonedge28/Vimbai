# Ownership

This file owns a versioned administrative stationery allocation-plan document with input references and draft status. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/allocation_plan.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 821 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L821)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own choosing physical placement, executing plans, reservations or financial effects. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Each revision freezes order and documented source stock cut; supersession does not edit prior revision; a draft cannot establish fulfillment.

# Integration

```text
reviewed order document and external inventory cut reference
   ↓
allocation plan registry
   ↓
administrative plan reader
```

# Scalability

No semantic limit is imposed on plan editions and lines. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, PlanId, Revision, LineId`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `MissingSourceCut`, `DuplicateLineId`, `StaleEdition`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `PlanId`, `BookId`, `SourceCutRef`, `OrderDocRef`, `Revision`, `Status`, `LineRef` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Plan P revision 1 records two paper-pack request lines; revision 2 omits one. Reader keeps revision 1 immutable and returns revision 2 explicitly, with no stock effect or fulfillment. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
