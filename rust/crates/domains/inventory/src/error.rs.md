# Ownership

This file owns the error contract for Inventory `src`. The planned target `src/error.rs` appears in the [pinned master](../INVENTORY-DESIGN.md) at source line 4337.

Exact owning design pin: [rust/crates/domains/inventory/INVENTORY-DESIGN.md:444](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L444).

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Product identity, stock item, lot/serial, warehouse, custody, legal ownership and amount are independently qualified. A printed barcode or equal label cannot create stock, grant permission or link Books. Preserve stable scoped IDs across revisions. Carry error as an explicit typed record of the src boundary, retaining its evidence status and original subject.

**File-specific invariant:** Inventory typed errors retain quantity mismatch, stale evidence, and uncertain owner effect distinctly; no fallback treats unknown as verified zero.

# Integration

```text
qualified Catalogue identity and scoped warehouse evidence
   ↓
error
   ↓
Inventory item and location registry
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityAmbiguous`, `LocationUnqualified`, `OwnerMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BookId`, `StockItemId`, `CatalogueRef`, `LocationId`, `ContainerId`, `OwnerId`, `Revision`, `EffectiveInterval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../INVENTORY-ACCEPTANCE-160.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy receipt status unknown versus counted quantity zero must produce separate typed outcomes. Preserve original lot and no adjustment or posting, NotRun.

Original acceptance trace: `rust/crates/domains/inventory/INVENTORY-ACCEPTANCE-160.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
