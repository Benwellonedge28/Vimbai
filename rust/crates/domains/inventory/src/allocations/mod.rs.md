# Ownership

This file owns the owner-local facade for read-side allocation plan, reported allocation, reservation reference and release evidence. Exact planned Rust target `rust/crates/domains/inventory/src/allocations/mod.rs` is identified by the [owning design](../../INVENTORY-DESIGN.md) at line 819 ([pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L819)). This is a proposed design prerequisite, not an implemented module.

# Does not own

This file does not own creating stock allocations, selecting locations, live routing, stock movement or custody. It does not own Security decisions, due payment, accounting recognition, Ledger posting, owner authority or live physical operation.

# Invariants

Child interfaces preserve requested, independently reported and unresolved quantities by Book and unit; module registration does not create allocations and does not conflate receipts with plan references.

Exact direct owner-local child contracts: [`allocation.rs.md`](allocation.rs.md), [`allocation_plan.rs.md`](allocation_plan.rs.md), [`reservation_reference.rs.md`](reservation_reference.rs.md), [`batch_allocation.rs.md`](batch_allocation.rs.md), [`serial_allocation.rs.md`](serial_allocation.rs.md), [`location_allocation.rs.md`](location_allocation.rs.md), [`partial_allocation.rs.md`](partial_allocation.rs.md), [`allocation_release.rs.md`](allocation_release.rs.md), [`allocation_validation.rs.md`](allocation_validation.rs.md).

# Integration

```text
ordinary stationery documentation
   ↓
allocation facade
   ↓
administrative inventory consumer
```

# Scalability

No semantic limit is imposed on allocation documents, linked receipts and historical revisions. Page by scoped continuation at a pinned cut, within configured resource budgets; return complete coverage or explicit unresolved coverage, never truncate silently.

# Determinism

Use the stable scoped key order `Book, AllocationId, EvidenceId, Revision`; a replay of the same typed evidence and source edition produces the same documentary status. Preserve earlier evidence and separate conflicting revisions; no ambient clock or unstated default replaces missing evidence.

# Resource safety

Use Safe Rust, checked exact values and scoped, bounded input reads. Release temporary buffers on cancellation and retain only necessary references. No external invocation, control, real-world authority decision or financial effect occurs at this boundary.

# Errors

Distinguish `ReceiptMissing`, `ScopeMismatch`, `QuantityUnitConflict`, `BudgetExceeded` and `EvidenceUnknown`. A rejected or incomplete record must not overwrite a qualified prior one, create a new receipt or imply a completed operation.

# Serialization

Version `AllocationReadRef`, `PlanRef`, `ReceiptRef`, `ItemRef`, `Unit`, `EvidenceStatus` as typed fields. Preserve stable source references, unit identifiers, explicit presence/absence and version provenance without lossy conversion. Unknown, invalid, absent and verified zero remain separate.

# Testing

**Proposed acceptance, NotRun:** Paper order requests 10 packs, reported allocation receipt for 6 plus release request for 2 without receipt. Read-side facade reports 10 requested, 6 allocation reported, release unresolved, no stock mutation. This local fixture is a new prerequisite case, not archived execution evidence. Existing root acceptance trace: [A](../../INVENTORY-ACCEPTANCE-160.md#a); the reference explains the owner boundary but does not certify implementation.
